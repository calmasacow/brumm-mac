use std::{
    io,
    os::windows::{ffi::OsStrExt, io::OwnedHandle, process::CommandExt},
    process::{Child, Command, Stdio},
};
use windows_sys::Win32::{
    Foundation::CloseHandle,
    System::Threading::{CREATE_NO_WINDOW, OpenProcess, PROCESS_TERMINATE, TerminateProcess},
};

pub fn detach(mut cmd: Command) -> io::Result<()> {
    cmd.creation_flags(CREATE_NO_WINDOW).spawn().map(|_| ())
}

pub fn kill(pid: u32) {
    unsafe {
        let process = OpenProcess(PROCESS_TERMINATE, 0, pid);
        if !process.is_null() {
            TerminateProcess(process, 1);
            CloseHandle(process);
        }
    }
}

pub fn spawn_tied(cmd: Command, read: OwnedHandle, write: OwnedHandle) -> io::Result<Child> {
    Command::new(std::env::current_exe()?)
        .arg("--internal-chrome-pipe")
        .arg(
            cmd.get_args()
                .find_map(|arg| arg.to_str()?.strip_prefix("--user-data-dir="))
                .ok_or_else(|| io::Error::other("missing Chrome profile"))?,
        )
        .stdin(Stdio::from(read))
        .stdout(Stdio::from(write))
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
}

// Chrome expects C runtime descriptors 3 and 4. Set them up in a separate
// process so descriptor changes cannot affect the daemon's other threads.
pub fn chrome_pipe() -> io::Result<()> {
    use windows_sys::Win32::System::{JobObjects::*, Threading::GetCurrentProcess};
    unsafe extern "C" {
        fn _dup2(fd: i32, to: i32) -> i32;
        fn _close(fd: i32) -> i32;
        fn _wspawnv(mode: i32, path: *const u16, argv: *const *const u16) -> isize;
    }
    let chrome = crate::chrome::path();
    let path: Vec<u16> = chrome.as_os_str().encode_wide().chain(Some(0)).collect();
    let profile = std::env::args_os()
        .nth(2)
        .ok_or_else(|| io::Error::other("missing Chrome profile"))?;
    let mut profile_arg = std::ffi::OsString::from("--user-data-dir=");
    profile_arg.push(profile);
    let mut args = vec![std::ffi::OsString::from("chrome.exe")];
    args.extend(
        crate::chrome::args()
            .into_iter()
            .map(std::ffi::OsString::from),
    );
    args.extend(
        [
            "--remote-debugging-pipe",
            "--no-first-run",
            "--no-default-browser-check",
            "about:blank",
        ]
        .map(std::ffi::OsString::from),
    );
    args.push(profile_arg);
    let args: Vec<Vec<u16>> = args
        .iter()
        .map(|a| {
            let raw: Vec<u16> = a.encode_wide().collect();
            if raw.contains(&34) || raw.last() == Some(&92) {
                return Err(io::Error::other("invalid Chrome argument"));
            }
            Ok([vec![34], raw, vec![34, 0]].concat())
        })
        .collect::<io::Result<_>>()?;
    let argv: Vec<_> = args
        .iter()
        .map(|a| a.as_ptr())
        .chain(Some(std::ptr::null()))
        .collect();
    unsafe {
        let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if job.is_null() {
            return Err(io::Error::last_os_error());
        }
        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        if SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            (&raw const limits).cast(),
            size_of_val(&limits) as u32,
        ) == 0
            || AssignProcessToJobObject(job, GetCurrentProcess()) == 0
        {
            return Err(io::Error::last_os_error());
        }
        if _dup2(0, 3) != 0 || _dup2(1, 4) != 0 {
            return Err(io::Error::other("cannot attach Chrome playback pipes"));
        }
        _close(0);
        _close(1);
        if _wspawnv(0, path.as_ptr(), argv.as_ptr()) != 0 {
            return Err(io::Error::other("Chrome exited unsuccessfully"));
        }
        // The OS closes the job handle on helper exit, including on termination.
    }
    Ok(())
}
