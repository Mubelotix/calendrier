// The `i18n!` call must come before the modules that use `t!`.
#[cfg(feature = "i18n")]
include!(concat!(env!("OUT_DIR"), "/i18n_configuration.rs"));

pub mod date;
pub mod datetime;
pub mod day;
pub mod months;
mod roman;
#[cfg(feature = "solar")]
pub mod solar;
pub mod timestamp;
pub mod years;
pub use date::*;
pub use datetime::*;
pub use day::*;
pub use months::*;
pub use timestamp::*;
pub mod day_names;
pub mod equinoxes;
pub use day_names::*;
pub use equinoxes::*;
#[cfg(feature = "i18n")]
pub mod i18n;
#[cfg(feature = "i18n")]
pub use i18n::*;
#[cfg(feature = "solar")]
pub use solar::*;
pub use years::*;
#[cfg(feature = "chrono")]
pub mod chrono_compat;

pub(crate) const SECONDS_PER_DAY: i64 = 100000;
pub(crate) const DAYS_PER_MONTH: i64 = 30;
pub(crate) const DAYS_PER_DECADE: i64 = 10;
pub(crate) const SECONDS_PER_MONTH: i64 = SECONDS_PER_DAY * DAYS_PER_MONTH;
