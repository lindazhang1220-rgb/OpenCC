//! Ownership-scoped native-driver launch. No shell, PID lookup, process scan,
//! named job, host-job changes, or breakaway flags are used here.
//!
//! On Windows the exact CreateProcessW handle is assigned to a private
//! KILL_ON_JOB_CLOSE job and membership is verified before its suspended primary
//! thread is resumed. The job covers CreateProcess descendants, not launches
//! delegated to an unrelated service. Root exit alone is never cleanup proof.
//! https://learn.microsoft.com/windows/win32/procthread/job-objects
//! https://learn.microsoft.com/windows/win32/api/processthreadsapi/nf-processthreadsapi-createprocessw
//!
//! Non-Windows launches exist solely for explicitly enabled mock tests. They
//! manage only the direct child and do not establish Windows containment.

use std::ffi::OsString;
use std::io::{Read, Write};
use std::path::Path;

pub use implementation::{retry_retained_launch_cleanup, OwnedChild};

fn validate_launch(
    executable: &Path,
    args: &[String],
    environment: &[(OsString, OsString)],
) -> Result<(), String> {
    if !executable.is_absolute() {
        return Err("native executable must be an explicit absolute path".into());
    }
    if executable.as_os_str().to_string_lossy().contains('\0') {
        return Err("native executable path contains a NUL character".into());
    }
    if args.iter().any(|argument| argument.contains('\0')) {
        return Err("native argument contains a NUL character".into());
    }
    for (name, value) in environment {
        if name.is_empty() || name.to_string_lossy().contains(['=', '\0']) {
            return Err("native environment variable name is invalid".into());
        }
        if value.to_string_lossy().contains('\0') {
            return Err("native environment variable value contains a NUL character".into());
        }
    }
    Ok(())
}

// Microsoft C/C++ argument escaping, without a shell. argv[0] has different
// parsing rules and is built separately in command_line below.
// https://learn.microsoft.com/cpp/c-language/parsing-c-command-line-arguments
#[cfg(any(windows, test))]
fn quote_windows_argument(argument: &[u16]) -> Result<Vec<u16>, String> {
    const QUOTE: u16 = b'"' as u16;
    const SLASH: u16 = b'\\' as u16;
    if argument.contains(&0) {
        return Err("native command line contains a NUL character".into());
    }
    let mut quoted = vec![QUOTE];
    let mut backslashes = 0;
    for &character in argument {
        if character == SLASH {
            backslashes += 1;
        } else {
            let count = if character == QUOTE {
                backslashes * 2 + 1
            } else {
                backslashes
            };
            quoted.extend(std::iter::repeat(SLASH).take(count));
            quoted.push(character);
            backslashes = 0;
        }
    }
    quoted.extend(std::iter::repeat(SLASH).take(backslashes * 2));
    quoted.push(QUOTE);
    Ok(quoted)
}

