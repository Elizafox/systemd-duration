// SPDX-License-Identifier: CC0-1.0
//
// This file is part of systemd-duration.
//
// To the extent possible under law, the author(s) have dedicated all copyright
// and related and neighboring rights to this software to the public domain
// worldwide. This software is distributed without any warranty.
//
// You should have received a copy of the CC0 Public Domain Dedication along
// with this software. If not, see <https://creativecommons.org/publicdomain/zero/1.0/>.

//! systemd-duration is a library that parses [systemd-style durations].
//!
//! It can parse durations into the following formats:
//! * [`time::Duration`][::time::Duration] (with the `with-time` feature)
//! * [`chrono::TimeDelta`][::chrono::TimeDelta] (with the `with-chrono` feature)
//! * [`std::time::Duration`]
//!
//! It uses the [`nom`] library to parse durations.
//!
//! # Example
//! ```
//! let td = systemd_duration::stdtime::parse("1d3s").expect("Could not parse duration");
//! assert_eq!(td, std::time::Duration::from_secs(86_403));
//! ```
//!
//! To use systemd's fixed month and year lengths, select them per call:
//!
//! ```
//! use systemd_duration::{MonthYearBasis, ParseOptions, stdtime};
//!
//! let options = ParseOptions::new().with_month_year_basis(MonthYearBasis::Systemd);
//! let duration = stdtime::parse_with_options("1y", options)?;
//! assert_eq!(duration.as_secs(), 31_557_600);
//! # Ok::<(), systemd_duration::error::Error>(())
//! ```
//!
//! [systemd-style durations]: https://www.freedesktop.org/software/systemd/man/latest/systemd.time.html

#![warn(clippy::style)]
#![warn(clippy::nursery)]
#![warn(clippy::pedantic)]
#![warn(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used
)]

#[cfg(feature = "with-chrono")]
pub mod chrono;
pub mod duration;
pub mod error;
pub mod parser;
pub mod stdtime;
#[cfg(feature = "with-time")]
pub mod time;

pub use duration::{BareNumber, MonthYearBasis, ParseOptions};
