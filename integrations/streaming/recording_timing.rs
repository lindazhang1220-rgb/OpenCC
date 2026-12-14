//! Validate the recording clock and the entire committed text before serialization.
use serde_json::{json, Value};

#[path = "recording_prefix.rs"]
pub(crate) mod prefix;

// TaskHost permits at least three minutes and, for long recordings,
// one second per four seconds of audio. Allow five seconds for shutdown.
// This is a failure bound, not the time displayed to the user.
pub(crate) fn runner_timeout(request: &Value) -> Result<std::time::Duration, ()> {
    let frames = request["frames"].as_u64().filter(|v| (1..=u32::MAX as u64).contains(v)).ok_or(())?;
    let rate = request["sampleRate"].as_u64().filter(|v| (8000..=384000).contains(v)).ok_or(())?;
    Ok(std::time::Duration::from_secs(180.max(frames.div_ceil(4 * rate)) + 5))
}

#[cfg(test)]
#[test]
fn alignment_deadline_follows_recording_duration() {
    for (seconds, rate, expected) in [(121,16000,185), (720,48000,185),
        (721,44100,186), (1800,16000,455), (3600,16000,905)] {
        let request=json!({"frames":seconds*rate, "sampleRate":rate});
        assert_eq!(runner_timeout(&request).unwrap().as_secs(),expected);
    }
    for request in [json!({}),json!({"frames":0,"sampleRate":16000}),
        json!({"frames":1,"sampleRate":0}), json!({"frames":4294967296_u64,"sampleRate":16000})] {
        assert!(runner_timeout(&request).is_err());
    }
}

// The Live aligner can cut at 76 characters even when only a word or
// two remain. Join that fragment only across a continuous, length-driven
// cut. Keep the two acoustic endpoints and replace just one space with a
// line break. Do not repair gaps by extending the duration of an utterance.
fn reflow_tail(previous: &str, tail: &str, english: bool) -> Option<String> {
    let previous_len = previous.chars().count();
    if !(75..=96).contains(&previous_len)
        || tail.chars().count() > 12
        || previous.contains(['\r', '\n']) || tail.contains(['\r', '\n'])
        || !previous.ends_with(char::is_alphanumeric)
        || !tail.starts_with(char::is_alphanumeric)
        || tail.split_whitespace().count() > 2
    {
        return None;
    }
    let joined = format!("{previous} {tail}");
    // Never split a word or impose Latin spacing on unspaced languages.
    // Prefer a nearby phrase boundary to a break mid-phrase.
    let width = |s: &str| s.chars().map(|c| if c >= '\u{2e80}' { 2usize } else { 1 }).sum::<usize>();
    let total = width(&joined);
    let (_, _, split) = previous.match_indices(' ').filter_map(|(i, _)| {
        let (left, right) = (&joined[..i], &joined[i + 1..]);
        let a = width(left);
        let b = total - a - 1;
        if a.max(b) > 48 || left.ends_with(char::is_whitespace) || right.starts_with(char::is_whitespace) {
            return None;
        }
        let bonus = if left.ends_with([',', ';', ':', '،', '，']) { 6 } else { 0 };
        let article = english && left.split_whitespace().next_back().is_some_and(|word|
            ["a", "an", "the"].iter().any(|article| word.eq_ignore_ascii_case(article)));
        Some((article, a.abs_diff(b).saturating_sub(bonus), i))
    }).min()?;
    Some(format!("{}\n{}", &joined[..split], &joined[split + 1..]))
}

