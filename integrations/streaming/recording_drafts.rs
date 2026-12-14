//! Drafts belong to the Live window. Only an actual first audio packet can
//! retire a previous take. A failed save keeps the exact audio and timed text.
use std::sync::Mutex;

// Check both names before consuming background alignment. Even audio-only
// saves cannot share a stem with an unrelated subtitle. Exclusive creation
// at publication remains authoritative if a file appears after this check.
pub(crate) fn check_new_take_path(path: &std::path::Path) -> Result<(), &'static str> {
    let srt = path.with_extension("srt");
    for candidate in [path, srt.as_path()] {
        match std::fs::symlink_metadata(candidate) {
            Ok(_) => return Err("recording_name_taken"),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err("save"),
        }
    }
    Ok(())
}

// Only applies to an explicitly requested recording. A lost target or
// partial insertion must not cost the user the only copy of the utterance.
// A silent take with nothing to insert still expires in the ordinary way.
pub(crate) fn undelivered(outcome: Option<&str>, text: &str) -> bool {
    match outcome {
        Some("interrupted" | "delivery-unconfirmed") => true,
        Some("not-inserted") => !text.trim().is_empty(),
        _ => false,
    }
}

struct Take<T> {
    session: String,
    recover: bool,
    saved: bool,
    // Temporarily removed while the native picker or the file writer owns it.
    value: Option<T>,
}

struct State<T> {
    receiving: Option<String>,
    takes: Vec<Take<T>>,
}

pub(crate) struct Drafts<T>(Mutex<State<T>>);

impl<T> Default for Drafts<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Drafts<T> {
    pub const fn new() -> Self {
        Self(Mutex::new(State {
            receiving: None,
            takes: Vec::new(),
        }))
    }

    // Insert recovered recordings before the current process's takes.
    // Only user action may retire these; first_audio must leave them alone.
    pub(crate) fn restore(&self, session: &str, load: impl FnOnce() -> Option<T>) -> bool {
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if state.receiving.as_deref() == Some(session)
            || state.takes.iter().any(|t| t.session == session) { return false; }
        let Some(value) = load() else { return false };
        state.takes.insert(0, Take {session: session.to_owned(), recover: true, saved: false, value: Some(value)});
        true
    }

    pub fn begin(&self, session: &str) {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).receiving = Some(session.to_owned());
    }

    pub fn first_audio(
        &self,
        session: &str,
        frames: u64,
        rate: u64,
        mut discard: impl FnMut(&mut T),
    ) {
        if frames == 0 || rate == 0 {
            return;
        }
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if state.receiving.as_deref() != Some(session) {
            return;
        }
        state.takes.retain_mut(|take| {
            if take.recover || take.session == session {
                return true;
            }
            let Some(value) = take.value.as_mut() else {
                return true;
            };
            discard(value);
            false
        });
    }

    pub fn complete(&self, session: &str, value: T, recover: bool) -> bool {
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if state.receiving.as_deref() != Some(session)
            || state.takes.iter().any(|t| t.session == session)
        {
            return false;
        }
        state.receiving = None;
        state.takes.push(Take {
            session: session.to_owned(),
            recover,
            saved: false,
            value: Some(value),
        });
        true
    }

    // The picker can be open for minutes. Pin this take, not the audio thread.
    // Cancellation is neutral, a failed write protects the draft, a successful
    // save makes the temporary copy replaceable again.
    #[cfg(test)]
    pub fn save<R, E>(
        &self,
        session: &str,
        write: impl FnOnce(&mut T) -> Result<Option<R>, E>,
    ) -> Option<Result<Option<R>, E>> {
        self.save_with(session, write, |_| true)
    }

    pub fn save_recording<E>(
        &self,
        session: &str,
        write: impl FnOnce(&mut T) -> Result<Option<serde_json::Value>, E>,
    ) -> Option<Result<Option<serde_json::Value>, E>> {
        // Publishing just the audio is not final when timed text can be
        // recovered. Keep this take through fresh input and the close guard.
        self.save_with(session, write, |receipt| receipt["subtitlePending"] != true)
    }

    fn save_with<R, E>(
        &self,
        session: &str,
        write: impl FnOnce(&mut T) -> Result<Option<R>, E>,
        complete: impl FnOnce(&R) -> bool,
    ) -> Option<Result<Option<R>, E>> {
        let mut value = {
            let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
            state
                .takes
                .iter_mut()
                .find(|t| t.session == session)?
                .value
                .take()?
        };
        let result = write(&mut value);
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(take) = state
            .takes
            .iter_mut()
            .find(|t| t.session == session && t.value.is_none())
        {
            match &result {
                Ok(Some(receipt)) => {
                    take.saved = complete(receipt);
                    take.recover = !take.saved;
                }
                Ok(None) => {}
                Err(_) => take.recover = true,
            }
            take.value = Some(value);
        }
        Some(result)
    }

    // Background timing may finish while the native Save picker owns the
    // draft. Protect only that take; never resurrect a retired recording.
    pub fn protect_unsaved(&self, session: &str) {
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(take) = state.takes.iter_mut().find(|t| t.session == session && !t.saved) {
            take.recover = true;
        }
    }

    // The OS picker owns value while saving. Never allow the close button
    // to retire a pending write, including Save As on a published recording.
    pub fn needs_confirmation(&self) -> bool {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .takes
            .iter()
            .any(|take| !take.saved || take.value.is_none())
    }

    pub fn discard_unsaved(&self, id: &str, discard: impl FnOnce(&mut T) -> bool) -> bool {
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if state.takes.iter().any(|take| take.value.is_none()) {
            return false;
        }
        let Some(pos) = state.takes.iter().rposition(|take| !take.saved) else {
            return false;
        };
        let take = &mut state.takes[pos];
        if take.session != id || !take.value.as_mut().is_some_and(discard) {
            return false;
        }
        state.takes.remove(pos);
        true
    }

    #[cfg(target_os = "macos")]
    pub fn clear(&self) {
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        state.receiving = None;
        state.takes.clear();
    }
}

#[test]
fn confirmed_save_survives_next_capture() {
    let drafts = Drafts::new();
    drafts.begin("meeting");
    assert!(drafts.complete("meeting", "original", false));
    let write = drafts.save("meeting", |first| {
        // Hold the write across the next take's first audio. These calls
        // must not wait for the writer or release the original audio.
        drafts.begin("next");
        drafts.first_audio("next", 480, 48000, |_| panic!("pinned recording"));
        assert!(drafts.needs_confirmation());
        assert!(!drafts.discard_unsaved("meeting", |_| true));
        assert!(drafts.save("meeting", |_| Ok::<_, ()>(Some(()))).is_none());
        assert!(drafts.complete("next", "second", false));
        assert_eq!(*first, "original");
        Err::<Option<()>, _>("full")
    });
    assert_eq!(write, Some(Err("full")));
    assert!(drafts.discard_unsaved("next", |take| *take == "second"));
    drafts.begin("third");
    drafts.first_audio("third", 480, 48000, |_| panic!("failed save"));
    assert_eq!(drafts.save("meeting", |take| Ok::<_, ()>(Some(*take))), Some(Ok(Some("original"))));
    assert!(!drafts.needs_confirmation());
}
