#[test]
fn test_signalfd() {
    use rustix::event::{signalfd, signalfd_set_mask, KernelSigSet, Signal, SignalfdFlags};
    use rustix::io::{read, Errno};
    use std::mem::{size_of, MaybeUninit};

    // Block `SIGUSR1` in this thread, so that it stays pending until it is
    // read from the signalfd.
    let mut old = MaybeUninit::<libc::sigset_t>::uninit();
    unsafe {
        let mut block = MaybeUninit::<libc::sigset_t>::uninit();
        assert_eq!(libc::sigemptyset(block.as_mut_ptr()), 0);
        assert_eq!(libc::sigaddset(block.as_mut_ptr(), libc::SIGUSR1), 0);
        assert_eq!(
            libc::pthread_sigmask(libc::SIG_BLOCK, block.as_ptr(), old.as_mut_ptr()),
            0
        );
    }

    let mut mask = KernelSigSet::empty();
    mask.insert(Signal::USR1);
    let sfd = signalfd(&mask, SignalfdFlags::CLOEXEC | SignalfdFlags::NONBLOCK).unwrap();

    // Nothing is pending yet.
    let mut buf = [0_u8; 128];
    assert_eq!(read(&sfd, &mut buf), Err(Errno::AGAIN));

    // Send `SIGUSR1` to this thread, and read it from the signalfd.
    assert_eq!(unsafe { libc::raise(libc::SIGUSR1) }, 0);
    let n = read(&sfd, &mut buf).unwrap();
    assert_eq!(n, buf.len());
    // `ssi_signo` is the first field of `struct signalfd_siginfo`.
    let mut signo = [0_u8; size_of::<u32>()];
    signo.copy_from_slice(&buf[..size_of::<u32>()]);
    assert_eq!(u32::from_ne_bytes(signo), libc::SIGUSR1 as u32);
    assert_eq!(read(&sfd, &mut buf), Err(Errno::AGAIN));

    // Change the mask to `SIGUSR2` only; a pending `SIGUSR1` is no longer read.
    let mut mask = KernelSigSet::empty();
    mask.insert(Signal::USR2);
    signalfd_set_mask(&sfd, &mask).unwrap();
    assert_eq!(unsafe { libc::raise(libc::SIGUSR1) }, 0);
    assert_eq!(read(&sfd, &mut buf), Err(Errno::AGAIN));

    // Take the pending `SIGUSR1` back, then restore the old mask.
    let mut mask = KernelSigSet::empty();
    mask.insert(Signal::USR1);
    signalfd_set_mask(&sfd, &mask).unwrap();
    assert_eq!(read(&sfd, &mut buf).unwrap(), buf.len());
    unsafe {
        assert_eq!(
            libc::pthread_sigmask(libc::SIG_SETMASK, old.as_ptr(), core::ptr::null_mut()),
            0
        );
    }
}
