// A snapshot contains only a bounded suffix. Offsets refer to the unabridged
// UTF-8 transcript, so retiring a displayed cue never changes saved text.
struct CaptionText {
    start: usize,
    committed_end: usize,
    text: String,
}
impl CaptionText {
    fn new(committed: &str, tail: &str) -> Self {
        fn suffix(s: &str) -> &str {
            s.char_indices().rev().nth(511).map_or(s, |(i, _)| &s[i..])
        }
        let stable = suffix(committed);
        let mut text = String::from(stable);
        // A new English preview may arrive without its leading space after
        // a completed sentence. Only format the join, never the transcript
        // or its byte offsets. Do not guess across a clipped preview.
        let draft = suffix(tail);
        if draft.len() == tail.len() && Self::sentence_join(stable, draft) {
            text.push(' ');
        }
        text.push_str(draft);
        Self {
            start: committed.len() - stable.len(),
            committed_end: committed.len(),
            text,
        }
    }

    fn sentence_join(stable: &str, draft: &str) -> bool {
        let Some(body) = stable.strip_suffix(['.', '!', '?']) else { return false };
        let Some(word) = body.split_whitespace().next_back() else { return false };
        let mut next = draft.bytes();
        word.len() > 1 && word.bytes().all(|b| b.is_ascii_alphabetic())
            && next.next().is_some_and(|b| b.is_ascii_uppercase())
            && next.next().is_some_and(|b| b.is_ascii_lowercase())
    }

    fn visible_after(&self, retired: usize) -> String {
        if retired > self.committed_end {
            return String::new();
        }
        let text = self.text.get(retired.saturating_sub(self.start)..).unwrap_or_default();
        // A decoder can settle the previous sentence's period only on the
        // next utterance. Hide that detached stop on the overlay alone.
        // Keep decimal points, ellipses, and snapshots clipped by the buffer.
        let text = if retired > 0 && retired >= self.start {
            let fresh = text.trim_start();
            match fresh.strip_prefix('.') {
                Some(rest) if rest.is_empty() || rest.starts_with(char::is_whitespace) => rest,
                _ => fresh,
            }
        } else { text };
        text.split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }
}

#[cfg(test)]
#[test]
fn caption_sentence_join_preserves_source_offsets() {
    let first = "之前。 So choose for yourself to make a rush or tarry here.";
    let preview = CaptionText::new(first, "Brave.");
    assert_eq!(preview.visible_after(0), format!("{first} Brave."));
    assert_eq!(preview.visible_after("之前。 ".len()), "So choose for yourself to make a rush or tarry here. Brave.");
    assert_eq!(preview.committed_end, first.len());
    assert_eq!(preview.visible_after(first.len()), "Brave.");
    assert_eq!(CaptionText::new(first, " Bravely").visible_after(0), format!("{first} Bravely"));
    for (a,b) in [("3.","14"),("U.","S."),("hello.","com"),("example.org/next.","Item"),
                  ("完整。","下一句"),("word","ing"),("Use .","NET"),("What?","!")] {
        assert_eq!(CaptionText::new(a,b).visible_after(0),format!("{a}{b}"));
    }
    assert_eq!(CaptionText::new("One. Two.", "").visible_after(0), "One. Two.");
}

// A preparation callback or elapsed wall time does not prove audio was captured.
pub(crate) fn capture_clock(frames: u64, rate: u64) -> Option<String> {
    if frames == 0 || rate == 0 { return None; }
    let seconds = frames / rate;
    let mmss = format!("{:02}:{:02}", (seconds / 60) % 60, seconds % 60);
    Some(if seconds < 3600 { mmss } else { format!("{}:{mmss}", seconds / 3600) })
}

#[cfg(test)]
#[test]
fn capture_clock_uses_received_frames_only() {
    assert_eq!(capture_clock(0, 48000), None);
    assert_eq!(capture_clock(10, 0), None);
    assert_eq!(capture_clock(1, 48000).as_deref(), Some("00:00"));
    assert_eq!(capture_clock(44100*3599, 44100).as_deref(), Some("59:59"));
    assert_eq!(capture_clock(48000*3675, 48000).as_deref(), Some("1:01:15"));
}
