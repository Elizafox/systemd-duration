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

use std::convert::TryFrom;

use crate::error;

/// A measurement of a given span of time.
#[derive(Copy, Clone, Debug)]
pub enum Duration {
    Year(f64),
    Month(f64),
    Week(f64),
    Day(f64),
    Hour(f64),
    Minute(f64),
    Second(f64),
    Millisecond(f64),
    Microsecond(f64),
    Nanosecond(i64),
}

/// The fixed month and year lengths used when converting a duration.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum MonthYearBasis {
    /// Use a 365.2425-day year and one-twelfth of that year per month.
    #[default]
    Gregorian,
    // Use the systemd default of a Julian 365.25-day year and one-twelfth of that year per month.
    Systemd,
}

/// How to interpret a duration consisting of a single number without a unit.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum BareNumber {
    /// Require an explicit unit.
    RequireUnit,
    /// Interpret a bare number as years.
    Years,
    /// Interpret a bare number as months.
    Months,
    /// Interpret a bare number as weeks.
    Weeks,
    /// Interpret a bare number as days.
    Days,
    /// Interpret a bare number as hours.
    Hours,
    /// Interpret a bare number as minutes.
    Minutes,
    /// Interpret a bare number as seconds.
    #[default]
    Seconds,
    /// Interpret a bare number as milliseconds.
    Milliseconds,
    /// Interpret a bare number as microseconds.
    Microseconds,
    /// Interpret a bare number as nanoseconds.
    Nanoseconds,
}

impl BareNumber {
    pub(crate) const fn unit(self) -> Option<&'static str> {
        match self {
            Self::RequireUnit => None,
            Self::Years => Some("y"),
            Self::Months => Some("M"),
            Self::Weeks => Some("w"),
            Self::Days => Some("d"),
            Self::Hours => Some("h"),
            Self::Minutes => Some("m"),
            Self::Seconds => Some("s"),
            Self::Milliseconds => Some("ms"),
            Self::Microseconds => Some("us"),
            Self::Nanoseconds => Some("ns"),
        }
    }
}

/// Options for parsing and converting a duration.
#[derive(Clone, Copy, Debug, Default)]
pub struct ParseOptions {
    month_year_basis: MonthYearBasis,
    pub(crate) bare_number: BareNumber,
    pub(crate) reject_negative: bool,
}

impl ParseOptions {
    /// Use Gregorian averages, interpret bare numbers as seconds, and allow signed fragments.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            month_year_basis: MonthYearBasis::Gregorian,
            bare_number: BareNumber::Seconds,
            reject_negative: false,
        }
    }

    /// Set the conversion basis for months and years.
    ///
    /// This affects only the lengths of those units.
    #[must_use]
    pub const fn with_month_year_basis(mut self, basis: MonthYearBasis) -> Self {
        self.month_year_basis = basis;
        self
    }

    /// Set how to interpret a single number without a unit.
    ///
    /// Compound durations always require a unit on every fragment.
    #[must_use]
    pub const fn with_bare_number(mut self, policy: BareNumber) -> Self {
        self.bare_number = policy;
        self
    }

    /// Reject any fragment with a leading minus sign, including negative zero.
    #[must_use]
    pub const fn reject_negative(mut self) -> Self {
        self.reject_negative = true;
        self
    }
}

/// A container of durations, which when summed give the total duration.
#[derive(Clone, Debug)]
pub struct Container {
    parts: Vec<Duration>,
    month_year_basis: MonthYearBasis,
}

impl Container {
    /// Create a new container using the Gregorian average for months and years.
    #[must_use]
    pub const fn new(durations: Vec<Duration>) -> Self {
        Self::with_options(durations, ParseOptions::new())
    }

    pub(crate) const fn with_options(parts: Vec<Duration>, options: ParseOptions) -> Self {
        Self {
            parts,
            month_year_basis: options.month_year_basis,
        }
    }
}

// Just a place to shove conversion factors.
#[allow(clippy::module_name_repetitions)]
struct Convert;

impl Convert {
    const SECS_PER_MIN: f64 = 60.0;
    const SECS_PER_HOUR: f64 = 60.0 * Self::SECS_PER_MIN;
    const SECS_PER_DAY: f64 = 24.0 * Self::SECS_PER_HOUR;
    const SECS_PER_WEEK: f64 = 7.0 * Self::SECS_PER_DAY;
    const SECS_PER_YEAR_GREGORIAN: f64 = 365.2425 * Self::SECS_PER_DAY;
    const SECS_PER_MONTH_GREGORIAN: f64 = Self::SECS_PER_YEAR_GREGORIAN / 12.0;
    const SECS_PER_YEAR_JULIAN: f64 = 365.25 * Self::SECS_PER_DAY;
    const SECS_PER_MONTH_JULIAN: f64 = Self::SECS_PER_YEAR_JULIAN / 12.0;
    const NANOS_PER_SEC: f64 = 1_000_000_000.0;
    const NANOS_PER_MILLI: f64 = Self::NANOS_PER_SEC / 1000.0;
    const NANOS_PER_MICRO: f64 = Self::NANOS_PER_MILLI / 1000.0;

