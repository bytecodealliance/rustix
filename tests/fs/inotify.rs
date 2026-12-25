use rustix::fs::inotify::{self, CreateFlags, WatchFlags};
use rustix::io::Errno;
use std::fmt::Write as _;
use std::fs::{create_dir_all, remove_file, rename, File};
use std::mem::MaybeUninit;

#[test]
fn test_inotify_iter() {
    let inotify = inotify::init(CreateFlags::NONBLOCK).unwrap();
    create_dir_all("/tmp/.rustix-inotify-test").unwrap();
    inotify::add_watch(
        &inotify,
        "/tmp/.rustix-inotify-test",
        WatchFlags::ALL_EVENTS,
    )
    .unwrap();

    File::create("/tmp/.rustix-inotify-test/foo").unwrap();
    rename(
        "/tmp/.rustix-inotify-test/foo",
        "/tmp/.rustix-inotify-test/bar",
    )
    .unwrap();
    remove_file("/tmp/.rustix-inotify-test/bar").unwrap();

    let mut output = String::new();
    let mut cookie = 0;

    let mut buf = [MaybeUninit::uninit(); 512];
    let mut iter = inotify::Reader::new(inotify, &mut buf);
    loop {
        let e = match iter.next() {
            Err(Errno::WOULDBLOCK) => break,
            r => r.unwrap(),
        };

        writeln!(output, "{e:#?}").unwrap();
        if e.cookie() != 0 {
            cookie = e.cookie();
        }
    }

    let expected = format!(
        r#"Event {{
    wd: 1,
    events: ReadFlags(
        CREATE,
    ),
    cookie: 0,
    file_name: Some(
        "foo",
    ),
}}
Event {{
    wd: 1,
    events: ReadFlags(
        OPEN,
    ),
    cookie: 0,
    file_name: Some(
        "foo",
    ),
}}
Event {{
    wd: 1,
    events: ReadFlags(
        CLOSE_WRITE,
    ),
    cookie: 0,
    file_name: Some(
        "foo",
    ),
}}
Event {{
    wd: 1,
    events: ReadFlags(
        MOVED_FROM,
    ),
    cookie: {cookie},
    file_name: Some(
        "foo",
    ),
}}
Event {{
    wd: 1,
    events: ReadFlags(
        MOVED_TO,
    ),
    cookie: {cookie},
    file_name: Some(
        "bar",
    ),
}}
Event {{
    wd: 1,
    events: ReadFlags(
        DELETE,
    ),
    cookie: 0,
    file_name: Some(
        "bar",
    ),
}}
"#
    );
    assert_eq!(expected, output);
}

/// `Reader` accepts any fd, so it mustn't trust the data to be inotify events.
#[cfg(feature = "pipe")]
#[test]
fn test_inotify_reader_invalid_data() {
    fn event(len: u32, name: &[u8]) -> Vec<u8> {
        let mut event = vec![0; 12];
        event.extend_from_slice(&len.to_ne_bytes());
        event.extend_from_slice(name);
        event
    }

    for data in [
        // A name without a NUL terminator.
        event(4, b"AAAA"),
        // A name which is longer than the data.
        event(64, b"A\0"),
        event(u32::MAX, b""),
        // A partial header.
        vec![0; 8],
    ] {
        let (read_end, write_end) = rustix::pipe::pipe().unwrap();
        rustix::io::write(&write_end, &data).unwrap();

        let mut buf = [MaybeUninit::uninit(); 64];
        let mut reader = inotify::Reader::new(&read_end, &mut buf);
        assert_eq!(reader.next().unwrap_err(), Errno::INVAL);
        assert!(reader.is_buffer_empty());
    }

    // A name length which leaves the next event misaligned.
    let mut data = event(2, b"a\0");
    data.extend(event(0, b""));

    let (read_end, write_end) = rustix::pipe::pipe().unwrap();
    rustix::io::write(&write_end, &data).unwrap();

    let mut buf = [MaybeUninit::uninit(); 64];
    let mut reader = inotify::Reader::new(&read_end, &mut buf);
    assert_eq!(reader.next().unwrap().file_name().unwrap().to_bytes(), b"a");
    assert!(reader.next().unwrap().file_name().is_none());
    assert!(reader.is_buffer_empty());
}
