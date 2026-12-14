//! Decode only when subtitle timing is requested, from the exact final MP3.
//! The aligner accepts 16 kHz PCM. The file is private, handle-owned and
//! delete-on-close even when the worker rejects the request or exits early.
use super::*;
use std::{
    os::windows::process::CommandExt,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

#[cfg(test)]
fn prepare_mp3(
    event: &Value,
    language: &str,
    commits: &[(usize, u64)],
    tool: &crate::worker::RecordingTool,
    align: impl FnOnce(&Value) -> Result<Value, ()>,
) -> Result<Prepared, ()> {
    let path = Path::new(event["recordingPath"].as_str().ok_or(())?);
    let audio = crate::worker::read_guard(path).map_err(|_| ())?;
    prepare_owned(&audio, event, language, commits, tool, None, align)
}

pub(super) fn prepare_owned(
    file: &File,
    event: &Value,
    language: &str,
    commits: &[(usize, u64)],
    tool: &crate::worker::RecordingTool,
    prefix: Option<&recording_timing::prefix::Prefix>,
    align: impl FnOnce(&Value) -> Result<Value, ()>,
) -> Result<Prepared, ()> {
    prepare_with_audio(file, event, language, commits, |original| {
        let path = Path::new(original["path"].as_str().ok_or(())?);
        // Reopen only our held file, with an independent cursor and no
        // permission to delete or write, even if this is a saved draft retry.
        let handle = unsafe { ReOpenFile(file.as_raw_handle(), GENERIC_READ,
            FILE_SHARE_READ | FILE_SHARE_DELETE, 0) };
        if handle == INVALID_HANDLE_VALUE { return Err(()); }
        let audio = unsafe { File::from_raw_handle(handle) };
        if path.extension().is_none_or(|x| !x.eq_ignore_ascii_case("mp3"))
            || identity(&audio)? != event["recordingIdentity"]
        {
            return Err(());
        }
        let tmp = path.with_file_name(format!("OpenCC Live {}.wav", uuid::Uuid::new_v4()));
        let mut pcm = private_file(&audio, &tmp, true)?;
        let mut child = Command::new(&tool.path)
            .current_dir(tool.path.parent().ok_or(())?)
            .args([
                "-nostdin",
                "-loglevel",
                "error",
                "-f",
                "mp3",
                "-i",
                "fd:",
                "-map",
                "0:a:0",
                "-ac",
                "1",
                "-ar",
                "16000",
                "-c:a",
                "pcm_s16le",
                "-bitexact",
                "-f",
                "wav",
                "fd:",
            ])
            .stdin(Stdio::from(audio))
            .stdout(Stdio::from(pcm.try_clone().map_err(|_| ())?))
            .stderr(Stdio::null())
            .creation_flags(0x08000000)
            .spawn()
            .map_err(|_| ())?;
        let start = Instant::now();
        loop {
            match child.try_wait() {
                Ok(Some(s)) if s.success() => break,
                Ok(None) if start.elapsed() < Duration::from_secs(180) => {
                    std::thread::sleep(Duration::from_millis(20))
                }
                _ => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(());
                }
            }
        }
        // The pinned bitexact muxer writes a fixed PCM header. Reject partial
        // audio or lost tail instead of stretching timestamps to fit.
        pcm.rewind().map_err(|_| ())?;
        let mut header = [0u8; 44];
        pcm.read_exact(&mut header).map_err(|_| ())?;
        let n = u32::from_le_bytes(header[40..44].try_into().unwrap()) as u64;
        if &header[..4] != b"RIFF"
            || &header[8..16] != b"WAVEfmt "
            || &header[36..40] != b"data"
            || header[20..28] != [1, 0, 1, 0, 128, 62, 0, 0]
            || header[34..36] != [16, 0]
            || n == 0
            || n % 2 != 0
            || pcm.metadata().map_err(|_| ())?.len() != n + 44
        {
            return Err(());
        }
        let rate = original["sampleRate"]
            .as_u64()
            .filter(|v| *v > 0)
            .ok_or(())?;
        let frames = original["frames"].as_u64().ok_or(())?;
        if (frames.checked_mul(16000).ok_or(())? / rate).abs_diff(n / 2) > 3 {
            return Err(());
        }
        let mut req = original.clone();
        req["path"] = json!(tmp);
        req["sampleRate"] = json!(16000);
        req["frames"] = json!(n / 2);
        let result = match prefix {
            Some(ready) => ready.align(&req, &mut pcm, align)?,
            None => align(&req)?,
        };
        validated_srt(&req, &result)?;
        // Translate frame indices once. Never use a callback or a wall clock.
        let mut converted = result;
        converted["frames"] = original["frames"].clone();
        converted["sampleRate"] = original["sampleRate"].clone();
        for segment in converted["segments"].as_array_mut().ok_or(())? {
            for key in ["startFrame", "endFrame"] {
                let sample = segment[key].as_u64().ok_or(())?;
                segment[key] = json!(((sample * rate + 8000) / 16000).min(frames));
            }
        }
        Ok(converted)
    })
}

