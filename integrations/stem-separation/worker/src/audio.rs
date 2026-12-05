use crate::JobResult;
use std::{
    fs::File,
    io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};

const BLOCK: usize = 8192;
const ALIGNMENT: u64 = 8;
const RATE: u32 = 44_100;
const IEEE_FLOAT_GUID: [u8; 16] = [3, 0, 0, 0, 0, 0, 16, 0, 128, 0, 0, 170, 0, 56, 155, 113];

fn open(path: &Path, rate: u32) -> JobResult<(BufReader<File>, u64)> {
    let file = File::open(path)?;
    let length = file.metadata()?.len();
    let mut file = BufReader::new(file);
    let mut header = [0; 12];
    file.read_exact(&mut header)?;
    let large = &header[..4] == b"RF64";
    if (!large && &header[..4] != b"RIFF") || &header[8..] != b"WAVE" {
        return Err("Expected a stereo Float32 WAV".into());
    }
    let mut format = false;
    let mut rf64_data = None;
    while file.stream_position()? + 8 <= length {
        let mut chunk = [0; 8];
        file.read_exact(&mut chunk)?;
        let start = file.stream_position()?;
        let mut size = u64::from(u32::from_le_bytes(chunk[4..].try_into()?));
        if large && &chunk[..4] == b"data" && size == u64::from(u32::MAX) {
            size = rf64_data.ok_or("Missing RF64 data length")?;
        }
        let end = start.checked_add(size).ok_or("Invalid WAV chunk length")?;
        if end > length {
            return Err("Truncated WAV".into());
        }
        match &chunk[..4] {
            b"ds64" if large && size >= 28 => {
                let mut data = [0; 16];
                file.read_exact(&mut data)?;
                rf64_data = Some(u64::from_le_bytes(data[8..].try_into()?));
            }
            b"fmt " if size >= 16 => {
                let mut fmt = [0; 40];
                file.read_exact(&mut fmt[..size.min(40) as usize])?;
                let code = u16::from_le_bytes(fmt[..2].try_into()?);
                format = (code == 3 || code == 65534 && size >= 40 && fmt[24..] == IEEE_FLOAT_GUID)
                    && u16::from_le_bytes(fmt[2..4].try_into()?) == 2
                    && u32::from_le_bytes(fmt[4..8].try_into()?) == rate
                    && u16::from_le_bytes(fmt[12..14].try_into()?) == ALIGNMENT as u16
                    && u16::from_le_bytes(fmt[14..16].try_into()?) == 32;
            }
            b"data" if format && size >= ALIGNMENT && size % ALIGNMENT == 0 => {
                return Ok((file, size / ALIGNMENT));
            }
            _ => (),
        }
        file.seek(SeekFrom::Start(end + size % 2))?;
    }
    Err(format!("Expected {rate} Hz stereo Float32 audio").into())
}

pub fn frames(path: &Path) -> JobResult<u64> {
    frames_at(path, RATE)
}

pub fn frames_at(path: &Path, rate: u32) -> JobResult<u64> {
    Ok(open(path, rate)?.1)
}

fn header(out: &mut impl Write, bytes: u64) -> JobResult<()> {
    let large = bytes > u64::from(u32::MAX) - 48;
    out.write_all(if large { b"RF64" } else { b"RIFF" })?;
    let riff_size = if large { u32::MAX } else { (bytes + 48) as u32 };
    out.write_all(&riff_size.to_le_bytes())?;
    out.write_all(b"WAVE")?;
    if large {
        out.write_all(b"ds64")?;
        out.write_all(&28u32.to_le_bytes())?;
        out.write_all(&(bytes + 84).to_le_bytes())?;
        out.write_all(&bytes.to_le_bytes())?;
        out.write_all(&(bytes / ALIGNMENT).to_le_bytes())?;
        out.write_all(&0u32.to_le_bytes())?;
    }
    out.write_all(b"fmt ")?;
    out.write_all(&16u32.to_le_bytes())?;
    for v in [3u16, 2] {
        out.write_all(&v.to_le_bytes())?;
    }
    for v in [RATE, RATE * 8] {
        out.write_all(&v.to_le_bytes())?;
    }
    for v in [8u16, 32] {
        out.write_all(&v.to_le_bytes())?;
    }
    out.write_all(b"fact")?;
    out.write_all(&4u32.to_le_bytes())?;
    out.write_all(&(bytes / ALIGNMENT).min(u32::MAX.into()).to_le_bytes()[..4])?;
    out.write_all(b"data")?;
    out.write_all(&(if large { u32::MAX } else { bytes as u32 }).to_le_bytes())?;
    Ok(())
}

