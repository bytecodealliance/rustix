use rustix::io;
use rustix::process::*;

#[test]
fn test_parent_process_death_signal() {
    dbg!(parent_process_death_signal().unwrap());
}

#[test]
fn test_trace_status() {
    dbg!(trace_status(None).unwrap());
}

#[test]
fn test_reaper_status() {
    match set_reaper_status(false).unwrap_err() {
        io::Errno::INVAL => (),
        io::Errno::PERM => return, // FreeBSD 12 doesn't support this
        err => panic!("{:?}", err),
    };
    set_reaper_status(true).unwrap();
    let status_while_acq = dbg!(get_reaper_status(None).unwrap());
    set_reaper_status(false).unwrap();
    let status_while_rel = dbg!(get_reaper_status(None).unwrap());
    assert!(status_while_acq.flags.contains(ReaperStatusFlags::OWNED));
    assert!(!status_while_rel.flags.contains(ReaperStatusFlags::OWNED));
}

#[test]
fn test_reaper_pids() {
    dbg!(get_reaper_pids(None).unwrap());
}

#[test]
fn test_reaper_kill_no_failed_pid() {
    // `reaper_kill` without flags signals the reaper's whole domain, which
    // in the shared test binary would include other tests' children. Run the
    // real test in a re-executed copy of this binary, where the domain
    // contains only this test's own child.
    if std::env::var_os("RUSTIX_REAPER_KILL_TEST_INNER").is_none() {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "procctl::test_reaper_kill_no_failed_pid",
                "--exact",
                "--nocapture",
            ])
            .env("RUSTIX_REAPER_KILL_TEST_INNER", "1")
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        // libtest exits successfully even when the filter matches no test, so
        // also require that the inner test actually ran.
        assert!(
            output.status.success() && stdout.contains("test result: ok. 1 passed;"),
            "{stdout}"
        );
        return;
    }

    if let Err(err) = set_reaper_status(true) {
        // FreeBSD 12 doesn't support reaper status.
        assert!(
            matches!(err, io::Errno::INVAL | io::Errno::PERM),
            "{:?}",
            err
        );
        return;
    }

    let mut child = std::process::Command::new("sleep")
        .arg("30")
        .spawn()
        .unwrap();

    let result = reaper_kill(None, Signal::TERM, false, None).unwrap();
    assert_eq!(result.killed, 1);
    // FreeBSD reports "no failures" as -1 in `rk_fpid`; it must surface as
    // `None` rather than a bogus negative `Pid`.
    assert_eq!(result.first_failed, None);

    let status = child.wait().unwrap();
    assert!(!status.success());
}

#[test]
fn test_trapcap() {
    assert_eq!(trap_cap_behavior(None).unwrap(), TrapCapBehavior::Disable);
    set_trap_cap_behavior(None, TrapCapBehavior::Enable).unwrap();
    assert_eq!(trap_cap_behavior(None).unwrap(), TrapCapBehavior::Enable);
    set_trap_cap_behavior(None, TrapCapBehavior::Disable).unwrap();
    assert_eq!(trap_cap_behavior(None).unwrap(), TrapCapBehavior::Disable);
}

#[test]
fn test_no_new_privs() {
    match no_new_privs(None) {
        Ok(flag) => assert!(!flag),
        Err(io::Errno::INVAL) => return, // FreeBSD 12 doesn't support this
        Err(err) => panic!("{:?}", err),
    };
    set_no_new_privs(None).unwrap();
    assert!(no_new_privs(None).unwrap());
    // No going back but, well, we're not gonna execute SUID binaries from the
    // test suite.
}
