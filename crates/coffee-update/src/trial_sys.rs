//! The few Darwin operations the trial needs, behind safe wrappers.

use std::ffi::{CString, OsStr, c_char, c_int, c_void};
use std::fs::File;
use std::os::fd::{FromRawFd, IntoRawFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};

unsafe extern "C" {
    fn renamex_np(from: *const c_char, to: *const c_char, flags: u32) -> c_int;
    fn mkfifo(path: *const c_char, mode: u16) -> c_int;
    fn setsid() -> c_int;
    fn sigprocmask(how: c_int, set: *const u32, old: *mut u32) -> c_int;
    fn fcntl(fd: c_int, cmd: c_int, ...) -> c_int;
    fn close(fd: c_int) -> c_int;
    fn proc_pidpath(pid: c_int, buffer: *mut c_void, size: u32) -> c_int;
    #[link_name = "write"]
    fn os_write(fd: c_int, bytes: *const c_void, count: usize) -> isize;
}

fn path(path: &Path) -> Result<CString, String> { CString::new(path.as_os_str().as_bytes()).map_err(|_| "path contains NUL".into()) }

/// Whether process `pid` runs a program from inside `dir`, wherever `dir` was moved since it started.
pub(crate) fn runs_from(pid: u32, dir: &Path) -> bool {
    let Some(name) = dir.file_name() else { return false };
    let mut buffer = [0u8; 4096];
    // SAFETY: the buffer is valid for the given size until proc_pidpath returns its length.
    let n = unsafe { proc_pidpath(pid as c_int, buffer.as_mut_ptr().cast(), buffer.len() as u32) };
    if n <= 0 { return false; }
    let path = Path::new(OsStr::from_bytes(&buffer[..n as usize]));
    path.ancestors().any(|ancestor| ancestor.file_name() == Some(name))
}

pub(crate) fn exchange(a: &Path, b: &Path) -> Result<(), String> {
    let a = path(a)?;
    let b = path(b)?;
    // SAFETY: two live NUL-terminated paths; RENAME_SWAP exchanges both names atomically.
    if unsafe { renamex_np(a.as_ptr(), b.as_ptr(), 2) } != 0 { return Err(std::io::Error::last_os_error().to_string()); }
    Ok(())
}

pub(crate) fn fifo(at: &Path) -> Result<(), String> {
    let at = path(at)?;
    // SAFETY: a NUL-terminated new FIFO path with user-only permissions.
    if unsafe { mkfifo(at.as_ptr(), 0o600) } != 0 { return Err(std::io::Error::last_os_error().to_string()); }
    Ok(())
}

pub(crate) fn watcher(args: &[String]) -> Result<(i32, u32), String> {
    let mut command = Command::new("/bin/bash");
    command.arg("-c").arg(include_str!("watcher.sh")).arg("coffee-update-watcher").args(args)
        .stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null());
    // SAFETY: after fork this closure only calls the async-signal-safe setsid and sigprocmask
    // (3 is SIG_SETMASK, and Darwin's sigset_t is a u32), without allocation.
    unsafe {
        command.pre_exec(|| {
            if setsid() < 0 || sigprocmask(3, &0, std::ptr::null_mut()) < 0 { Err(std::io::Error::last_os_error()) } else { Ok(()) }
        });
    }
    let mut child = command.spawn().map_err(|e| e.to_string())?;
    let pid = child.id();
    let fd = child.stdin.take().ok_or("watcher has no input pipe")?.into_raw_fd();
    // SAFETY: fd belongs to the just-created pipe; F_SETFD/FD_CLOEXEC and F_SETFL/O_NONBLOCK
    // keep it out of children and make main-thread control writes nonblocking.
    unsafe {
        if fcntl(fd, 2, 1) < 0 || fcntl(fd, 4, 4) < 0 {
            close(fd);
            return Err(std::io::Error::last_os_error().to_string());
        }
    }
    std::thread::spawn(move || { let _ = child.wait(); });
    Ok((fd, pid))
}

pub(crate) fn message(fd: i32, text: &str) -> Result<(), String> {
    // SAFETY: the descriptor is owned by the transaction across hot generations; text is valid
    // for its length. Darwin returns EPIPE (Rust ignores SIGPIPE) if the watcher has left.
    let n = unsafe { os_write(fd, text.as_ptr().cast(), text.len()) };
    if n != text.len() as isize { return Err(std::io::Error::last_os_error().to_string()); }
    Ok(())
}

pub(crate) fn release(fd: i32) {
    // SAFETY: only the transaction's current generation closes the raw descriptor, once.
    unsafe { drop(File::from_raw_fd(fd)); }
}
