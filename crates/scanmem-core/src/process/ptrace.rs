//! Raw `ptrace(2)` calls — the only unsafe code in this crate, limited to seizing,
//! interrupting and detaching a tracee — and waiting for its stop (`waitpid(2)` through
//! `rustix`). Reading and writing memory is safe Rust layered on top in [`super`].
//!
//! `rustix` has no `ptrace`, so the requests and their constants come from `libc`; they are
//! Linux-specific (this crate's only
//! supported platform, see workspace docs), so the real implementation is gated on
//! `target_os = "linux"`; other platforms get a stub that reports `ENOSYS` instead of failing to
//! compile, so the rest of the crate stays buildable for contributors on other host platforms.

// The workspace denies unsafe code; `ptrace(2)` has no safe form (DECISIONS.md).
#![allow(unsafe_code)]

use rustix::{io::Errno, process::Pid};

use crate::error::ScanmemError;

/// Seizes `pid` (`PTRACE_SEIZE`): becomes its tracer without stopping it or sending it a
/// signal. Pair with [`interrupt`] to stop it.
#[cfg(target_os = "linux")]
pub(super) fn seize(pid: Pid) -> Result<(), ScanmemError> {
    match request(libc::PTRACE_SEIZE, pid, 0) {
        // A zombie can't be seized: EPERM, though access was checked when attaching.
        Err(Errno::PERM) if is_zombie(pid) => Err(ScanmemError::ProcessExited),
        Err(Errno::PERM) => Err(ScanmemError::PermissionDenied),
        result => result.map_err(ptrace_error),
    }
}

/// Whether `pid` has exited and not been reaped yet (or is gone altogether).
#[cfg(target_os = "linux")]
fn is_zombie(pid: Pid) -> bool {
    match std::fs::read_to_string(format!("/proc/{}/stat", pid.as_raw_pid())) {
        // The state follows the parenthesised command name, which may contain anything.
        Ok(stat) => stat
            .rsplit_once(')')
            .is_some_and(|(_, rest)| rest.trim_start().starts_with(['Z', 'X'])),
        Err(_) => true,
    }
}

/// Stops a seized tracee (`PTRACE_INTERRUPT`); the stop is reported through [`wait_stop`].
#[cfg(target_os = "linux")]
pub(super) fn interrupt(pid: Pid) -> Result<(), ScanmemError> {
    request(libc::PTRACE_INTERRUPT, pid, 0).map_err(ptrace_error)
}

/// Detaches from a stopped tracee, resuming it and delivering `signal` (0 for none): the
/// signal that stopped it, if one arrived while it was being stopped.
#[cfg(target_os = "linux")]
pub(super) fn detach(pid: Pid, signal: i32) -> Result<(), ScanmemError> {
    request(libc::PTRACE_DETACH, pid, signal).map_err(ptrace_error)
}

/// How a tracee reported its stop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Stop {
    /// The `PTRACE_INTERRUPT` stop, or a group-stop: no signal to hand back.
    Interrupted,
    /// A signal arrived first, and the tracee stopped to report it; it must be delivered on
    /// detach, or the target never sees it.
    Signal(i32),
    /// The tracee exited or was killed.
    Exited,
}

/// Waits for the next stop of a seized tracee.
#[cfg(target_os = "linux")]
pub(super) fn wait_stop(pid: Pid) -> Result<Stop, ScanmemError> {
    use rustix::process::{WaitOptions, waitpid};

    // `__WALL`: wait for the tracee whether or not it reports to its parent with SIGCHLD.
    let options = WaitOptions::from_bits_retain(libc::__WALL as u32);
    let status = loop {
        match waitpid(Some(pid), options) {
            Ok(Some((_, status))) => break status,
            // Only `WNOHANG` returns without a status.
            Ok(None) => continue,
            Err(Errno::INTR) => continue,
            Err(err) => return Err(std::io::Error::from(err).into()),
        }
    };
    Ok(stop_of(status.as_raw()))
}

/// Decodes a raw `waitpid` status of a tracee (wait(2), ptrace(2)): stopped when the low byte
/// is `0x7f`, with the signal in the next byte and the ptrace event above it.
#[cfg(target_os = "linux")]
pub(super) fn stop_of(status: i32) -> Stop {
    if status & 0xff != 0x7f {
        return Stop::Exited;
    }
    if status >> 16 == libc::PTRACE_EVENT_STOP {
        Stop::Interrupted
    } else {
        Stop::Signal((status >> 8) & 0xff)
    }
}

/// The error for a failed request: a vanished tracee is [`ScanmemError::ProcessExited`].
#[cfg(target_os = "linux")]
pub(super) fn ptrace_error(errno: Errno) -> ScanmemError {
    if errno == Errno::SRCH {
        ScanmemError::ProcessExited
    } else {
        ScanmemError::Ptrace(errno.raw_os_error())
    }
}

/// Issues a `ptrace(2)` request against `pid` with a null `addr` and the given `data`.
#[cfg(target_os = "linux")]
fn request(request: libc::c_uint, pid: Pid, data: i32) -> Result<(), Errno> {
    // SAFETY: SEIZE, INTERRUPT and DETACH take no `addr`, and `data` as a plain integer
    // (options, or the signal to deliver), never as a pointer (ptrace(2)).
    let ret = unsafe {
        libc::ptrace(
            request,
            pid.as_raw_pid(),
            std::ptr::null_mut::<libc::c_void>(),
            data as usize as *mut libc::c_void,
        )
    };
    if ret == -1 {
        return Err(Errno::from_io_error(&std::io::Error::last_os_error()).unwrap_or(Errno::IO));
    }
    Ok(())
}

#[cfg(not(target_os = "linux"))]
pub(super) fn seize(_pid: Pid) -> Result<(), ScanmemError> {
    Err(ScanmemError::Ptrace(Errno::NOSYS.raw_os_error()))
}

#[cfg(not(target_os = "linux"))]
pub(super) fn interrupt(_pid: Pid) -> Result<(), ScanmemError> {
    Err(ScanmemError::Ptrace(Errno::NOSYS.raw_os_error()))
}

#[cfg(not(target_os = "linux"))]
pub(super) fn detach(_pid: Pid, _signal: i32) -> Result<(), ScanmemError> {
    Err(ScanmemError::Ptrace(Errno::NOSYS.raw_os_error()))
}

#[cfg(not(target_os = "linux"))]
pub(super) fn wait_stop(_pid: Pid) -> Result<Stop, ScanmemError> {
    Err(ScanmemError::Ptrace(Errno::NOSYS.raw_os_error()))
}
