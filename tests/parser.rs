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

use std::time::Duration;
use systemd_duration::{error::Error, stdtime};

fn check(expected: Duration, inputs: &[&str]) {
    for &input in inputs {
        assert_eq!(stdtime::parse(input).unwrap(), expected, "{input:?}");
        #[cfg(feature = "with-time")]
        assert_eq!(
            systemd_duration::time::parse(input).unwrap(),
            expected,
            "{input:?}"
        );
        #[cfg(feature = "with-chrono")]
        assert_eq!(
            systemd_duration::chrono::parse(input)
                .unwrap()
                .to_std()
                .unwrap(),
            expected,
            "{input:?}"
        );
    }
}

#[test]
fn year() {
    check(
        Duration::from_secs(31_556_952),
        &[
            "1 years",
            "1 year",
            "1 yrs",
            "1 yr",
            "1 y",
            "1y",
            "52.1775w",
            "365d5h49m12s",
            "365.2425d",
        ],
    );
}

#[test]
fn month() {
    check(
        Duration::from_secs(2_629_746),
        &["1 months", "1 month", "1 mos", "1 mo", "1 M", "30d10h29m6s"],
    );
}

#[test]
fn week() {
    check(
        Duration::from_secs(604_800),
        &[
            "1 weeks", "1 week", "1 w", "7d", "168h", "10080m", "1 wk", "1 wks",
        ],
    );
}

#[test]
fn day() {
    check(
        Duration::from_secs(86_400),
        &["1 days", "1 day", "1 d", "24h", "1440m", "86400s"],
    );
}

#[test]
fn hour() {
    check(
        Duration::from_secs(3600),
        &[
            "1 hours",
            "1 hour",
            "1 hrs",
            "1 hr",
            "1 h",
            "60m",
            "3600s",
            "3600000ms",
        ],
    );
}

#[test]
fn minute() {
    check(
        Duration::from_secs(60),
        &[
            "1 minutes",
            "1 minute",
            "1 mins",
            "1 min",
            "1 m",
            "60s",
            "60000ms",
        ],
    );
}

#[test]
fn second() {
    check(
        Duration::from_secs(1),
        &[
            "1 seconds",
            "1 second",
            "1 s",
            "1 sec",
            "1 secs",
            "1000000us",
            "1000ms",
            "1000000µs",
            "1000000000ns",
        ],
    );
}

#[test]
fn millisecond() {
    check(
        Duration::from_millis(1),
        &[
            "1 milliseconds",
            "1 millisecond",
            "1 msecs",
            "1 msec",
            "1 ms",
            "1000µs",
            "1000000ns",
        ],
    );
}

#[test]
fn microsecond() {
    check(
        Duration::from_micros(1),
        &[
            "1 microseconds",
            "1 microsecond",
            "1 µsecs",
            "1 µsec",
            "1 µs",
            "1 usecs",
            "1 usec",
            "1 us",
            "1000ns",
            "1 µ",
        ],
    );
}

#[test]
fn nanosecond() {
    check(
        Duration::from_nanos(1),
        &["1 nanoseconds", "1 nanosecond", "1 ns", "1 nsec", "1 nsecs"],
    );
}

#[test]
fn decimals_and_whitespace() {
    check(Duration::from_nanos(30_001), &["30.001µs", "0.000030001s"]);
    check(
        Duration::from_millis(500),
        &[" +.5 ", "\t+.5 s\n", "0.25s 250ms"],
    );
}

#[test]
fn malformed_input() {
    for input in [
        "",
        "  ",
        "+",
        "30p",
        "1secx",
        "1s!",
        "1s garbage",
        "1h2m?",
        "1s 2",
        "1 2s",
        "1s+",
        "1.",
        "1e3s",
        "1s\0",
        "1μs",
        "9223372036854775808ns",
        "-9223372036854775809ns",
    ] {
        assert!(
            matches!(stdtime::parse(input), Err(Error::ParserError(_))),
            "{input:?}"
        );
    }
}

#[test]
fn signed_durations() {
    assert!(matches!(
        stdtime::parse("-30d"),
        Err(Error::DurationOverflow)
    ));
    #[cfg(feature = "with-time")]
    assert_eq!(
        systemd_duration::time::parse("-1s-1ns").unwrap(),
        time::Duration::nanoseconds(-1_000_000_001)
    );
    #[cfg(feature = "with-chrono")]
    assert_eq!(
        systemd_duration::chrono::parse("-1s-1ns").unwrap(),
        chrono::TimeDelta::nanoseconds(-1_000_000_001)
    );
}

#[test]
fn nanosecond_precision() {
    check(
        Duration::from_nanos(9_223_372_036_854_775_806),
        &["9223372036854775806.9ns"],
    );
    check(Duration::ZERO, &["+.5ns"]);
}