pub fn input_scale(path: &Path, frames: u64) -> JobResult<f64> {
    if frames < 4096 {
        return Err("This model needs at least 4096 audio frames".into());
    }
    let (mut reader, actual) = open(path, RATE)?;
    if actual != frames {
        return Err("Unexpected stage input length".into());
    }
    let mut remaining = frames * ALIGNMENT;
    let mut buffer = [0; BLOCK];
    let mut peak = 0.0f32;
    while remaining > 0 {
        let count = remaining.min(BLOCK as u64) as usize;
        reader.read_exact(&mut buffer[..count])?;
        for sample in buffer[..count].chunks_exact(4) {
            let value = f32::from_le_bytes(sample.try_into()?);
            if !value.is_finite() {
                return Err("Non-finite input sample".into());
            }
            peak = peak.max(value.abs());
        }
        remaining -= count as u64;
    }
    Ok(if peak > 0.9 { f64::from(0.9f32 / peak) } else { 1.0 })
}

pub fn mix(paths: &[(PathBuf, f64)], output: &Path, frames: u64) -> JobResult<()> {
    let mut inputs = Vec::new();
    for (path, gain) in paths {
        let (reader, actual) = open(path, RATE)?;
        if actual != frames {
            return Err("Cannot mix stems of different lengths".into());
        }
        inputs.push((reader, *gain));
    }
    let bytes = frames.checked_mul(ALIGNMENT).ok_or("WAV size overflow")?;
    let mut writer = BufWriter::new(File::create_new(output)?);
    header(&mut writer, bytes)?;
    let mut source = [0; BLOCK];
    let mut mixed = [0.0f64; BLOCK / 4];
    let mut remaining = bytes;
    while remaining != 0 {
        let amount = remaining.min(BLOCK as u64) as usize;
        let values = &mut mixed[..amount / 4];
        values.fill(0.0);
        for (reader, gain) in &mut inputs {
            reader.read_exact(&mut source[..amount])?;
            for (value, bytes) in values.iter_mut().zip(source[..amount].chunks_exact(4)) {
                *value += f32::from_le_bytes(bytes.try_into()?) as f64 * *gain;
            }
        }
        for (value, sample) in values.iter().zip(source[..amount].chunks_exact_mut(4)) {
            let value = *value as f32;
            if !value.is_finite() {
                return Err("Non-finite sample in separated audio".into());
            }
            sample.copy_from_slice(&value.to_le_bytes());
        }
        writer.write_all(&source[..amount])?;
        remaining -= amount as u64;
    }
    writer.flush()?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_stereo_samples_without_normalizing_or_summing_across_channels() {
        let dir = std::env::temp_dir().join(format!("opencc-stem-audio-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let _cleanup = crate::Scratch(&dir);
        let paths = [dir.join("instrument.wav"), dir.join("residual.wav")];
        for (path, samples) in paths
            .iter()
            .zip([[0.75f32, -0.50, 0.00, 0.25], [0.75f32, 0.25, 0.50, 0.00]])
        {
            let mut output = File::create(path).unwrap();
            header(&mut output, 16).unwrap();
            for sample in samples {
                output.write_all(&sample.to_le_bytes()).unwrap();
            }
        }
        let weighted = paths.map(|path| (path, 1.0));
        let result = dir.join("other.wav");
        mix(&weighted, &result, 2).unwrap();
        let (mut file, count) = open(&result, RATE).unwrap();
        assert_eq!(count, 2);
        let mut bytes = [0; 16];
        file.read_exact(&mut bytes).unwrap();
        let combined: Vec<_> = bytes
            .chunks_exact(4)
            .map(|x| f32::from_le_bytes(x.try_into().unwrap()))
            .collect();
        assert_eq!(combined, [1.50, -0.25, 0.50, 0.25]);
        let rescaled = dir.join("rescaled.wav");
        let gains = [(weighted[0].0.clone(), 2.0), (weighted[1].0.clone(), 0.5)];
        mix(&gains, &rescaled, 2).unwrap();
        let (mut file, _) = open(&rescaled, RATE).unwrap();
        file.read_exact(&mut bytes).unwrap();
        let values: Vec<_> = bytes.chunks_exact(4)
            .map(|sample| f32::from_le_bytes(sample.try_into().unwrap())).collect();
        assert_eq!(values, [1.875, -0.875, 0.25, 0.50]);
        assert!(mix(&weighted, &dir.join("wrong.wav"), 3).is_err());
    }
}
