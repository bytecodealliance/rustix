#[test]
fn test_error() {
    assert_eq!(
        rustix::io::Errno::INVAL,
        rustix::io::Errno::from_raw_os_error(rustix::io::Errno::INVAL.raw_os_error())
    );
    #[cfg(not(windows))]
    assert_eq!(rustix::io::Errno::INVAL.raw_os_error(), libc::EINVAL);
    #[cfg(windows)]
    assert_eq!(
        rustix::io::Errno::INVAL.raw_os_error(),
        windows_sys::Win32::Networking::WinSock::WSAEINVAL
    );
}

#[test]
fn test_try_from_raw() {
    assert_eq!(rustix::io::Errno::try_from_raw_os_error(0), None);

    #[cfg(windows)]
    let einval = windows_sys::Win32::Networking::WinSock::WSAEINVAL;
    #[cfg(not(windows))]
    let einval = libc::EINVAL;
    assert_eq!(
        rustix::io::Errno::try_from_raw_os_error(einval),
        Some(rustix::io::Errno::INVAL)
    );
}
