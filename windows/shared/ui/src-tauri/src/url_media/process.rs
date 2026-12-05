use super::{check_cancel, Result};
use std::{
    io::{BufRead, BufReader, Read},
    path::Path,
    sync::{atomic::AtomicBool, mpsc},
    thread,
    time::{Duration, Instant},
};

#[cfg(windows)]
#[allow(dead_code)]
#[path = "windows_job.rs"]
mod windows_job;

const LINE_LIMIT: u64 = 64 * 1024;
const DRAIN_LIMIT: Duration = Duration::from_secs(8);

enum Frame {
    Line(Vec<u8>, bool),
    Closed,
    Fault,
}

pub(crate) enum Activity<'a> {
    Line { bytes: &'a [u8], stderr: bool },
    Poll,
}

fn stream(
    input: Box<dyn Read + Send>,
    stderr: bool,
    line_limit: u64,
    send: mpsc::SyncSender<Frame>,
) {
    thread::spawn(move || {
        let mut input = BufReader::new(input);
        loop {
            let mut line = Vec::new();
            match (&mut input)
                .take(line_limit + 1)
                .read_until(b'\n', &mut line)
            {
                Ok(0) => {
                    let _ = send.send(Frame::Closed);
                    break;
                }
                Ok(size) if size as u64 <= line_limit => {
                    while line.last().is_some_and(|b| *b == b'\r' || *b == b'\n') {
                        line.pop();
                    }
                    if send.send(Frame::Line(line, stderr)).is_err() {
                        break;
                    }
                }
                _ => {
                    let _ = send.send(Frame::Fault);
                    break;
                }
            }
        }
    });
}

pub(crate) struct Options {
    deadline: Duration,
    line_limit: u64,
    control_stdin: bool,
}
impl Options {
    pub(crate) fn separation() -> Self {
        Self {
            deadline: Duration::from_secs(24 * 60 * 60),
            line_limit: LINE_LIMIT,
            control_stdin: false,
        }
    }

    pub(super) fn connectivity() -> Self {
        Self {
            deadline: Duration::from_secs(7),
            line_limit: LINE_LIMIT,
            control_stdin: false,
        }
    }

