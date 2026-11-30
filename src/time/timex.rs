//! `Timex` and related types, for use with [`clock_adjtime`].
//!
//! The layout follows Linux's `struct __kernel_timex` in
//! `include/uapi/linux/timex.h`, which has 64-bit fields on all
//! architectures.
//!
//! [`clock_adjtime`]: crate::time::clock_adjtime

use bitflags::bitflags;

bitflags! {
    /// `ADJ_*` flags for the [`Timex::modes`] field.
    ///
    /// An empty set makes [`clock_adjtime`] read the clock's state without
    /// changing it.
    ///
    /// [`clock_adjtime`]: crate::time::clock_adjtime
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq, Hash, Debug, Default)]
    pub struct TimexModes: u32 {
        /// `ADJ_OFFSET`
        #[doc(alias = "ADJ_OFFSET")]
        const OFFSET = 0x0001;

        /// `ADJ_FREQUENCY`
        #[doc(alias = "ADJ_FREQUENCY")]
        const FREQUENCY = 0x0002;

        /// `ADJ_MAXERROR`
        #[doc(alias = "ADJ_MAXERROR")]
        const MAXERROR = 0x0004;

        /// `ADJ_ESTERROR`
        #[doc(alias = "ADJ_ESTERROR")]
        const ESTERROR = 0x0008;

        /// `ADJ_STATUS`
        #[doc(alias = "ADJ_STATUS")]
        const STATUS = 0x0010;

        /// `ADJ_TIMECONST`
        #[doc(alias = "ADJ_TIMECONST")]
        const TIMECONST = 0x0020;

        /// `ADJ_TAI`
        #[doc(alias = "ADJ_TAI")]
        const TAI = 0x0080;

        /// `ADJ_SETOFFSET`
        #[doc(alias = "ADJ_SETOFFSET")]
        const SETOFFSET = 0x0100;

        /// `ADJ_MICRO`
        #[doc(alias = "ADJ_MICRO")]
        const MICRO = 0x1000;

        /// `ADJ_NANO`
        #[doc(alias = "ADJ_NANO")]
        const NANO = 0x2000;

        /// `ADJ_TICK`
        #[doc(alias = "ADJ_TICK")]
        const TICK = 0x4000;

        /// <https://docs.rs/bitflags/*/bitflags/#externally-defined-flags>
        const _ = !0;
    }
}

bitflags! {
    /// `STA_*` flags for the [`Timex::status`] field.
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq, Hash, Debug, Default)]
    pub struct TimexStatus: i32 {
        /// `STA_PLL`
        #[doc(alias = "STA_PLL")]
        const PLL = 0x0001;

        /// `STA_PPSFREQ`
        #[doc(alias = "STA_PPSFREQ")]
        const PPSFREQ = 0x0002;

        /// `STA_PPSTIME`
        #[doc(alias = "STA_PPSTIME")]
        const PPSTIME = 0x0004;

        /// `STA_FLL`
        #[doc(alias = "STA_FLL")]
        const FLL = 0x0008;

        /// `STA_INS`
        #[doc(alias = "STA_INS")]
        const INS = 0x0010;

        /// `STA_DEL`
        #[doc(alias = "STA_DEL")]
        const DEL = 0x0020;

        /// `STA_UNSYNC`
        #[doc(alias = "STA_UNSYNC")]
        const UNSYNC = 0x0040;

        /// `STA_FREQHOLD`
        #[doc(alias = "STA_FREQHOLD")]
        const FREQHOLD = 0x0080;

        /// `STA_PPSSIGNAL`
        #[doc(alias = "STA_PPSSIGNAL")]
        const PPSSIGNAL = 0x0100;

        /// `STA_PPSJITTER`
        #[doc(alias = "STA_PPSJITTER")]
        const PPSJITTER = 0x0200;

        /// `STA_PPSWANDER`
        #[doc(alias = "STA_PPSWANDER")]
        const PPSWANDER = 0x0400;

        /// `STA_PPSERROR`
        #[doc(alias = "STA_PPSERROR")]
        const PPSERROR = 0x0800;

        /// `STA_CLOCKERR`
        #[doc(alias = "STA_CLOCKERR")]
        const CLOCKERR = 0x1000;

        /// `STA_NANO`
        #[doc(alias = "STA_NANO")]
        const NANO = 0x2000;

        /// `STA_MODE`
        #[doc(alias = "STA_MODE")]
        const MODE = 0x4000;

        /// `STA_CLK`
        #[doc(alias = "STA_CLK")]
        const CLK = 0x8000;

        /// <https://docs.rs/bitflags/*/bitflags/#externally-defined-flags>
        const _ = !0;
    }
}