// One private stdin per alignment. A live Draft is the sole strong owner;
// moving it into Save or dismissing the picker does not retire that take.
pub(crate) fn run_task(
    command: &mut std::process::Command, request: &Value, owner: Option<&std::sync::Weak<()>>,
) -> Result<Value, ()> {
    use std::{io::{Read,Write}, process::Stdio, thread, time::{Duration,Instant}};
    let cancelled = || owner.is_some_and(|token| token.strong_count() == 0);
    let timeout = runner_timeout(request)?;
    let mut data = serde_json::to_vec(request).map_err(|_| ())?;
    if data.len() > 1024 * 1024 || cancelled() { return Err(()); }
    data.push(b'\n');
    let mut child = command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null())
        .spawn().map_err(|_| ())?;
    let mut input = child.stdin.take().ok_or(())?;
    let stdout = child.stdout.take().ok_or(())?;
    let (cancel, control) = std::sync::mpsc::channel::<()>();
    let scoped = owner.is_some();
    let writer = thread::spawn(move || {
        input.write_all(&data)?;
        if scoped && control.recv().is_ok() { input.write_all(b"cancel\n")?; }
        Ok::<_, std::io::Error>(())
    });
    let reader = thread::spawn(move || {
        let mut out = Vec::new();
        stdout.take(16*1024*1024 + 1).read_to_end(&mut out).map_err(|_| ())?;
        if out.len() > 16*1024*1024 { return Err(()); }
        serde_json::from_slice::<Value>(&out).map_err(|_| ())
    });
    let mut until = Instant::now() + timeout;
    let mut cancelling = false;
    let success = loop {
        if !cancelling && cancelled() {
            cancelling = true;
            let _ = cancel.send(());
            // Let WorkerClient send the cooperative cancellation and reap
            // only its own child. Keep its existing 30 second grace period.
            until = until.min(Instant::now() + Duration::from_secs(35));
        }
        match child.try_wait() {
            Ok(Some(status)) => break status.success(),
            Ok(None) if Instant::now() < until => thread::sleep(Duration::from_millis(30)),
            _ => { let _ = child.kill(); let _ = child.wait(); break false; }
        }
    };
    drop(cancel);
    let sent = writer.join();
    let response = reader.join();
    if !success || cancelling || cancelled() { return Err(()); }
    sent.map_err(|_| ())?.map_err(|_| ())?;
    response.map_err(|_| ())?
}

pub(crate) fn validated_srt(request: &Value, result: &Value) -> Result<String, ()> {
    for key in ["session", "sampleRate", "frames", "language"] {
        if request[key] != result[key] {
            return Err(());
        }
    }
    let frames = request["frames"].as_u64().ok_or(())?;
    let rate = request["sampleRate"].as_u64().ok_or(())?;
    if !(8000..=384000).contains(&rate) || frames > u32::MAX as u64 {
        return Err(());
    }
    let mut remaining = request["text"].as_str().ok_or(())?.trim_start();
    let mut rows: Vec<Value> = Vec::new();
    let english = request["language"].as_str().is_some_and(|tag|
        tag.split('-').next().is_some_and(|lang| lang.eq_ignore_ascii_case("en")));
    let mut last_start = 0;
    let mut word_space = false;
    let mut last = 0;
    let ms = |t: u64| (t * 1000 + rate / 2) / rate;
    for row in result["segments"].as_array().ok_or(())? {
        let start = row["startFrame"].as_u64().ok_or(())?;
        let end = row["endFrame"].as_u64().ok_or(())?;
        let text = row["text"].as_str().ok_or(())?.trim();
        if text.is_empty() || start < last || start >= end || end > frames || ms(start) >= ms(end) {
            return Err(());
        }
        let rest = remaining.strip_prefix(text).ok_or(())?;
        remaining = rest.trim_start();
        let can_join = word_space && start == last && (end - start) * 4 < 3 * rate
            && end - last_start <= 6 * rate;
        word_space = rest.len() - remaining.len() == 1 && rest.starts_with(' ');
        last = end;
        if can_join {
            if let Some(prior) = rows.last_mut() {
                if let Some(lines) = reflow_tail(prior["text"].as_str().ok_or(())?, text, english) {
                    prior["end"] = json!(ms(end) as f64 / 1000.);
                    prior["text"] = Value::String(lines);
                    continue;
                }
            }
        }
        last_start = start;
        rows.push(json!({"start":ms(start) as f64/1000., "end":ms(end) as f64/1000., "text":text}));
    }
    if !remaining.is_empty() {
        return Err(());
    }
    crate::export::render_srt(&json!({"segments":rows})).map_err(|_| ())
}

#[cfg(test)]
mod cue_tests {
    use super::*;

    fn two(first: &str, separator: &str, last: &str, a: u64, b: u64, c: u64) -> String {
        let mut r = json!({"session":"session","language":"en","sampleRate":16000,"frames":c,
            "text":format!("{first}{separator}{last}")});
        let result = json!({"session":"session","language":"en","sampleRate":16000,"frames":c,
            "segments":[{"startFrame":0,"endFrame":a,"text":first},
                        {"startFrame":b,"endFrame":c,"text":last}]});
        let text = validated_srt(&r, &result).unwrap();
        r["text"] = json!(format!("{first}{separator}later"));
        assert!(validated_srt(&r, &result).is_err());
        text
    }