#[cfg(test)]
#[test]
#[ignore = "requires a closed MP3, pinned OpenCC media tools and local recording alignment assets"]
fn mp3_save_pair() {
    let dir = PathBuf::from(std::env::var_os("OPENCC_LIVE_MP3_FIXTURE").unwrap());
    let fixture: Value =
        serde_json::from_slice(&std::fs::read(dir.join("check.json")).unwrap()).unwrap();
    let path = |k: &str| Path::new(fixture[k].as_str().unwrap());
    let tool = crate::worker::RecordingTool::checked(path("mediaTool").to_owned()).unwrap();
    let id = uuid::Uuid::new_v4();
    let stage = SessionFolder::create(&dir, id).unwrap();
    let file = stage.0.join("OpenCC Live sample.mp3");
    std::fs::copy(path("encoded"), &file).unwrap();
    let owner = identity(&File::open(&file).unwrap()).unwrap();
    let mut event = json!({"session":id,"recordingPath":file,"recordingIdentity":owner,"recordingIssue":"",
        "text":fixture["text"],"frames":fixture["frames"],"sampleRate":fixture["sampleRate"]});
    let commits: Vec<(usize, u64)> = serde_json::from_value(fixture["commits"].clone()).unwrap();
    if let Some(issue) = fixture["recordingIssue"].as_str() {
        assert!(matches!(issue, "input" | "gap"));
        event["event"] = json!("final");
        event["recordingIssue"] = json!(issue);
        assert!(!can_align(&event, &commits)); // No proof of a successful drain.
        event["finalizedSamples16k"] = fixture["finalizedSamples16k"].clone();
        assert!(can_align(&event, &commits));
        let mut bad = event.clone();
        bad["finalizedSamples16k"] = json!(1);
        assert!(!can_align(&bad, &commits));
        for problem in ["storage", "space", "recognition", "overrun"] {
            bad = event.clone();
            bad["recordingIssue"] = json!(problem);
            assert!(!can_align(&bad, &commits));
        }
        assert!(!can_align(&event, &commits[..commits.len() - 1]));
        assert!(!can_align(&event, &[(fixture["text"].as_str().unwrap().len(), u64::MAX)]));
    }
    let align = |request: &Value| {
        let result = crate::worker::run_recording_task(
            path("runner"),
            path("worker"),
            path("resources"),
            path("cache"),
            &dir,
            request,
        )?;
        std::fs::write(
            dir.join("timing.json"),
            serde_json::to_vec_pretty(&result).unwrap(),
        )
        .unwrap();
        Ok(result)
    };
    let target = dir.join("语音记录.mp3");
    let asynchronous = fixture["backgroundTiming"] == true;
    let mut take = if asynchronous {
        let staged = if fixture["rolling"] == true {
            let cfg=fixture.clone();
            let log=dir.clone();
            let mut rolling = recording_timing::prefix::Rolling::start(
                id.to_string(), "en".into(), file.clone(), tool.path.clone(), move |req,_| {
                    let path=|k:&str| Path::new(cfg[k].as_str().unwrap());
                    let clock=Instant::now();
                    let r=crate::worker::run_recording_task(path("runner"),path("worker"),
                        path("resources"),path("cache"),&log,req);
                    println!("prefix_frames={} prefix_ms={} ok={}",req["frames"],clock.elapsed().as_millis(),r.is_ok());
                    r
                }).unwrap();
            let text=event["text"].as_str().unwrap();
            for n in 1..=commits.len(){
                if !rolling.replay_cut(&text[..commits[n-1].0], &commits[..n]) {continue}
                let count=rolling.completed_bounds().len();
                rolling.update(&text[..commits[n-1].0], &commits[..n],0);
                let until=Instant::now()+Duration::from_secs(45);
                while rolling.completed_bounds().len()==count && Instant::now()<until {
                    std::thread::sleep(Duration::from_millis(60))
                }
                assert_eq!(rolling.completed_bounds().len(),count+1,"stable prefix {n} not aligned");
            }
            println!("completed_windows={}",rolling.completed_bounds().len());
            assert!(!rolling.completed_bounds().is_empty());
            Some(rolling.finish())
        }else{None};
        let clock = Instant::now();
        let mut draft = Draft::new(id, &stage, &file, &owner, None).unwrap();
        assert!(draft.retain_timing(&event, "en", &commits, &tool.path));
        let mut job = draft.schedule_timing().unwrap();
        job.prefix = staged;
        assert!(draft.schedule_timing().is_none());
        let (resume, wait) = std::sync::mpsc::channel();
        std::thread::scope(|scope| {
            let worker = scope.spawn(|| {
                let wait = wait;
                job.run(&tool, |request| {
                    let tail_frames=request["frames"].as_u64().unwrap();
                    println!("decode_and_validation_ms={} tail_frames={}",clock.elapsed().as_millis(),tail_frames);
                    if fixture["rolling"] == true {
                        assert!(tail_frames < 24*16000, "did not reuse the verified PCM");
                    }
                    wait.recv_timeout(Duration::from_secs(8)).unwrap();
                    let answer = align(request);
                    println!("timecodes_ms={}",clock.elapsed().as_millis());
                    answer
                }, || panic!("unexpected alignment failure"))
            });
            let cancelled = draft.choose_and_save(|_,paired| {
                assert!(paired, "the early picker must show both formats");
                println!("picker_ms={}",clock.elapsed().as_millis());
                Ok(None)
            }, |_| panic!("cancel must not run another aligner"));
            assert_eq!(cancelled, Ok(None));
            assert!(!target.exists() && !target.with_extension("srt").exists());
            let response = draft.choose_and_save(|_,paired| {
                assert!(paired, "the early picker must show both formats");
                assert!(!worker.is_finished());
                resume.send(()).unwrap();
                Ok(Some(target.clone()))
            }, |_| panic!("early save must join the existing job"));
            assert_eq!(response.unwrap().unwrap()["hasTimedText"],true);
            assert!(worker.join().unwrap());
        });
        println!("pair_written_ms={}",clock.elapsed().as_millis());
        draft
    } else if fixture["recoverTiming"] == true {
        let mut draft = Draft::new(id, &stage, &file, &owner, None).unwrap();
        assert!(!draft.retain_timing(&event, "en", &[], &tool.path));
        assert!(draft.retain_timing(&event, "en", &commits, &tool.path));
        let mut reached_alignment = false;
        let outcome = draft.retry_timing(|_| { reached_alignment = true; Err(()) });
        assert!(outcome.is_err() && reached_alignment && !draft.suggestion().1);
        draft.retry_timing(align).unwrap();
        assert!(draft.suggestion().1);
        draft.retry_timing(|_| panic!("must reuse the recovered pair")).unwrap();
        draft
    } else {
        let subs = prepare_mp3(&event, "en", &commits, &tool, align).unwrap();
        Draft::new(id, &stage, &file, &owner, Some(subs)).unwrap()
    };
    if !asynchronous { assert_eq!(std::fs::read_dir(&stage.0).unwrap().count(), 1); }
    if fixture["rolling"] == true {
        assert!(asynchronous);
        assert_eq!(std::fs::read(&target).unwrap(),std::fs::read(path("encoded")).unwrap());
        let srt=std::fs::read_to_string(target.with_extension("srt")).unwrap();
        let saved=srt.replace("\r\n","\n").split("\n\n").flat_map(|cue|cue.lines().skip(2))
            .collect::<Vec<_>>().join(" ");
        assert_eq!(saved.split_whitespace().collect::<Vec<_>>(),
            fixture["text"].as_str().unwrap().split_whitespace().collect::<Vec<_>>());
        return;
    }
    let times: Value =
        serde_json::from_slice(&std::fs::read(dir.join("timing.json")).unwrap()).unwrap();
    let rows = times["segments"].as_array().unwrap();
    let expected = fixture["expectedSegments"].as_array().unwrap();
    assert_eq!(rows.len(), expected.len());
    for (row, spoken) in rows.iter().zip(expected) {
        assert_eq!(row["text"], spoken["text"]);
        for k in ["startFrame", "endFrame"] {
            let actual = row[k].as_u64().unwrap() * fixture["sampleRate"].as_u64().unwrap()
                / times["sampleRate"].as_u64().unwrap();
            assert!(
                actual.abs_diff(spoken[k].as_u64().unwrap())
                    <= fixture["toleranceFrames"].as_u64().unwrap()
            );
        }
    }
    assert!(take.save_as(&target.with_extension("wav")).is_err());
    assert!(take.save_as(path("encoded")).is_err());
    if !asynchronous { take.save_as(&target).unwrap(); }
    assert!(take.save_as(&target).is_err());
    assert_eq!(
        std::fs::read(&target).unwrap(),
        std::fs::read(path("encoded")).unwrap()
    );
    let text = std::fs::read_to_string(target.with_extension("srt")).unwrap();
    assert_eq!(text.matches(" --> ").count(), rows.len());
    assert!(text
        .trim_end()
        .ends_with(expected.last().unwrap()["text"].as_str().unwrap()));
}