/// `struct __kernel_timex_timeval`—The `time` field of [`Timex`].
///
/// `tv_usec` holds nanoseconds when [`TimexStatus::NANO`] is set.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(C)]
pub struct TimexTime {
    /// Seconds.
    pub tv_sec: i64,

    /// Microseconds, or nanoseconds when [`TimexStatus::NANO`] is set.
    pub tv_usec: i64,
}

/// `struct __kernel_timex`—A clock's kernel NTP state, for use with
/// [`clock_adjtime`].
///
/// [`clock_adjtime`]: crate::time::clock_adjtime
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(C)]
#[allow(missing_docs)]
pub struct Timex {
    /// Which fields [`clock_adjtime`] sets.
    ///
    /// [`clock_adjtime`]: crate::time::clock_adjtime
    pub modes: TimexModes,
    _pad0: i32,
    pub offset: i64,
    pub freq: i64,
    pub maxerror: i64,
    pub esterror: i64,
    pub status: TimexStatus,
    _pad1: i32,
    pub constant: i64,
    pub precision: i64,
    pub tolerance: i64,
    pub time: TimexTime,
    pub tick: i64,
    pub ppsfreq: i64,
    pub jitter: i64,
    pub shift: i32,
    _pad2: i32,
    pub stabil: i64,
    pub jitcnt: i64,
    pub calcnt: i64,
    pub errcnt: i64,
    pub stbcnt: i64,
    pub tai: i32,
    _reserved: [i32; 11],
}

/// `TIME_*`—The clock state that [`clock_adjtime`] returns.
///
/// [`clock_adjtime`]: crate::time::clock_adjtime
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct ClockState(i32);

impl ClockState {
    /// `TIME_OK`—Synchronized, with no leap second pending.
    #[doc(alias = "TIME_OK")]
    pub const OK: Self = Self(0);

    /// `TIME_INS`—A leap second will be inserted at the end of the day.
    #[doc(alias = "TIME_INS")]
    pub const INS: Self = Self(1);

    /// `TIME_DEL`—A leap second will be deleted at the end of the day.
    #[doc(alias = "TIME_DEL")]
    pub const DEL: Self = Self(2);

    /// `TIME_OOP`—A leap second is in progress.
    #[doc(alias = "TIME_OOP")]
    pub const OOP: Self = Self(3);

    /// `TIME_WAIT`—A leap second has occurred.
    #[doc(alias = "TIME_WAIT")]
    pub const WAIT: Self = Self(4);

    /// `TIME_ERROR`—The clock is not synchronized.
    #[doc(alias = "TIME_ERROR")]
    pub const ERROR: Self = Self(5);

    /// Construct a `ClockState` from a raw `TIME_*` value.
    #[inline]
    pub const fn from_raw(raw: i32) -> Self {
        Self(raw)
    }

    /// Return the raw `TIME_*` value.
    #[inline]
    pub const fn as_raw(self) -> i32 {
        self.0
    }
}

#[cfg(all(test, libc))]
mod tests {
    use super::*;

