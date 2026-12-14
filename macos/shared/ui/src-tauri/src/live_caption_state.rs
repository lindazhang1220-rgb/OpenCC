// The overlay hides old words after a pause. The unabridged transcript and
// audio timing used for Save are owned by live_recording and are never edited.
use std::time::{Duration, Instant};
include!("../../../../../integrations/streaming/caption_text.rs");

#[derive(Default)]
pub(super) struct Display {
    retired: usize,
    committed_end: usize,
    visible: String,
    changed: Option<Instant>,
}

impl Display {
    pub(super) fn update(&mut self, text: &str, tail: Option<&str>, now: Instant) -> Option<&str> {
        // Some providers publish provisional text only. Never invent a
        // finalized boundary from a preview or from a change in punctuation.
        let snapshot = match tail.and_then(|suffix| text.strip_suffix(suffix).map(|p| (p,suffix))) {
            Some((prefix, draft)) => CaptionText::new(prefix, draft),
            None => CaptionText::new("", text),
        };
        // A preview can become immutable without changing the displayed line.
        self.committed_end = snapshot.committed_end;
        let next = snapshot.visible_after(self.retired);
        if self.visible == next { return None; }
        self.visible = next;
        self.changed = (!self.visible.is_empty()).then_some(now);
        Some(&self.visible)
    }

    pub(super) fn expire(&mut self, now: Instant) -> bool {
        if !self.changed.is_some_and(|at| now.duration_since(at) >= Duration::from_millis(6500)) {
            return false;
        }
        self.retired = self.committed_end;
        self.changed = None;
        self.visible.clear();
        true
    }

    pub(super) fn finish(&self, text: &str) -> String {
        CaptionText::new(text,"").visible_after(self.retired)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pause_resume_and_final_keep_export_and_revisions_independent() {
        let mut shown = Display::default();
        let now = Instant::now();
        let later = now + Duration::from_millis(6500);
        let complete = "第一句. 第二句";
        assert_eq!(shown.update("第一句",Some("第一句"),now),Some("第一句"));
        assert_eq!(shown.update("第一句",Some(""),now+Duration::from_secs(3)),None);
        assert!(!shown.expire(later-Duration::from_millis(1)));
        assert!(shown.expire(later));
        assert_eq!(shown.finish("第一句"),"");
        assert_eq!(shown.update("第一句.",Some("."),later),None);
        assert_eq!(shown.update(complete,Some("第二句"),later),Some("第二句"));
        assert_eq!(shown.finish(complete),"第二句");
        assert_eq!(complete,"第一句. 第二句");
        assert!(shown.expire(later+Duration::from_secs(7)));
        assert_eq!(shown.finish("第一句. 修改后"),"修改后");
        let mut other=Display::default();
        assert_eq!(other.update("draft",None,now),Some("draft"));
        assert!(other.expire(later));
        assert_eq!(other.finish("corrected"),"corrected");
    }
}