    #[test]
    fn only_join_contiguous_short_continuations() {
        let first = "Today we can meet near the old railway station, where the bus will be waiting for";
        let joined = two(first, " ", "you.", 64000, 64000, 66560);
        assert_eq!(joined.matches(" --> ").count(), 1);
        assert!(joined.contains("00:00:00,000 --> 00:00:04,160"));
        assert_eq!(joined.lines().skip(2).take(2).collect::<Vec<_>>().join(" "), format!("{first} you."));
        for separate in [
            two(first, " ", "you.",64000,64001,66560),
            two(&format!("{first}?"), " ", "Yes.",64000,64000,66560),
            two(first, "\n", "Yes.",64000,64000,66560),
            two(first, " ", "- Yes.",64000,64000,66560),
            two(first, " ", "you.",64000,64000,76000),
            two(first, " ", "you.",95200,95200,96960),
            two("你好", "", "世界。",64000,64000,66560),
            two(&"a".repeat(80), " ", "you.",64000,64000,66560),
        ] {
            assert_eq!(separate.matches(" --> ").count(),2);
        }
    }

    #[test]
    #[ignore = "requires an existing, approved local recording timing receipt"]
    fn render_existing_timing_receipt() {
        let dir = std::path::PathBuf::from(std::env::var_os("OPENCC_TIMING_REPLAY").unwrap());
        let mut request: Value = serde_json::from_slice(&std::fs::read(dir.join("request.json")).unwrap()).unwrap();
        let result: Value = serde_json::from_slice(&std::fs::read(dir.join("timing.json")).unwrap()).unwrap();
        let rendered = validated_srt(&request, &result).unwrap();
        let body = rendered.trim_end().split("\n\n").map(|block| {
            block.lines().skip(2).collect::<Vec<_>>().join(" ")
        }).collect::<Vec<_>>().join(" ");
        assert_eq!(body, request["text"].as_str().unwrap());
        request["session"] = json!("different-session");
        assert!(validated_srt(&request, &result).is_err());
        let mut output = std::fs::OpenOptions::new().write(true).create_new(true).open(dir.join("reflow.srt")).unwrap();
        std::io::Write::write_all(&mut output, rendered.as_bytes()).unwrap();
    }
}

#[test]
#[ignore = "requires staged TaskHost, original named recording and preinstalled alignment assets"]
fn alignment_obeys_take_ownership() {
    use std::{path::PathBuf, process::Command, sync::Arc, time::{Duration,Instant}};
    let root=PathBuf::from(std::env::var_os("OPENCC_TIMING_CONTROL_FIXTURE").unwrap());
    let fixture:Value=serde_json::from_slice(&std::fs::read(root.join("input.json")).unwrap()).unwrap();
    let command = || {
        let runner=std::path::Path::new(fixture["runner"].as_str().unwrap());
        let mut c=Command::new(runner);
        c.current_dir(runner.parent().unwrap())
            .arg(fixture["worker"].as_str().unwrap()).arg(&root)
            .arg("--live-align-recording").arg(fixture["cache"].as_str().unwrap())
            .arg(fixture["resources"].as_str().unwrap());
        #[cfg(windows)] {
            use std::os::windows::process::CommandExt;
            c.creation_flags(0x08000000);
        }
        c
    };
    let request=&fixture["request"];
    let gone=Arc::downgrade(&Arc::new(()));
    assert!(run_task(&mut command(),request,Some(&gone)).is_err());
    let retired=Arc::new(());
    let watch=Arc::downgrade(&retired);
    let active=Arc::new(());
    let second=Arc::downgrade(&active);
    let started=Instant::now();
    let release=std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(350));
        drop(retired);
    });
    assert!(run_task(&mut command(),request,Some(&watch)).is_err());
    release.join().unwrap();
    let elapsed=started.elapsed();
    assert!(elapsed>=Duration::from_millis(350) && second.strong_count()==1);
    println!("retired task returned after {} ms",elapsed.as_millis());
    let valid=Instant::now();
    let value=run_task(&mut command(),request,Some(&second)).unwrap();
    for field in ["frames","sampleRate","language","session"] {
        assert_eq!(value[field],request[field]);
    }
    assert_eq!(value["segments"],fixture["expected"]);
    println!("retained task returned {} exact cues in {} ms",value["segments"].as_array().unwrap().len(),valid.elapsed().as_millis());
    drop(active);
}
