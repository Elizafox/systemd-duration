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

use nom::{
    Err, Finish, IResult, Parser,
    bytes::complete::take_while1,
    character::complete::{char, digit0, digit1, multispace0, one_of},
    combinator::{opt, recognize},
    error::{Error, ErrorKind},
};

use crate::{
    duration::{Container, Duration, ParseOptions},
    error,
};

// Counts are signed decimals without exponent notation.
fn count(input: &str) -> IResult<&str, &str> {
    recognize((opt(one_of("+-")), opt((digit0, char('.'))), digit1)).parse(input)
}

fn fragment<'a>(number: &str, unit: &str, input: &'a str) -> Result<Duration, Err<Error<&'a str>>> {
    let count: f64 = number
        .parse()
        .map_err(|_| Err::Error(Error::new(input, ErrorKind::Float)))?;
    let value = match unit {
        "years" | "year" | "yrs" | "yr" | "y" => Duration::Year(count),
        "months" | "month" | "mos" | "mo" | "M" => Duration::Month(count),
        "weeks" | "week" | "wks" | "wk" | "w" => Duration::Week(count),
        "days" | "day" | "d" => Duration::Day(count),
        "hours" | "hour" | "hrs" | "hr" | "h" => Duration::Hour(count),
        "minutes" | "minute" | "mins" | "min" | "m" => Duration::Minute(count),
        "seconds" | "second" | "secs" | "sec" | "s" => Duration::Second(count),
        "milliseconds" | "millisecond" | "msecs" | "msec" | "ms" => Duration::Millisecond(count),
        "microseconds" | "microsecond" | "µsecs" | "µsec" | "µs" | "µ" | "usecs" | "usec"
        | "us" => Duration::Microsecond(count),
        "nanoseconds" | "nanosecond" | "nsecs" | "nsec" | "ns" => {
            // Fractional nanoseconds truncate toward zero. Parse the integer
            // digits directly to preserve precision at the i64 boundaries.
            let integer = number.split('.').next().unwrap_or(number);
            let nanos = match integer {
                "" | "+" | "-" => 0,
                digits => digits
                    .parse()
                    .map_err(|_| Err::Error(Error::new(input, ErrorKind::TooLarge)))?,
            };
            Duration::Nanosecond(nanos)
        }
        _ => return Err(Err::Error(Error::new(input, ErrorKind::Tag))),
    };
    Ok(value)
}

fn duration(input: &str, options: ParseOptions) -> IResult<&str, Vec<Duration>> {
    let (mut rest, _) = multispace0(input)?;
    let mut parts = Vec::new();
    loop {
        let (after_number, number) = count(rest)?;
        if options.reject_negative && number.starts_with('-') {
            return Err(Err::Error(Error::new(rest, ErrorKind::Verify)));
        }
        let (after_space, _) = multispace0(after_number)?;
        if parts.is_empty() && after_space.is_empty() {
            let unit = options
                .bare_number
                .unit()
                .ok_or_else(|| Err::Error(Error::new(after_space, ErrorKind::Tag)))?;
            parts.push(fragment(number, unit, rest)?);
            return Ok((after_space, parts));
        }
        let (after_unit, unit) =
            take_while1(|c: char| c.is_ascii_alphabetic() || c == 'µ')(after_space)?;
        let value = fragment(number, unit, after_space)?;
        parts.push(value);
        (rest, _) = multispace0(after_unit)?;
        if rest.is_empty() {
            return Ok((rest, parts));
        }
    }
}

macro_rules! impl_parse {
    ($modname:ident, $typename:ident) => {
        impl_parse!($modname, $typename, ::$modname::$typename);
    };
    ($modname:ident, $typename:ident, $type:ty) => {
        #[doc = concat!(
            "Parsing systemd-style durations into structs used by [`",
            stringify!($typename),
            "`][",
            stringify!($type), "]"
        )]
        pub mod $modname {
            use super::*;

            #[doc = concat!(
                "Parse a duration string into a [`",
                stringify!($typename),
                "`][",
                stringify!($type),
                "].\n\n",
                "# Errors\n\n",
                "Returns [`error::Error`] if the input string is not a valid duration format\n",
                "or cannot be converted into a [`",
                stringify!($typename),
                "`][",
                stringify!($type),
                "]."
            )]
            pub fn parse(input: &str) -> Result<$type, error::Error> {
                parse_with_options(input, ParseOptions::new())
            }

            /// Parse a duration with the supplied syntax and conversion options.
            ///
            /// # Errors
            ///
            /// Returns [`error::Error`] for invalid input or conversion overflow.
            pub fn parse_with_options(input: &str, options: ParseOptions) -> Result<$type, error::Error> {
                let (_, parts) = duration(input, options).map_err(|e| e.to_owned()).finish()?;
                Container::with_options(parts, options).try_into()
            }
        }
    };
}

impl_parse!(stdtime, Duration, std::time::Duration);

#[cfg(feature = "with-chrono")]
impl_parse!(chrono, TimeDelta);

#[cfg(feature = "with-time")]
impl_parse!(time, Duration);
