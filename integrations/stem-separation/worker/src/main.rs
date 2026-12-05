mod audio;
mod bundle;
mod lavasr;

use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    env, fs,
    io::{self, BufWriter, Write},
    path::{Path, PathBuf},
    process::{Command, ExitCode, Stdio},
};

type JobResult<T> = Result<T, Box<dyn std::error::Error>>;

const STEMS: [(&str, &str); 7] = [
    ("lead_vocals", "01_lead.wav"),
    ("backing_vocals", "02_backing.wav"),
    ("guitar", "03_guitar.wav"),
    ("bass", "04_bass.wav"),
    ("drums", "05_drums.wav"),
    ("piano", "06_piano.wav"),
    ("other", "07_other.wav"),
];

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Job {
    data_root: PathBuf,
    bundle: String,
    bundle_sha256: String,
    media: PathBuf,
    ffmpeg: PathBuf,
    audio_track: u16,
    #[serde(default)]
    clip_start_ms: u64,
    clip_end_ms: Option<u64>,
    model: String,
    selected: Vec<String>,
    output: PathBuf,
    enhancement: Option<lavasr::Profile>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Track<'a> {
    id: &'a str,
    file: &'a str,
    included: Vec<&'a str>,
}

fn selection(selected: &[String]) -> JobResult<Vec<Track<'static>>> {
    let mut tracks = Vec::with_capacity(7);
    let mut remainder = vec!["other"];
    for (id, file) in STEMS.into_iter().take(6) {
        if selected.iter().any(|value| value == id) {
            tracks.push(Track {
                id,
                file,
                included: vec![id],
            });
        } else {
            remainder.push(id);
        }
    }
    if tracks.is_empty() || tracks.len() != selected.len() {
        return Err("Choose one or more distinct named stems".into());
    }
    tracks.push(Track {
        id: "other",
        file: "07_other.wav",
        included: remainder,
    });
    Ok(tracks)
}