    const fn month_year_seconds(basis: MonthYearBasis) -> (f64, f64) {
        match basis {
            MonthYearBasis::Gregorian => (
                Self::SECS_PER_MONTH_GREGORIAN,
                Self::SECS_PER_YEAR_GREGORIAN,
            ),
            MonthYearBasis::Systemd => (Self::SECS_PER_MONTH_JULIAN, Self::SECS_PER_YEAR_JULIAN),
        }
    }

    fn rounded_nanos(nanos: f64) -> Result<i64, error::Error> {
        // The positive bound is exclusive: 2^63 is exactly representable as f64.
        const LIMIT: f64 = 9_223_372_036_854_775_808.0;
        let rounded = nanos.round();
        if !(-LIMIT..LIMIT).contains(&rounded) {
            return Err(error::Error::DurationOverflow);
        }
        #[allow(clippy::cast_possible_truncation)]
        Ok(rounded as i64)
    }
}

/// Conversions from [`Duration`] to [`std::time::Duration`]
pub mod stdtime {
    use super::{Container, Convert, Duration, TryFrom, error};

    macro_rules! duration_ge_second {
        ($secs_per_interval:expr, $count:expr) => {{
            ::std::time::Duration::try_from_secs_f64(($secs_per_interval) * ($count))
                .map_err(|_| error::Error::DurationOverflow)?
        }};
    }

    macro_rules! duration_lt_second {
        ($nanos_per_interval:expr, $count:expr) => {{
            let nanos = Convert::rounded_nanos(($nanos_per_interval) * ($count))?;
            Self::from_nanos(u64::try_from(nanos).map_err(|_| error::Error::DurationOverflow)?)
        }};
    }

    impl TryFrom<Container> for std::time::Duration {
        type Error = error::Error;

        /// Convert a [`Duration`] into an [`std::time::Duration`]
        fn try_from(durations: Container) -> Result<Self, Self::Error> {
            let mut duration_sum = Self::new(0, 0);

            let (month_seconds, year_seconds) =
                Convert::month_year_seconds(durations.month_year_basis);
            for duration in &durations.parts {
                let part = match duration {
                    Duration::Year(count) => {
                        duration_ge_second!(year_seconds, count)
                    }
                    Duration::Month(count) => {
                        duration_ge_second!(month_seconds, count)
                    }
                    Duration::Week(count) => {
                        duration_ge_second!(Convert::SECS_PER_WEEK, count)
                    }
                    Duration::Day(count) => {
                        duration_ge_second!(Convert::SECS_PER_DAY, count)
                    }
                    Duration::Hour(count) => {
                        duration_ge_second!(Convert::SECS_PER_HOUR, count)
                    }
                    Duration::Minute(count) => {
                        duration_ge_second!(Convert::SECS_PER_MIN, count)
                    }
                    Duration::Second(count) => duration_ge_second!(1.0, count),
                    Duration::Millisecond(count) => {
                        duration_lt_second!(Convert::NANOS_PER_MILLI, count)
                    }
                    Duration::Microsecond(count) => {
                        duration_lt_second!(Convert::NANOS_PER_MICRO, count)
                    }
                    Duration::Nanosecond(count) => {
                        if *count < 0 {
                            return Err(error::Error::DurationOverflow);
                        }

                        // Checked above
                        #[allow(clippy::cast_sign_loss)]
                        Self::from_nanos(*count as u64)
                    }
                };
                duration_sum = duration_sum
                    .checked_add(part)
                    .ok_or(error::Error::DurationOverflow)?;
            }

            Ok(duration_sum)
        }
    }
}

/// Conversions from [`Duration`] into [`chrono::TimeDelta`][::chrono::TimeDelta]
#[cfg(feature = "with-chrono")]
pub mod chrono {
    use super::{Container, Convert, Duration, TryFrom, error};

