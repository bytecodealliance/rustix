use rustix::fd::{AsRawFd as _, BorrowedFd};
use rustix::fs::{fcntl_lock, FlockOperation};
use rustix::process::{fcntl_getlk, getppid, Flock, FlockType};
use serial_test::serial;
use std::fs::File;
use std::os::unix::process::CommandExt as _;
use std::process::Command;

#[test]
#[serial]
fn test_fcntl_getlk() {
    let f = tempfile::tempfile().unwrap();

    fcntl_lock(&f, FlockOperation::Unlock).unwrap();
    unsafe {
        child_process(&f, |fd| {
            let lock = fcntl_getlk(&fd, &Flock::from(FlockType::ReadLock)).unwrap();
            assert_eq!(lock, None);

            let lock = fcntl_getlk(&fd, &Flock::from(FlockType::WriteLock)).unwrap();
            assert_eq!(lock, None);
        })
    };

    fcntl_lock(&f, FlockOperation::LockShared).unwrap();
    unsafe {
        child_process(&f, |fd| {
            let lock = fcntl_getlk(&fd, &Flock::from(FlockType::ReadLock)).unwrap();
            assert_eq!(lock, None);

            let lock = fcntl_getlk(&fd, &Flock::from(FlockType::WriteLock)).unwrap();
            assert_eq!(lock.and_then(|l| l.pid), getppid());
        })
    };

    fcntl_lock(&f, FlockOperation::LockExclusive).unwrap();
    unsafe {
        child_process(&f, |fd| {
            let lock = fcntl_getlk(&fd, &Flock::from(FlockType::ReadLock)).unwrap();
            assert_eq!(lock.and_then(|l| l.pid), getppid());

            let lock = fcntl_getlk(&fd, &Flock::from(FlockType::WriteLock)).unwrap();
            assert_eq!(lock.and_then(|l| l.pid), getppid());
        })
    };
}

unsafe fn child_process<F>(file: &File, f: F)
where
    F: Fn(BorrowedFd<'static>) + Send + Sync + 'static,
{
    let fd = BorrowedFd::borrow_raw(file.as_raw_fd());
    let output = Command::new("true")
        .pre_exec(move || {
            f(fd);
            Ok(())
        })
        .output()
        .unwrap();
    if !output.status.success() {
        panic!("{}", std::str::from_utf8(&output.stderr).unwrap());
    }
}

/// `F_GETLK` reports an open file description lock with an `l_pid` of -1.
#[cfg(any(target_os = "linux", target_os = "android"))]
#[test]
fn test_fcntl_getlk_ofd_lock() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("file");
    let a = File::create(&path).unwrap();
    let b = File::open(&path).unwrap();

    let mut ofd: libc::flock = unsafe { core::mem::zeroed() };
    ofd.l_type = libc::F_WRLCK as _;
    ofd.l_whence = libc::SEEK_SET as _;
    assert_eq!(
        unsafe { libc::fcntl(a.as_raw_fd(), libc::F_OFD_SETLK, &ofd) },
        0
    );

    let lock = fcntl_getlk(&b, &Flock::from(FlockType::ReadLock))
        .unwrap()
        .unwrap();
    assert_eq!(lock.typ, FlockType::WriteLock);
    assert_eq!(lock.pid, None);
}