    // Test that `Timex` matches Linux's `struct __kernel_timex`, which on
    // 64-bit targets has the layout of libc's `struct timex`.
    #[cfg(target_pointer_width = "64")]
    #[test]
    fn timex_layouts() {
        use crate::backend::c;
        check_renamed_type!(Timex, timex);
        check_renamed_struct_field!(Timex, timex, modes);
        check_renamed_struct_field!(Timex, timex, offset);
        check_renamed_struct_field!(Timex, timex, freq);
        check_renamed_struct_field!(Timex, timex, maxerror);
        check_renamed_struct_field!(Timex, timex, esterror);
        check_renamed_struct_field!(Timex, timex, status);
        check_renamed_struct_field!(Timex, timex, constant);
        check_renamed_struct_field!(Timex, timex, precision);
        check_renamed_struct_field!(Timex, timex, tolerance);
        check_renamed_struct_field!(Timex, timex, time);
        check_renamed_struct_field!(Timex, timex, tick);
        check_renamed_struct_field!(Timex, timex, ppsfreq);
        check_renamed_struct_field!(Timex, timex, jitter);
        check_renamed_struct_field!(Timex, timex, shift);
        check_renamed_struct_field!(Timex, timex, stabil);
        check_renamed_struct_field!(Timex, timex, jitcnt);
        check_renamed_struct_field!(Timex, timex, calcnt);
        check_renamed_struct_field!(Timex, timex, errcnt);
        check_renamed_struct_field!(Timex, timex, stbcnt);
        check_renamed_struct_field!(Timex, timex, tai);
    }

    // Test that the flags match the libc crate's values.
    #[test]
    fn timex_flags() {
        use crate::backend::c;
        assert_eq!(TimexModes::OFFSET.bits(), c::ADJ_OFFSET as u32);
        assert_eq!(TimexModes::FREQUENCY.bits(), c::ADJ_FREQUENCY as u32);
        assert_eq!(TimexModes::MAXERROR.bits(), c::ADJ_MAXERROR as u32);
        assert_eq!(TimexModes::ESTERROR.bits(), c::ADJ_ESTERROR as u32);
        assert_eq!(TimexModes::STATUS.bits(), c::ADJ_STATUS as u32);
        assert_eq!(TimexModes::TIMECONST.bits(), c::ADJ_TIMECONST as u32);
        assert_eq!(TimexModes::TAI.bits(), c::ADJ_TAI as u32);
        assert_eq!(TimexModes::SETOFFSET.bits(), c::ADJ_SETOFFSET as u32);
        assert_eq!(TimexModes::MICRO.bits(), c::ADJ_MICRO as u32);
        assert_eq!(TimexModes::NANO.bits(), c::ADJ_NANO as u32);
        assert_eq!(TimexModes::TICK.bits(), c::ADJ_TICK as u32);
        assert_eq!(TimexStatus::PLL.bits(), c::STA_PLL);
        assert_eq!(TimexStatus::PPSFREQ.bits(), c::STA_PPSFREQ);
        assert_eq!(TimexStatus::PPSTIME.bits(), c::STA_PPSTIME);
        assert_eq!(TimexStatus::FLL.bits(), c::STA_FLL);
        assert_eq!(TimexStatus::INS.bits(), c::STA_INS);
        assert_eq!(TimexStatus::DEL.bits(), c::STA_DEL);
        assert_eq!(TimexStatus::UNSYNC.bits(), c::STA_UNSYNC);
        assert_eq!(TimexStatus::FREQHOLD.bits(), c::STA_FREQHOLD);
        assert_eq!(TimexStatus::PPSSIGNAL.bits(), c::STA_PPSSIGNAL);
        assert_eq!(TimexStatus::PPSJITTER.bits(), c::STA_PPSJITTER);
        assert_eq!(TimexStatus::PPSWANDER.bits(), c::STA_PPSWANDER);
        assert_eq!(TimexStatus::PPSERROR.bits(), c::STA_PPSERROR);
        assert_eq!(TimexStatus::CLOCKERR.bits(), c::STA_CLOCKERR);
        assert_eq!(TimexStatus::NANO.bits(), c::STA_NANO);
        assert_eq!(TimexStatus::MODE.bits(), c::STA_MODE);
        assert_eq!(TimexStatus::CLK.bits(), c::STA_CLK);
        assert_eq!(ClockState::OK.as_raw(), c::TIME_OK);
        assert_eq!(ClockState::INS.as_raw(), c::TIME_INS);
        assert_eq!(ClockState::DEL.as_raw(), c::TIME_DEL);
        assert_eq!(ClockState::OOP.as_raw(), c::TIME_OOP);
        assert_eq!(ClockState::WAIT.as_raw(), c::TIME_WAIT);
        assert_eq!(ClockState::ERROR.as_raw(), c::TIME_ERROR);
    }
}
