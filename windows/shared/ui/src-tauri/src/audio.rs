use sha2::{Digest,Sha256};
use std::{fs::File,io::{Read,Seek,SeekFrom},path::Path};

pub fn file_sha256(path:&Path)->Result<String,String>{
    file_sha256_until(path, || false)
}
pub(crate) fn file_sha256_until(path:&Path,cancelled:impl Fn()->bool)->Result<String,String>{
    let mut file=File::open(path).map_err(|e|e.to_string())?;let mut hash=Sha256::new();let mut buffer=[0u8;65536];
    loop{
        if cancelled(){return Err("Cancelled".into());}
        let n=file.read(&mut buffer).map_err(|e|e.to_string())?;
        if n==0{break;}
        hash.update(&buffer[..n]);
    }
    Ok(format!("{:x}",hash.finalize()))
}
fn le16(b:&[u8])->u16{u16::from_le_bytes([b[0],b[1]])}
fn le32(b:&[u8])->u32{u32::from_le_bytes([b[0],b[1],b[2],b[3]])}
fn validate_reader<R:Read+Seek>(reader:&mut R)->Result<(),String>{
    let length=reader.seek(SeekFrom::End(0)).map_err(|e|e.to_string())?;reader.seek(SeekFrom::Start(0)).map_err(|e|e.to_string())?;
    let mut header=[0u8;12];reader.read_exact(&mut header).map_err(|_|"Invalid WAV header")?;
    if &header[0..4]!=b"RIFF"||&header[8..12]!=b"WAVE"||u64::from(le32(&header[4..8]))+8>length{return Err("Invalid WAV container".into());}
    let mut valid_format=false;let mut valid_data=false;
    while reader.stream_position().map_err(|e|e.to_string())?+8<=length{
        let mut chunk=[0u8;8];reader.read_exact(&mut chunk).map_err(|e|e.to_string())?;let size=u64::from(le32(&chunk[4..8]));
        let start=reader.stream_position().map_err(|e|e.to_string())?;let end=start.checked_add(size).ok_or("Invalid WAV chunk")?;
        if end>length{return Err("Invalid WAV chunk".into());}
        if &chunk[..4]==b"fmt " && size>=16 {let mut fmt=[0u8;16];reader.read_exact(&mut fmt).map_err(|e|e.to_string())?;
            valid_format=le16(&fmt[0..2])==1&&le16(&fmt[2..4])==1&&le32(&fmt[4..8])==16000&&le16(&fmt[12..14])==2&&le16(&fmt[14..16])==16;}
        if &chunk[..4]==b"data"{valid_data=size>=2&&size%2==0;}
        reader.seek(SeekFrom::Start(end+(size%2))).map_err(|e|e.to_string())?;
    }
    if !valid_format||!valid_data{return Err("当前验证仅支持 16 kHz 单声道 PCM WAV".into());}Ok(())
}
pub fn validate_wav(path:&Path)->Result<(),String>{let mut file=File::open(path).map_err(|e|e.to_string())?;validate_reader(&mut file)}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn accepts_normalized_and_rejects_wrong_rate(){
        let mut data=Vec::new();data.extend_from_slice(b"RIFF");data.extend_from_slice(&38u32.to_le_bytes());data.extend_from_slice(b"WAVEfmt ");
        data.extend_from_slice(&16u32.to_le_bytes());data.extend_from_slice(&1u16.to_le_bytes());data.extend_from_slice(&1u16.to_le_bytes());
        data.extend_from_slice(&16000u32.to_le_bytes());data.extend_from_slice(&32000u32.to_le_bytes());data.extend_from_slice(&2u16.to_le_bytes());data.extend_from_slice(&16u16.to_le_bytes());
        data.extend_from_slice(b"data");data.extend_from_slice(&2u32.to_le_bytes());data.extend_from_slice(&[0,0]);
        assert!(validate_reader(&mut std::io::Cursor::new(data.clone())).is_ok());data[24..28].copy_from_slice(&44100u32.to_le_bytes());assert!(validate_reader(&mut std::io::Cursor::new(data)).is_err());
    }
}