#[test]
fn conversion_overflow() {
    for input in [
        "9223372036854775808ms",
        "18446744073709551616s",
        "9223372036854775808s 9223372036854775808s",
    ] {
        assert!(matches!(
            stdtime::parse(input),
            Err(Error::DurationOverflow)
        ));
        #[cfg(feature = "with-time")]
        assert!(matches!(
            systemd_duration::time::parse(input),
            Err(Error::DurationOverflow)
        ));
        #[cfg(feature = "with-chrono")]
        assert!(matches!(
            systemd_duration::chrono::parse(input),
            Err(Error::DurationOverflow)
        ));
    }
    #[cfg(feature = "with-chrono")]
    assert_eq!(
        systemd_duration::chrono::parse("-.5s").unwrap(),
        chrono::TimeDelta::milliseconds(-500)
    );
}

#[test]
fn month_year_basis() {
    use systemd_duration::{MonthYearBasis, ParseOptions};

    check(Duration::from_secs(22_439_241), &["0.5y 2.5month 1d"]);

    let systemd = ParseOptions::new().with_month_year_basis(MonthYearBasis::Systemd);
    for (input, seconds) in [
        ("1y", 31_557_600),
        ("1month", 2_629_800),
        ("0.5y 2.5month 1d", 22_439_700),
        ("1d", 86_400),
    ] {
        let expected = Duration::from_secs(seconds);
        assert_eq!(
            stdtime::parse_with_options(input, systemd).unwrap(),
            expected
        );
        assert_eq!(
            stdtime::parse_with_options(input, ParseOptions::new()).unwrap(),
            stdtime::parse(input).unwrap()
        );
        #[cfg(feature = "with-time")]
        {
            use systemd_duration::time;
            assert_eq!(time::parse_with_options(input, systemd).unwrap(), expected);
            assert_eq!(
                time::parse_with_options(input, ParseOptions::new()).unwrap(),
                time::parse(input).unwrap()
            );
        }
        #[cfg(feature = "with-chrono")]
        {
            use systemd_duration::chrono;
            assert_eq!(
                chrono::parse_with_options(input, systemd)
                    .unwrap()
                    .to_std()
                    .unwrap(),
                expected
            );
            assert_eq!(
                chrono::parse_with_options(input, ParseOptions::new()).unwrap(),
                chrono::parse(input).unwrap()
            );
        }
    }
}

#[test]
fn bare_number_policy() {
    use systemd_duration::{BareNumber, MonthYearBasis, ParseOptions};

    let explicit = ParseOptions::new().with_bare_number(BareNumber::RequireUnit);
    assert!(matches!(
        stdtime::parse_with_options(" 30 ", explicit),
        Err(Error::ParserError(_))
    ));
    assert_eq!(
        stdtime::parse_with_options("30s", explicit).unwrap(),
        Duration::from_secs(30)
    );
    let minutes = ParseOptions::new().with_bare_number(BareNumber::Minutes);
    for (input, seconds) in [(" +.5 ", 30), ("1h30s", 3630), ("30s", 30)] {
        assert_eq!(
            stdtime::parse_with_options(input, minutes).unwrap(),
            Duration::from_secs(seconds)
        );
    }
    for input in ["1h30", "30!", "30s garbage"] {
        assert!(matches!(
            stdtime::parse_with_options(input, minutes),
            Err(Error::ParserError(_))
        ));
    }
    let months = ParseOptions::new()
        .with_bare_number(BareNumber::Months)
        .with_month_year_basis(MonthYearBasis::Systemd);
    assert_eq!(
        stdtime::parse_with_options("1", months).unwrap(),
        Duration::from_secs(2_629_800)
    );
    let nanos = ParseOptions::new().with_bare_number(BareNumber::Nanoseconds);
    assert_eq!(
        stdtime::parse_with_options("9007199254740993.5", nanos).unwrap(),
        Duration::from_nanos(9_007_199_254_740_993)
    );
}

#[test]
fn reject_negative_fragments() {
    use systemd_duration::ParseOptions;

    let options = ParseOptions::new().reject_negative();
    for input in ["-30", "1h -5min", "1s -0ns", "-.5ns"] {
        assert!(matches!(
            stdtime::parse_with_options(input, options),
            Err(Error::ParserError(_))
        ));
        #[cfg(feature = "with-time")]
        assert!(matches!(
            systemd_duration::time::parse_with_options(input, options),
            Err(Error::ParserError(_))
        ));
        #[cfg(feature = "with-chrono")]
        assert!(matches!(
            systemd_duration::chrono::parse_with_options(input, options),
            Err(Error::ParserError(_))
        ));
    }
    assert_eq!(
        stdtime::parse_with_options("1h +5min", options).unwrap(),
        Duration::from_secs(3900)
    );
}