#[cfg(windows)]
mod implementation {
    use super::*;
    use std::alloc::{alloc, dealloc, Layout};
    use std::cmp::Ordering;
    use std::ffi::{c_void, OsStr};
    use std::fs::File;
    use std::mem::{size_of, zeroed};
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use std::ptr::{null, null_mut, NonNull};
    use windows_sys::Win32::Foundation::{
        GetLastError, SetHandleInformation, ERROR_ALREADY_EXISTS, ERROR_INSUFFICIENT_BUFFER, HANDLE, HANDLE_FLAG_INHERIT,
        WAIT_FAILED, WAIT_OBJECT_0, WAIT_TIMEOUT,
    };
    use windows_sys::Win32::Globalization::{
        CompareStringOrdinal, CSTR_EQUAL, CSTR_GREATER_THAN, CSTR_LESS_THAN,
    };
    use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;
    use windows_sys::Win32::System::Environment::{
        FreeEnvironmentStringsW, GetEnvironmentStringsW,
    };
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, IsProcessInJob,
        JobObjectBasicAccountingInformation, JobObjectExtendedLimitInformation,
        QueryInformationJobObject, SetInformationJobObject, TerminateJobObject,
        JOBOBJECT_BASIC_ACCOUNTING_INFORMATION, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };
    use windows_sys::Win32::System::Pipes::CreatePipe;
    use windows_sys::Win32::System::Threading::{
        CreateProcessW, DeleteProcThreadAttributeList, GetExitCodeProcess, GetProcessId,
        InitializeProcThreadAttributeList, ResumeThread, TerminateProcess,
        UpdateProcThreadAttribute, WaitForSingleObject, CREATE_NO_WINDOW, CREATE_SUSPENDED,
        CREATE_UNICODE_ENVIRONMENT, EXTENDED_STARTUPINFO_PRESENT, LPPROC_THREAD_ATTRIBUTE_LIST,
        PROCESS_INFORMATION, PROC_THREAD_ATTRIBUTE_HANDLE_LIST, PROC_THREAD_ATTRIBUTE_JOB_LIST, STARTF_USESTDHANDLES,
        STARTUPINFOEXW,
    };

    fn error(operation: &str) -> String {
        format!("{operation}: {}", std::io::Error::last_os_error())
    }

    fn raw(handle: &OwnedHandle) -> HANDLE {
        handle.as_raw_handle()
    }

    // SAFETY: callers pass only valid newly-created, uniquely owned Win32 handles.
    unsafe fn own(handle: HANDLE) -> OwnedHandle {
        unsafe { OwnedHandle::from_raw_handle(handle) }
    }

    fn wide(value: &OsStr, label: &str) -> Result<Vec<u16>, String> {
        let value: Vec<u16> = value.encode_wide().collect();
        if value.contains(&0) {
            Err(format!("{label} contains a NUL character"))
        } else {
            Ok(value)
        }
    }

    fn command_line(executable: &[u16], args: &[String]) -> Result<Vec<u16>, String> {
        if executable.contains(&0) || executable.contains(&(b'"' as u16)) {
            return Err("native executable path contains an invalid Win32 character".into());
        }
        // MSVC treats argv[0] specially: backslashes are literal here. Quotes
        // cannot occur in a valid Windows filename, and outer quotes preserve
        // path spaces without changing UTF-16 or trailing backslashes.
        let mut command = vec![b'"' as u16];
        command.extend_from_slice(executable);
        command.push(b'"' as u16);
        for argument in args {
            command.push(b' ' as u16);
            command.extend(quote_windows_argument(
                &argument.encode_utf16().collect::<Vec<_>>(),
            )?);
        }
        command.push(0);
        if command.len() > 32_767 {
            return Err("native command line exceeds the Win32 UTF-16 length limit".into());
        }
        Ok(command)
    }

    fn compare_names(left: &[u16], right: &[u16]) -> Result<Ordering, String> {
        let left_len = i32::try_from(left.len()).map_err(|_| "environment name is too long")?;
        let right_len = i32::try_from(right.len()).map_err(|_| "environment name is too long")?;
        // Explicit lengths avoid needing NUL terminators; ignore-case ordinal
        // comparison is independent of the user's locale.
        match unsafe { CompareStringOrdinal(left.as_ptr(), left_len, right.as_ptr(), right_len, 1) }
        {
            CSTR_LESS_THAN => Ok(Ordering::Less),
            CSTR_EQUAL => Ok(Ordering::Equal),
            CSTR_GREATER_THAN => Ok(Ordering::Greater),
            _ => Err(error("CompareStringOrdinal")),
        }
    }

    struct InheritedEnvironment(*mut u16);
    impl Drop for InheritedEnvironment {
        fn drop(&mut self) {
            unsafe {
                FreeEnvironmentStringsW(self.0);
            }
        }
    }

    fn child_environment(overrides: &[(OsString, OsString)]) -> Result<Vec<u16>, String> {
        let source = unsafe { GetEnvironmentStringsW() };
        if source.is_null() {
            return Err(error("GetEnvironmentStringsW"));
        }
        let _source_owner = InheritedEnvironment(source);
        let mut entries: Vec<(Vec<u16>, Vec<u16>)> = Vec::new();
        let mut cursor = source;
        // SAFETY: GetEnvironmentStringsW returns a system-owned double-NUL
        // terminated UTF-16 block, kept alive by _source_owner throughout parsing.
        unsafe {
            while *cursor != 0 {
                let mut length = 0;
                while *cursor.add(length) != 0 {
                    length += 1;
                }
                let entry = std::slice::from_raw_parts(cursor, length);
                // Preserve hidden drive-current-directory entries such as =C:.
                let separator = entry
                    .iter()
                    .enumerate()
                    .skip(1)
                    .find_map(|(index, &unit)| (unit == b'=' as u16).then_some(index))
                    .ok_or("inherited Windows environment has an invalid entry")?;
                entries.push((entry[..separator].to_vec(), entry[separator + 1..].to_vec()));
                cursor = cursor.add(length + 1);
            }
        }
        for (name, value) in overrides {
            let name = wide(name, "native environment name")?;
            let value = wide(value, "native environment value")?;
            if name.is_empty() || name.contains(&(b'=' as u16)) {
                return Err("native environment variable name is invalid".into());
            }
            // Later overrides win; Path and PATH refer to the same Windows key.
            for index in (0..entries.len()).rev() {
                if compare_names(&entries[index].0, &name)? == Ordering::Equal {
                    entries.remove(index);
                }
            }
            entries.push((name, value));
        }
        let mut comparison_error = None;
        entries.sort_by(|left, right| match compare_names(&left.0, &right.0) {
            Ok(order) => order,
            Err(message) => {
                comparison_error = Some(message);
                left.0.cmp(&right.0)
            }
        });
        if let Some(message) = comparison_error {
            return Err(message);
        }
        let mut block = Vec::new();
        for (name, value) in entries {
            block.extend(name);
            block.push(b'=' as u16);
            block.extend(value);
            block.push(0);
        }
        if block.is_empty() {
            block.push(0);
        }
        block.push(0);
        // This local block, never std::env::set_var, carries session tokens only
        // to this newly-created child. No parent environment mutation is made.
        Ok(block)
    }

    fn pipe(parent_reads: bool) -> Result<(OwnedHandle, OwnedHandle), String> {
        let attributes = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: null_mut(),
            bInheritHandle: 1,
        };
        let mut read = null_mut();
        let mut write = null_mut();
        if unsafe { CreatePipe(&mut read, &mut write, &attributes, 0) } == 0 {
            return Err(error("CreatePipe"));
        }
        let read = unsafe { own(read) };
        let write = unsafe { own(write) };
        let (parent, child) = if parent_reads {
            (read, write)
        } else {
            (write, read)
        };
        if unsafe { SetHandleInformation(raw(&parent), HANDLE_FLAG_INHERIT, 0) } == 0 {
            return Err(error("SetHandleInformation(parent pipe)"));
        }
        Ok((parent, child))
    }

    // Opaque Win32 attribute storage needs stable allocation and proper alignment.
    struct Attributes {
        storage: NonNull<u8>,
        layout: Layout,
        initialized: bool,
    }
    impl Attributes {
        fn handles(handles: &[HANDLE; 3], jobs: Option<&[HANDLE; 1]>) -> Result<Self, String> {
            let count=if jobs.is_some(){2}else{1};
            let mut size = 0;
            let sizing_result =
                unsafe { InitializeProcThreadAttributeList(null_mut(), count, 0, &mut size) };
            if sizing_result != 0
                || unsafe { GetLastError() } != ERROR_INSUFFICIENT_BUFFER
                || size == 0
            {
                return Err(error("InitializeProcThreadAttributeList(size)"));
            }
            let layout = Layout::from_size_align(size, 16)
                .map_err(|_| "invalid Win32 process attribute allocation")?;
            let storage = NonNull::new(unsafe { alloc(layout) })
                .ok_or("could not allocate Win32 process attributes")?;
            let mut attributes = Self {
                storage,
                layout,
                initialized: false,
            };
            if unsafe { InitializeProcThreadAttributeList(attributes.as_ptr(), count, 0, &mut size) }
                == 0
            {
                return Err(error("InitializeProcThreadAttributeList"));
            }
            attributes.initialized = true;
            if unsafe {
                UpdateProcThreadAttribute(
                    attributes.as_ptr(),
                    0,
                    PROC_THREAD_ATTRIBUTE_HANDLE_LIST as usize,
                    handles.as_ptr().cast::<c_void>(),
                    size_of::<[HANDLE; 3]>(),
                    null_mut(),
                    null(),
                )
            } == 0
            {
                return Err(error("UpdateProcThreadAttribute(handle allowlist)"));
            }
            if let Some(jobs)=jobs{
                if unsafe{UpdateProcThreadAttribute(attributes.as_ptr(),0,PROC_THREAD_ATTRIBUTE_JOB_LIST as usize,jobs.as_ptr().cast::<c_void>(),size_of::<[HANDLE;1]>(),null_mut(),null())}==0{return Err(error("UpdateProcThreadAttribute(atomic private job)"));}
            }
            Ok(attributes)
        }
        fn as_ptr(&self) -> LPPROC_THREAD_ATTRIBUTE_LIST {
            self.storage.as_ptr().cast()
        }
    }
    impl Drop for Attributes {
        fn drop(&mut self) {
            unsafe {
                if self.initialized {
                    DeleteProcThreadAttributeList(self.as_ptr());
                }
                dealloc(self.storage.as_ptr(), self.layout);
            }
        }
    }

    // Owns a never-resumed root during the failure-prone assignment phase.
    // Failure cleanup never control-opens a PID or touches the enclosing host job.
    struct LaunchGuard {
        process: Option<OwnedHandle>,
        thread: Option<OwnedHandle>,
        job: Option<OwnedHandle>,
        assigned: bool,
    }
    static RETAINED_LAUNCHES: std::sync::OnceLock<std::sync::Mutex<Vec<LaunchGuard>>> =
        std::sync::OnceLock::new();
    impl LaunchGuard {
        fn clean(&self) -> bool {
            let root = self.process.as_ref().map_or(
                true,
                |p| unsafe { WaitForSingleObject(raw(p), 0) } == WAIT_OBJECT_0,
            );
            if !root {
                return false;
            }
            if !self.assigned {
                return true;
            }
            let Some(job) = self.job.as_ref() else {
                return false;
            };
            let mut info: JOBOBJECT_BASIC_ACCOUNTING_INFORMATION = unsafe { zeroed() };
            (unsafe {
                QueryInformationJobObject(
                    raw(job),
                    JobObjectBasicAccountingInformation,
                    (&mut info as *mut JOBOBJECT_BASIC_ACCOUNTING_INFORMATION).cast(),
                    size_of::<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>() as u32,
                    null_mut(),
                )
            }) != 0
                && info.ActiveProcesses == 0
        }
        fn terminate_exact(&self) {
            unsafe {
                if let Some(job) = &self.job {
                    let _ = TerminateJobObject(raw(job), 1);
                }
                if let Some(process) = &self.process {
                    if WaitForSingleObject(raw(process), 0) != WAIT_OBJECT_0 {
                        let _ = TerminateProcess(raw(process), 1);
                    }
                }
            }
        }
        fn abort(&mut self, cause: String) -> String {
            let end = std::time::Instant::now() + std::time::Duration::from_secs(5);
            while !self.clean() && std::time::Instant::now() < end {
                self.terminate_exact();
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            if self.clean() {
                return cause;
            }
            // Retain original suspended process/thread/private Job handles.
            // No PID reopen and no loss of cleanup proof on a launch failure.
            let owner = LaunchGuard {
                process: self.process.take(),
                thread: self.thread.take(),
                job: self.job.take(),
                assigned: self.assigned,
            };
            RETAINED_LAUNCHES
                .get_or_init(|| std::sync::Mutex::new(Vec::new()))
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .push(owner);
            format!("{cause}; owned launch cleanup: retained_unconfirmed")
        }
    }
    pub fn retry_retained_launch_cleanup(deadline: std::time::Duration) -> Result<bool, String> {
        if deadline > std::time::Duration::from_secs(30) {
            return Err("native_launch_cleanup_deadline_invalid".into());
        }
        let end = std::time::Instant::now() + deadline;
        let mut owners = RETAINED_LAUNCHES
            .get_or_init(|| std::sync::Mutex::new(Vec::new()))
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        loop {
            let mut index = 0;
            while index < owners.len() {
                owners[index].terminate_exact();
                if owners[index].clean() {
                    owners.remove(index);
                } else {
                    index += 1;
                }
            }
            if owners.is_empty() {
                return Ok(true);
            }
            if std::time::Instant::now() >= end {
                return Ok(false);
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }
    impl Drop for LaunchGuard {
        fn drop(&mut self) {
            if let Some(process) = &self.process {
                unsafe {
                    if let Some(job) = &self.job {
                        TerminateJobObject(raw(job), 1);
                    }
                    // Original process handle only; also covers failed assignment.
                    if WaitForSingleObject(raw(process), 0) != WAIT_OBJECT_0 {
                        TerminateProcess(raw(process), 1);
                    }
                }
            }
        }
    }

    pub struct OwnedChild {
        process: OwnedHandle,
        job: OwnedHandle,
        stdin: Option<File>,
        stdout: Option<File>,
        stderr: Option<File>,
        exit_code: Option<i32>,
    }

    impl OwnedChild {
        pub fn id(&self) -> u32 {
            unsafe { GetProcessId(raw(&self.process)) }
        }
        pub fn spawn(
            executable: &Path,
            args: &[String],
            environment: &[(OsString, OsString)],
        ) -> Result<Self, String> {
            Self::spawn_owned(executable, args, environment, None, None)
        }
        pub fn spawn_in_directory(
            executable: &Path,
            args: &[String],
            environment: &[(OsString, OsString)],
            cwd: &Path,
        ) -> Result<Self, String> {
            if !cwd.is_absolute() || cwd.as_os_str().to_string_lossy().contains('\0') {
                return Err("native_owned_cwd_invalid".into());
            }
            Self::spawn_owned(executable, args, environment, Some(cwd), None)
        }
        pub fn spawn_in_named_directory(executable:&Path,args:&[String],environment:&[(OsString,OsString)],cwd:&Path,job_name:&str)->Result<Self,String>{
            if !cwd.is_absolute()||cwd.as_os_str().to_string_lossy().contains('\0')||job_name.is_empty(){return Err("native_owned_cwd_or_job_invalid".into());}
            Self::spawn_owned(executable,args,environment,Some(cwd),Some(job_name))
        }
        fn spawn_owned(
            executable: &Path,
            args: &[String],
            environment: &[(OsString, OsString)],
            cwd: Option<&Path>,
            job_name:Option<&str>,
        ) -> Result<Self, String> {
            validate_launch(executable, args, environment)?;
            if !retry_retained_launch_cleanup(std::time::Duration::ZERO)? {
                return Err("native_owned_launch_cleanup_pending".into());
            }
            let mut executable_wide = wide(executable.as_os_str(), "native executable path")?;
            let mut command = command_line(&executable_wide, args)?;
            executable_wide.push(0);
            let environment_block = child_environment(environment)?;
            let current_directory = cwd
                .map(|path| {
                    let mut value = wide(path.as_os_str(), "native owned cwd")?;
                    value.push(0);
                    Ok::<_, String>(value)
                })
                .transpose()?;
            let job_name_wide=job_name.map(|name|{let mut value=wide(OsStr::new(name),"native job name")?;value.push(0);Ok::<_,String>(value)}).transpose()?;
            let job = unsafe { CreateJobObjectW(null(), job_name_wide.as_ref().map_or(null(),|v|v.as_ptr())) };
            if job.is_null() {
                return Err(error("CreateJobObjectW(private anonymous job)"));
            }
            let job = unsafe { own(job) };
            if job_name.is_some()&&unsafe{GetLastError()}==ERROR_ALREADY_EXISTS{return Err("native_job_name_already_exists".into());}
            let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { zeroed() };
            // Deliberately no BREAKAWAY_OK or SILENT_BREAKAWAY_OK.
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            if unsafe {
                SetInformationJobObject(
                    raw(&job),
                    JobObjectExtendedLimitInformation,
                    (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
                    size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                )
            } == 0
            {
                return Err(error("SetInformationJobObject(KILL_ON_JOB_CLOSE)"));
            }

            let (stdin, child_stdin) = pipe(false)?;
            let (stdout, child_stdout) = pipe(true)?;
            let (stderr, child_stderr) = pipe(true)?;
            // No job, root, parent stream, or unrelated inheritable handle is in
            // the child allowlist. These three handles stay live through creation.
            let child_handles = [raw(&child_stdin), raw(&child_stdout), raw(&child_stderr)];
            // Atomic assignment in CreateProcess closes the parent-death gap
            // before a separately assigned suspended root could be orphaned.
            let jobs=[raw(&job)];
            let attributes = Attributes::handles(&child_handles,job_name.map(|_|&jobs))?;
            let mut startup: STARTUPINFOEXW = unsafe { zeroed() };
            startup.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
            startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
            startup.StartupInfo.hStdInput = child_handles[0];
            startup.StartupInfo.hStdOutput = child_handles[1];
            startup.StartupInfo.hStdError = child_handles[2];
            startup.lpAttributeList = attributes.as_ptr();
            let mut process_info: PROCESS_INFORMATION = unsafe { zeroed() };
            if unsafe {
                CreateProcessW(
                    executable_wide.as_ptr(),
                    command.as_mut_ptr(),
                    null(),
                    null(),
                    1,
                    CREATE_SUSPENDED
                        | CREATE_UNICODE_ENVIRONMENT
                        | EXTENDED_STARTUPINFO_PRESENT
                        | CREATE_NO_WINDOW,
                    environment_block.as_ptr().cast(),
                    current_directory
                        .as_ref()
                        .map_or(null(), |value| value.as_ptr()),
                    &startup.StartupInfo,
                    &mut process_info,
                )
            } == 0
            {
                return Err(error("CreateProcessW(suspended native driver)"));
            }
            let mut launch = LaunchGuard {
                process: Some(unsafe { own(process_info.hProcess) }),
                thread: Some(unsafe { own(process_info.hThread) }),
                job: Some(job),
                assigned: job_name.is_some(),
            };
            drop(attributes);
            drop(child_stdin);
            drop(child_stdout);
            drop(child_stderr);
            let root_handle = raw(launch.process.as_ref().unwrap());
            let job_handle = raw(launch.job.as_ref().unwrap());
            if job_name.is_none()&&unsafe { AssignProcessToJobObject(job_handle, root_handle) } == 0 {
                return Err(launch.abort(error("AssignProcessToJobObject(exact suspended root)")));
            }
            launch.assigned = true;
            let mut inside = 0;
            if unsafe { IsProcessInJob(root_handle, job_handle, &mut inside) } == 0 {
                return Err(launch.abort(error("IsProcessInJob(private-job proof)")));
            }
            if inside == 0 {
                return Err(launch.abort(
                    "exact native root membership in its private job was not verified".into(),
                ));
            }
            let suspension_count = unsafe { ResumeThread(raw(launch.thread.as_ref().unwrap())) };
            if suspension_count != 1 {
                let cause = if suspension_count == u32::MAX {
                    error("ResumeThread")
                } else {
                    format!(
                        "native primary thread had unexpected suspension count {suspension_count}"
                    )
                };
                return Err(launch.abort(cause));
            }
            launch.thread.take();
            Ok(Self {
                process: launch.process.take().unwrap(),
                job: launch.job.take().unwrap(),
                stdin: Some(File::from(stdin)),
                stdout: Some(File::from(stdout)),
                stderr: Some(File::from(stderr)),
                exit_code: None,
            })
        }

        pub fn take_stdin(&mut self) -> Result<Box<dyn Write + Send>, String> {
            self.stdin
                .take()
                .map(|pipe| Box::new(pipe) as Box<dyn Write + Send>)
                .ok_or_else(|| "native child stdin was already taken or closed".into())
        }
        pub fn take_stdout(&mut self) -> Result<Box<dyn Read + Send>, String> {
            self.stdout
                .take()
                .map(|pipe| Box::new(pipe) as Box<dyn Read + Send>)
                .ok_or_else(|| "native child stdout was already taken".into())
        }
        pub fn take_stderr(&mut self) -> Result<Box<dyn Read + Send>, String> {
            self.stderr
                .take()
                .map(|pipe| Box::new(pipe) as Box<dyn Read + Send>)
                .ok_or_else(|| "native child stderr was already taken".into())
        }
        pub fn try_wait(&mut self) -> Result<Option<i32>, String> {
            if let Some(code) = self.exit_code {
                return Ok(Some(code));
            }
            match unsafe { WaitForSingleObject(raw(&self.process), 0) } {
                WAIT_TIMEOUT => Ok(None),
                WAIT_OBJECT_0 => {
                    let mut code = 0;
                    if unsafe { GetExitCodeProcess(raw(&self.process), &mut code) } == 0 {
                        return Err(error("GetExitCodeProcess(exact native root)"));
                    }
                    // Wait signal, not STILL_ACTIVE, proves exit. 259 is a valid
                    // application exit code; preserve all Win32 exit-code bits.
                    self.exit_code = Some(code as i32);
                    Ok(self.exit_code)
                }
                WAIT_FAILED => Err(error("WaitForSingleObject(exact native root)")),
                result => Err(format!("unexpected native root wait result {result}")),
            }
        }
        pub fn terminate(&mut self) -> Result<(), String> {
            self.stdin.take();
            if unsafe { TerminateJobObject(raw(&self.job), 1) } == 0 {
                return Err(error("TerminateJobObject(private native job)"));
            }
            Ok(())
        }
        pub fn cleanup_complete(&mut self) -> Result<bool, String> {
            let root_exited = self.try_wait()?.is_some();
            let mut accounting: JOBOBJECT_BASIC_ACCOUNTING_INFORMATION = unsafe { zeroed() };
            if unsafe {
                QueryInformationJobObject(
                    raw(&self.job),
                    JobObjectBasicAccountingInformation,
                    (&mut accounting as *mut JOBOBJECT_BASIC_ACCOUNTING_INFORMATION).cast(),
                    size_of::<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>() as u32,
                    null_mut(),
                )
            } == 0
            {
                return Err(error("QueryInformationJobObject(private job accounting)"));
            }
            Ok(root_exited && accounting.ActiveProcesses == 0)
        }
    }
    impl Drop for OwnedChild {
        fn drop(&mut self) {
            self.stdin.take();
            // Best effort termination, then the non-inherited owned job handle
            // is closed by OwnedHandle and independently enforces kill-on-close.
            unsafe {
                TerminateJobObject(raw(&self.job), 1);
            }
        }
    }
}
