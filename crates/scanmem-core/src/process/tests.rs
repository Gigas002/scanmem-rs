use rustix::process::Pid;

use super::*;

#[test]
fn attach_to_a_nonexistent_pid_fails() {
    // `/proc/<pid>/mem` doesn't exist for a pid that doesn't exist, so this needs no
    // privilege and touches no real process.
    let pid = Pid::from_raw(i32::MAX - 1).expect("pid literal is non-zero");
    assert!(Process::attach(pid).is_err());
}

#[test]
fn mem_and_maps_paths_are_built_from_the_pid() {
    let pid = Pid::from_raw(1234).expect("pid literal is non-zero");
    assert_eq!(mem_path(pid), "/proc/1234/mem");
    assert_eq!(maps_path(pid), "/proc/1234/maps");
}

#[cfg(target_os = "linux")]
mod ptrace_calls {
    use rustix::io::Errno;
    use rustix::process::Pid;

    use super::super::ptrace;
    use crate::error::ScanmemError;

    /// A pid no process has: above any `pid_max`.
    fn no_such_pid() -> Pid {
        Pid::from_raw(i32::MAX - 1).expect("pid literal is non-zero")
    }

    #[test]
    fn seizing_a_missing_process_reports_it_exited() {
        assert!(matches!(
            ptrace::seize(no_such_pid()),
            Err(ScanmemError::ProcessExited)
        ));
        assert!(matches!(
            ptrace::interrupt(no_such_pid()),
            Err(ScanmemError::ProcessExited)
        ));
    }

    #[test]
    fn waiting_for_a_process_that_is_not_ours_fails() {
        let err = ptrace::wait_stop(no_such_pid()).unwrap_err();
        assert!(
            matches!(&err, ScanmemError::Io(io) if io.raw_os_error() == Some(Errno::CHILD.raw_os_error())),
            "{err:?}"
        );
    }

    #[test]
    fn wait_statuses_decode_to_stops() {
        use ptrace::{Stop, stop_of};

        let stopped = |signal: i32, event: i32| 0x7f | (signal << 8) | (event << 16);
        assert_eq!(
            stop_of(stopped(libc::SIGSTOP, libc::PTRACE_EVENT_STOP)),
            Stop::Interrupted
        );
        assert_eq!(
            stop_of(stopped(libc::SIGUSR1, 0)),
            Stop::Signal(libc::SIGUSR1)
        );
        // Exited with status 0, and killed by SIGKILL.
        assert_eq!(stop_of(0), Stop::Exited);
        assert_eq!(stop_of(libc::SIGKILL), Stop::Exited);
    }

    #[test]
    fn errno_values_map_to_errors() {
        assert!(matches!(
            ptrace::ptrace_error(Errno::SRCH),
            ScanmemError::ProcessExited
        ));
        assert!(matches!(
            ptrace::ptrace_error(Errno::PERM),
            ScanmemError::Ptrace(code) if code == Errno::PERM.raw_os_error()
        ));
    }
}
