use rustix::io;
use rustix::time::{clock_adjtime, clock_adjtime_query, ClockId, ClockState, Timex, TimexModes};

/// The kernel reports `MAXFREQ` (500 ppm) as `tolerance`, in ppm scaled by
/// 2^16.
const TOLERANCE: i64 = 500 << 16;

#[test]
fn test_adjtime_query() {
    let (timex, state) = clock_adjtime_query(ClockId::Realtime).unwrap();

    // The kernel fills these fields with constants, so they show that the
    // fields it wrote landed where `Timex` reads them.
    assert_eq!(timex.tolerance, TOLERANCE);
    assert_eq!(timex.precision, 1);
    assert!(timex.modes.is_empty());
    assert!(timex.time.tv_sec > 0);
    assert!((ClockState::OK.as_raw()..=ClockState::ERROR.as_raw()).contains(&state.as_raw()));
}

#[test]
fn test_adjtime_monotonic() {
    // Monotonic clocks are never adjustable.
    let mut timex = Timex::default();
    timex.modes = TimexModes::FREQUENCY;
    match clock_adjtime(ClockId::Monotonic, &mut timex) {
        Err(io::Errno::INVAL | io::Errno::OPNOTSUPP | io::Errno::PERM) => (),
        otherwise => panic!("{otherwise:?}"),
    }
}
