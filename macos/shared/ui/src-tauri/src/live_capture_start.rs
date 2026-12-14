//! Core Audio may block inside setup until the user answers macOS.
//! The opener owns only the native tap, never the UI, worker or recording.
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

pub(crate) fn open<T: Send + Sync + 'static>(
    tap: &Arc<T>,
    start: impl FnOnce(&T) -> i32 + Send + 'static,
    cancelled_before_pcm: impl Fn(&T) -> bool,
) -> Result<Option<i32>, &'static str> {
    // An unanswered system prompt must not accumulate additional opens.
    static OPENING: Mutex<()> = Mutex::new(());
    let owner = Arc::clone(tap);
    let (send, result) = mpsc::channel();
    std::thread::Builder::new()
        .name("OpenCC audio permission".into())
        .spawn(move || {
            let Ok(guard) = OPENING.try_lock() else {
                let _ = send.send(Err("audio_access"));
                return;
            };
            let code = start(&owner);
            drop(guard);
            let _ = send.send(Ok(code));
        })
        .map_err(|_| "source")?;
    loop {
        match result.recv_timeout(Duration::from_millis(35)) {
            Ok(code) => return code.map(Some),
            Err(mpsc::RecvTimeoutError::Disconnected) => return Err("source"),
            Err(mpsc::RecvTimeoutError::Timeout) if cancelled_before_pcm(tap) => return Ok(None),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stop_before_consent_retires_session_and_ignores_late_success() {
        struct Lease(mpsc::Sender<()>);
        impl Drop for Lease {
            fn drop(&mut self) {
                self.0.send(()).unwrap();
            }
        }
        let (release, released) = mpsc::channel();
        let tap = Arc::new(Lease(release));
        let (allow, consent) = mpsc::channel();
        let (entered, waiting) = mpsc::channel();
        let (stop, stopped) = mpsc::channel();
        let task = std::thread::spawn(move || {
            open(&tap, move |_| {
                entered.send(()).unwrap();
                consent.recv_timeout(Duration::from_secs(5)).unwrap();
                0
            }, |_| stopped.try_recv().is_ok())
        });
        waiting.recv_timeout(Duration::from_secs(2)).unwrap();
        stop.send(()).unwrap();
        assert_eq!(task.join().unwrap(), Ok(None));
        assert!(released.try_recv().is_err());
        assert_eq!(open(&Arc::new(()), |_| panic!("duplicate start"), |_| false),
                   Err("audio_access"));
        allow.send(()).unwrap();
        released.recv_timeout(Duration::from_secs(2)).unwrap();
        // A subsequent independent session may open. Once audio has begun
        // the caller must wait for ownership and perform the normal drain.
        assert_eq!(open(&Arc::new(()), |_| {
            std::thread::sleep(Duration::from_millis(70));
            0
        }, |_| false), Ok(Some(0)));
    }
}
