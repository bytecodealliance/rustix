use crate::fd::{AsFd, OwnedFd};
use crate::{backend, io};

pub use crate::kernel_sigset::KernelSigSet;
pub use crate::signal::Signal;
pub use backend::event::types::SignalfdFlags;

/// `signalfd4(-1, mask, sizeof(mask), flags)`—Creates a file descriptor for
/// accepting signals.
///
/// The signals in `mask` should be blocked, so that they are delivered to the
/// file descriptor rather than by their default disposition.
///
/// # References
///  - [Linux]
///
/// [Linux]: https://man7.org/linux/man-pages/man2/signalfd.2.html
#[inline]
pub fn signalfd(mask: &KernelSigSet, flags: SignalfdFlags) -> io::Result<OwnedFd> {
    backend::event::syscalls::signalfd(mask, flags)
}

/// `signalfd4(fd, mask, sizeof(mask), 0)`—Replaces the set of signals that a
/// signalfd file descriptor accepts.
///
/// # References
///  - [Linux]
///
/// [Linux]: https://man7.org/linux/man-pages/man2/signalfd.2.html
#[inline]
pub fn signalfd_set_mask<Fd: AsFd>(fd: Fd, mask: &KernelSigSet) -> io::Result<()> {
    backend::event::syscalls::signalfd_set_mask(fd.as_fd(), mask)
}