    pub(super) fn metadata(max: usize) -> Self {
        Self {
            deadline: Duration::from_secs(90),
            line_limit: max as u64,
            control_stdin: false,
        }
    }
    pub(super) fn download() -> Self {
        Self {
            deadline: Duration::from_secs(2 * 60 * 60),
            line_limit: LINE_LIMIT,
            control_stdin: true,
        }
    }
    pub(super) fn probe() -> Self {
        Self {
            deadline: Duration::from_secs(45),
            line_limit: LINE_LIMIT,
            control_stdin: false,
        }
    }
}
pub(crate) fn run(
    executable: &Path,
    args: &[String],
    directory: &Path,
    flag: &AtomicBool,
    options: Options,
    mut receive: impl FnMut(Activity<'_>) -> Result<()>,
) -> Result<()> {
    check_cancel(flag)?;
    let (mut process, stdout, stderr) =
        platform::start(executable, args, directory, options.control_stdin)?;
    let (send, recv) = mpsc::sync_channel(24);
    stream(stdout, false, options.line_limit, send.clone());
    stream(stderr, true, LINE_LIMIT, send);
    let start = Instant::now();
    let mut failure = None;
    let mut closing = None;
    let mut closed = 0;
    let mut last_poll = start;
    loop {
        if failure.is_none() {
            if let Err(error) = check_cancel(flag) {
                failure = Some(error);
            } else if start.elapsed() > options.deadline {
                failure = Some("url_process_timeout");
            }
        }
        if failure.is_some() {
            let _ = process.terminate();
        }
        let exit = process.poll().unwrap_or_else(|error| {
            failure.get_or_insert(error);
            None
        });
        if exit.is_some() || failure.is_some() {
            let until = closing.get_or_insert_with(Instant::now);
            if closed == 2 && process.drained() == Ok(true) {
                if let Some(error) = failure {
                    return Err(error);
                }
                return if exit == Some(0) {
                    Ok(())
                } else {
                    Err("url_tool_process_failed")
                };
            }
            if until.elapsed() >= DRAIN_LIMIT {
                let _ = process.terminate();
                return Err("url_process_cleanup_pending");
            }
        }
        match recv.recv_timeout(Duration::from_millis(30)) {
            Ok(Frame::Line(line, stderr)) if failure.is_none() => {
                if let Err(error) = receive(Activity::Line {
                    bytes: &line,
                    stderr,
                }) {
                    failure = Some(error);
                }
            }
            Ok(Frame::Closed) => closed += 1,
            Ok(Frame::Fault) => {
                failure.get_or_insert("url_tool_output_invalid");
                closed += 1;
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                closed = 2;
                thread::sleep(Duration::from_millis(25));
            }
            _ => {}
        }
        if failure.is_none()
            && closing.is_none()
            && last_poll.elapsed() >= Duration::from_millis(250)
        {
            last_poll = Instant::now();
            if let Err(error) = receive(Activity::Poll) {
                failure = Some(error);
            }
        }
    }
}

type Output = Box<dyn Read + Send>;

#[cfg(windows)]
mod platform {
    use super::*;
    use std::{ffi::OsString, io::Write};
    pub(super) struct Child(windows_job::OwnedChild, Option<Box<dyn Write + Send>>);

    pub(super) fn start(
        executable: &Path,
        arguments: &[String],
        directory: &Path,
        keep_stdin: bool,
    ) -> Result<(Child, Output, Output)> {
        let environment = [
            (OsString::from("PYTHONNOUSERSITE"), OsString::from("1")),
            (
                OsString::from("PYTHONDONTWRITEBYTECODE"),
                OsString::from("1"),
            ),
        ];
        let mut child = windows_job::OwnedChild::spawn_in_directory(
            executable,
            arguments,
            &environment,
            directory,
        )
        .map_err(|_| {
            if windows_job::retry_retained_launch_cleanup(Duration::from_millis(300)) == Ok(true) {
                "url_tool_launch_failed"
            } else {
                "url_process_cleanup_pending"
            }
        })?;
        // The qualified AutoSubs launcher assigns the suspended child to a
        // kill-on-close job before it can start Deno/FFmpeg processes.
        let stdin = child
            .take_stdin()
            .map_err(|_| "url_process_cleanup_pending")?;
        let control = keep_stdin.then_some(stdin);
        let stdout = child
            .take_stdout()
            .map_err(|_| "url_process_cleanup_pending")?;
        let stderr = child
            .take_stderr()
            .map_err(|_| "url_process_cleanup_pending")?;
        Ok((Child(child, control), stdout, stderr))
    }
    impl Child {
        pub(super) fn poll(&mut self) -> Result<Option<i32>> {
            self.0.try_wait().map_err(|_| "url_tool_wait_failed")
        }
        pub(super) fn terminate(&mut self) -> Result<()> {
            self.1.take();
            self.0.terminate().map_err(|_| "url_tool_terminate_failed")
        }
        pub(super) fn drained(&mut self) -> Result<bool> {
            self.0
                .cleanup_complete()
                .map_err(|_| "url_process_cleanup_pending")
        }
    }
}

// AutoSubs' non-reaping process-group observation. The unreaped direct child
// reserves the group ID until its descendants have been signalled.
#[cfg(unix)]
mod platform {
    use super::*;
    use std::{
        io,
        os::unix::process::CommandExt,
        process::{Child as NativeChild, Command, Stdio},
    };
    pub(super) struct Child {
        child: NativeChild,
        root: libc::pid_t,
        exit: Option<i32>,
        reaped: bool,
        signalled: bool,
    }
    pub(super) fn start(
        executable: &Path,
        arguments: &[String],
        directory: &Path,
        keep_stdin: bool,
    ) -> Result<(Child, Output, Output)> {
        let mut child = Command::new(executable)
            .args(arguments)
            .current_dir(directory)
            .env("PYTHONNOUSERSITE", "1")
            .env("PYTHONDONTWRITEBYTECODE", "1")
            .stdin(if keep_stdin {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0)
            .spawn()
            .map_err(|_| "url_tool_launch_failed")?;
        let root = child.id() as libc::pid_t;
        let stdout = child.stdout.take().unwrap();
        let stderr = child.stderr.take().unwrap();
        Ok((
            Child {
                child,
                root,
                exit: None,
                reaped: false,
                signalled: false,
            },
            Box::new(stdout),
            Box::new(stderr),
        ))
    }
    impl Child {
        pub(super) fn poll(&mut self) -> Result<Option<i32>> {
            if self.exit.is_some() {
                return Ok(self.exit);
            }
            let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
            let rc = unsafe {
                libc::waitid(
                    libc::P_PID,
                    self.root as libc::id_t,
                    &mut info,
                    libc::WEXITED | libc::WNOHANG | libc::WNOWAIT,
                )
            };
            if rc != 0 {
                if io::Error::last_os_error().kind() == io::ErrorKind::Interrupted {
                    return Ok(None);
                }
                return Err("url_tool_wait_failed");
            }
            if unsafe { info.si_pid() } == self.root {
                self.exit = Some(if info.si_code == libc::CLD_EXITED {
                    unsafe { info.si_status() }
                } else {
                    -1
                });
            }
            Ok(self.exit)
        }
        pub(super) fn terminate(&mut self) -> Result<()> {
            if self.signalled || self.reaped {
                return Ok(());
            }
            self.child.stdin.take();
            let result = unsafe { libc::kill(-self.root, libc::SIGKILL) };
            let errno = io::Error::last_os_error().raw_os_error();
            if result != 0
                && errno != Some(libc::ESRCH)
                && !(errno == Some(libc::EPERM) && self.poll()?.is_some())
            {
                return Err("url_tool_terminate_failed");
            }
            self.signalled = true;
            Ok(())
        }
        pub(super) fn drained(&mut self) -> Result<bool> {
            if self.poll()?.is_none() {
                return Ok(false);
            }
            if !self.reaped {
                self.terminate()?;
                self.child.wait().map_err(|_| "url_tool_wait_failed")?;
                self.reaped = true;
            }
            let result = unsafe { libc::kill(-self.root, 0) };
            Ok(result == -1 && io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH))
        }
    }
    impl Drop for Child {
        fn drop(&mut self) {
            if !self.reaped {
                let _ = self.terminate();
                let _ = self.child.try_wait();
            }
        }
    }
}