fn ffmpeg(path: &Path) -> Command {
    let mut cmd = Command::new(path);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    cmd.args(["-nostdin", "-hide_banner", "-loglevel", "error", "-n"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit());
    cmd
}

fn extract(job: &Job, input: &Path) -> JobResult<u64> {
    let mut cmd = ffmpeg(&job.ffmpeg);
    cmd.arg("-i").arg(&job.media);
    if job.clip_start_ms != 0 {
        cmd.args(["-ss", &seconds(job.clip_start_ms)]);
    }
    if let Some(end) = job.clip_end_ms {
        cmd.args(["-t", &seconds(end - job.clip_start_ms)]);
    }
    let status = cmd
        .args(["-map", &format!("0:a:{}", job.audio_track)])
        .args([
            "-ar",
            "44100",
            "-ac",
            "2",
            "-c:a",
            "pcm_f32le",
            "-rf64",
            "auto",
        ])
        .arg(input)
        .status()?;
    if !status.success() {
        return Err("Could not decode the selected audio stream".into());
    }
    audio::frames(input)
}

fn seconds(milliseconds: u64) -> String {
    format!("{}.{:03}", milliseconds / 1000, milliseconds % 1000)
}

fn run(job: Job) -> JobResult<()> {
    if !job.media.is_absolute()
        || !job.media.is_file()
        || !job.ffmpeg.is_absolute()
        || !job.ffmpeg.is_file()
        || !job.output.is_absolute()
        || job.output.exists()
        || job.clip_end_ms.is_some_and(|end| end <= job.clip_start_ms)
    {
        return Err("Invalid separation input, range, or output destination".into());
    }
    let tracks = selection(&job.selected)?;
    let engine = bundle::verify(&job.data_root, &job.bundle, &job.bundle_sha256, &job.model)?;
    let parent = job
        .output
        .parent()
        .ok_or("Expected an output parent folder")?;
    let name = job
        .output
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("Invalid output name")?;
    let scratch = parent.join(format!(".{name}.{}", std::process::id()));
    fs::create_dir(&scratch)?;
    let _cleanup = Scratch(&scratch);
    let decoded = scratch.join("input.wav");
    let raw = scratch.join("native");
    let ready = scratch.join("ready");
    fs::create_dir(&ready)?;

    println!("{}", json!({"phase":"decode"}));
    let frames = extract(&job, &decoded)?;
    engine.run(&decoded, &raw, &scratch.join("config.json"))?;
    for (_, file) in STEMS {
        if audio::frames(&raw.join(file))? != frames {
            return Err("A separated stem has a different frame count".into());
        }
    }

    println!("{}", json!({"phase":"output"}));
    for track in &tracks {
        let destination = ready.join(track.file);
        let sources: Vec<_> = track
            .included
            .iter()
            .map(|id| {
                let (_, file) = STEMS.iter().find(|(name, _)| name == id).unwrap();
                raw.join(file)
            })
            .collect();
        if let [source] = sources.as_slice() {
            fs::rename(source, &destination)?;
        } else {
            audio::mix(&sources, &destination, frames)?;
        }
    }
    let mut published = ready;
    let mut sample_rate = 44100;
    let mut output_frames = frames;
    let requested = job.enhancement.is_some();
    let mut enhanced = false;
    if let Some(profile) = job.enhancement {
        let enhanced_dir = scratch.join("enhanced");
        let files: Vec<_> = tracks.iter().map(|track| track.file).collect();
        println!("{}", json!({"phase":"enhance"}));
        match lavasr::enhance(
            &job.data_root,
            profile,
            &published,
            &enhanced_dir,
            &files,
            frames,
            &scratch.join("enhance.json"),
        ) {
            Ok(frames) => {
                published = enhanced_dir;
                output_frames = frames;
                sample_rate = 48000;
                enhanced = true;
            }
            Err(error) => eprintln!("48 kHz enhancement failed: {error}"),
        }
    }
    let manifest = json!({
        "schema": "OpenCC.Stems/1",
        "model": job.model,
        "modelVersion": engine.model_version,
        "backend": engine.backend,
        "source": {"path": job.media, "audioTrack": job.audio_track, "startMs": job.clip_start_ms},
        "audio": {"channels": 2, "sampleRate": sample_rate, "frames": output_frames},
        "enhancement": {"requested":requested, "applied":enhanced, "engine": if enhanced { Some("LavaSR v2") } else { None }},
        "tracks": tracks,
    });
    let mut writer = BufWriter::new(fs::File::create(published.join("stems.json"))?);
    serde_json::to_writer_pretty(&mut writer, &manifest)?;
    writer.flush()?;
    drop(writer);
    if job.output.exists() {
        return Err("The output destination already exists".into());
    }
    fs::rename(published, &job.output)?;
    println!(
        "{}",
        json!({"phase":"complete","manifest":job.output.join("stems.json")})
    );
    Ok(())
}

struct Scratch<'a>(&'a Path);
impl Drop for Scratch<'_> {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(self.0);
    }
}

fn main() -> ExitCode {
    let result = (|| -> JobResult<()> {
        let args: Vec<_> = env::args_os().skip(1).collect();
        match args.as_slice() {
            [spec] => {
                let stream = io::BufReader::new(fs::File::open(spec)?);
                run(serde_json::from_reader(stream)?)
            }
            [mode, spec] if mode == "--lavasr" => lavasr::child(Path::new(spec)),
            _ => Err("Usage: opencc-stem-worker JOB.json".into()),
        }
    })();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_partitions_every_stem_once() {
        for mask in 0u8..64 {
            let selected: Vec<_> = STEMS
                .iter()
                .take(6)
                .enumerate()
                .filter(|(index, _)| mask & (1 << index) != 0)
                .map(|(_, (id, _))| (*id).to_owned())
                .collect();
            if mask == 0 {
                assert!(selection(&selected).is_err());
                continue;
            }
            let tracks = selection(&selected).unwrap();
            assert_eq!(tracks.len(), selected.len() + 1);
            assert_eq!(tracks.last().unwrap().id, "other");
            let mut names: Vec<_> = tracks
                .iter()
                .flat_map(|t| t.included.iter().copied())
                .collect();
            names.sort_unstable();
            let mut expected = STEMS.map(|(id, _)| id);
            expected.sort_unstable();
            assert_eq!(names, expected);
        }
        for invalid in [vec!["other"], vec!["bass", "bass"], vec!["drums", "vocals"]] {
            assert!(
                selection(&invalid.into_iter().map(str::to_owned).collect::<Vec<_>>()).is_err()
            );
        }
    }
}
