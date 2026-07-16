//! Time capability protocols — monotonic and wall clocks are separate.

mod clock;
mod manual;
mod protocol;

pub use clock::{MonotonicClock, MonotonicInstant, WallClock};
pub use manual::{ManualClock, VirtualClock};
pub use protocol::{MonotonicClockProtocol, WallClockProtocol};