    macro_rules! duration_ge_second {
        ($secs_per_interval:expr, $count:expr) => {{
            let seconds = ($secs_per_interval) * ($count);
            let magnitude = std::time::Duration::try_from_secs_f64(seconds.abs())
                .map_err(|_| error::Error::DurationOverflow)?;
            let delta = ::chrono::TimeDelta::from_std(magnitude)
                .map_err(|_| error::Error::DurationOverflow)?;
            if seconds.is_sign_negative() {
                -delta
            } else {
                delta
            }
        }};
    }

    macro_rules! duration_lt_second {
        ($nanos_per_interval:expr, $count:expr) => {{ Self::nanoseconds(Convert::rounded_nanos(($nanos_per_interval) * ($count))?) }};
    }

    impl TryFrom<Container> for ::chrono::TimeDelta {
        type Error = error::Error;

        /// Convert a [`Duration`] into a [`::chrono::TimeDelta`]
        fn try_from(durations: Container) -> Result<Self, Self::Error> {
            let mut duration_sum = Self::zero();
            let (month_seconds, year_seconds) =
                Convert::month_year_seconds(durations.month_year_basis);
            for duration in &durations.parts {
                let part = match duration {
                    Duration::Year(count) => {
                        duration_ge_second!(year_seconds, count)
                    }
                    Duration::Month(count) => {
                        duration_ge_second!(month_seconds, count)
                    }
                    Duration::Week(count) => {
                        duration_ge_second!(Convert::SECS_PER_WEEK, count)
                    }
                    Duration::Day(count) => {
                        duration_ge_second!(Convert::SECS_PER_DAY, count)
                    }
                    Duration::Hour(count) => {
                        duration_ge_second!(Convert::SECS_PER_HOUR, count)
                    }
                    Duration::Minute(count) => {
                        duration_ge_second!(Convert::SECS_PER_MIN, count)
                    }
                    Duration::Second(count) => duration_ge_second!(1.0f64, count),
                    Duration::Millisecond(count) => {
                        duration_lt_second!(Convert::NANOS_PER_MILLI, count)
                    }
                    Duration::Microsecond(count) => {
                        duration_lt_second!(Convert::NANOS_PER_MICRO, count)
                    }
                    Duration::Nanosecond(count) => Self::nanoseconds(*count),
                };
                duration_sum = duration_sum
                    .checked_add(&part)
                    .ok_or(error::Error::DurationOverflow)?;
            }

            Ok(duration_sum)
        }
    }
}

/// Conversions from [`Duration`] into [`::time::Duration`]
#[cfg(feature = "with-time")]
pub mod time {
    use super::{Container, Convert, Duration, TryFrom, error};

    macro_rules! duration_ge_second {
        ($secs_per_interval:expr, $count:expr) => {{
            ::time::Duration::checked_seconds_f64(($secs_per_interval) * ($count))
                .ok_or(error::Error::DurationOverflow)?
        }};
    }

    macro_rules! duration_lt_second {
        ($nanos_per_interval:expr, $count:expr) => {{ Self::nanoseconds(Convert::rounded_nanos(($nanos_per_interval) * ($count))?) }};
    }

    /// Convert a [`Duration`] into a [`::time::Duration`]
    impl TryFrom<Container> for ::time::Duration {
        type Error = error::Error;

        fn try_from(durations: Container) -> Result<Self, Self::Error> {
            let mut duration_sum = Self::new(0, 0);

            let (month_seconds, year_seconds) =
                Convert::month_year_seconds(durations.month_year_basis);
            for duration in &durations.parts {
                let part = match duration {
                    Duration::Year(count) => {
                        duration_ge_second!(year_seconds, count)
                    }
                    Duration::Month(count) => {
                        duration_ge_second!(month_seconds, count)
                    }
                    Duration::Week(count) => {
                        duration_ge_second!(Convert::SECS_PER_WEEK, count)
                    }
                    Duration::Day(count) => {
                        duration_ge_second!(Convert::SECS_PER_DAY, count)
                    }
                    Duration::Hour(count) => {
                        duration_ge_second!(Convert::SECS_PER_HOUR, count)
                    }
                    Duration::Minute(count) => {
                        duration_ge_second!(Convert::SECS_PER_MIN, count)
                    }
                    Duration::Second(count) => duration_ge_second!(1.0, count),
                    Duration::Millisecond(count) => {
                        duration_lt_second!(Convert::NANOS_PER_MILLI, count)
                    }
                    Duration::Microsecond(count) => {
                        duration_lt_second!(Convert::NANOS_PER_MICRO, count)
                    }
                    Duration::Nanosecond(count) => Self::nanoseconds(*count),
                };
                duration_sum = duration_sum
                    .checked_add(part)
                    .ok_or(error::Error::DurationOverflow)?;
            }

            Ok(duration_sum)
        }
    }
}
