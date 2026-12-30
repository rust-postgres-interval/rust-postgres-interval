#[path = "common/mod.rs"]
mod test_util;

use pg_interval::{Interval, ParseError};

use test_util::{HOUR, Parts, TIME, parts, server_format, server_parse, with_client};

type Formatter = fn(&Interval) -> String;
type Parser = fn(&str) -> Result<Interval, ParseError>;

fn assert_style_compatibility(
    client: &mut pg::Client,
    style: &str,
    formatter: Formatter,
    parser: Parser,
    value: Parts,
) {
    let interval = Interval::new(value.0, value.1, value.2);
    let formatted = formatter(&interval);

    // Given an interval value and a selected PostgreSQL text style
    // When Rust formats and parses the value in both directions
    // Then Rust and PostgreSQL agree on fields and text.
    assert_eq!(server_parse(client, style, &formatted).unwrap(), value);
    let (server_text, server_varchar) = server_format(client, style, value).unwrap();
    assert_eq!(formatted, server_varchar);
    assert_eq!(parser(&server_text).map(parts).unwrap(), value);
    assert_eq!(parser(&formatted).map(parts).unwrap(), value);
}

macro_rules! compatibility_test {
    ($name:ident, $value:expr) => {
        #[test]
        fn $name() {
            with_client(|client| {
                assert_style_compatibility(
                    client,
                    "postgres",
                    Interval::to_postgres,
                    Interval::from_postgres,
                    $value,
                );
                assert_style_compatibility(
                    client,
                    "postgres_verbose",
                    Interval::to_postgres_verbose,
                    Interval::from_postgres_verbose,
                    $value,
                );
                assert_style_compatibility(
                    client,
                    "sql_standard",
                    Interval::to_sql,
                    Interval::from_sql,
                    $value,
                );
                assert_style_compatibility(
                    client,
                    "iso_8601",
                    Interval::to_iso_8601,
                    Interval::from_iso,
                    $value,
                );
            });
        }
    };
}

compatibility_test!(text_zero, (0, 0, 0));
compatibility_test!(text_one_year, (12, 0, 0));
compatibility_test!(text_one_month, (1, 0, 0));
compatibility_test!(text_year_month, (13, 0, 0));
compatibility_test!(text_year_month_day, (13, 1, 0));
compatibility_test!(text_full, (14, 3, TIME));
compatibility_test!(text_negative_full, (-14, -3, -TIME));
compatibility_test!(text_negative_complex, (-13, -1, -4_215_000_000));
compatibility_test!(text_negative_month, (-1, 0, 0));
compatibility_test!(text_negative_day, (0, -1, 0));
compatibility_test!(text_negative_day_time, (0, -1, -HOUR));
compatibility_test!(text_mixed_day_time_positive, (0, -1, 2 * HOUR));
compatibility_test!(text_half_second, (0, 0, 500_000));
compatibility_test!(text_negative_half_second, (0, 0, -500_000));
compatibility_test!(text_one_microsecond, (0, 0, 1));
compatibility_test!(text_one_hour_one_minute_one_second, (0, 0, 3_661_000_000));
compatibility_test!(text_hour_minute_second, (0, 0, 4_215_000_000));
compatibility_test!(text_full_precision, (0, 0, 4_215_001_000));
compatibility_test!(text_hundred_hours, (0, 0, 100 * HOUR));
compatibility_test!(text_mixed_month_day, (1, -1, 0));
compatibility_test!(text_mixed_all, (-14, 3, -TIME));
compatibility_test!(text_verbose_complex, (14, 1, 7_384_567_000));
compatibility_test!(text_two_years, (24, 0, 0));

fn assert_postgres_input(input: &str, expected: Parts) {
    with_client(|client| {
        // Given PostgreSQL-compatible input
        // When both parsers consume it
        // Then they produce the same stored fields.
        assert_eq!(server_parse(client, "postgres", input).unwrap(), expected);
        assert_eq!(Interval::from_postgres(input).map(parts).unwrap(), expected);
    });
}

#[test]
fn postgres_input_one_year() {
    assert_postgres_input("1 year", (12, 0, 0));
}

#[test]
fn postgres_input_one_month() {
    assert_postgres_input("1 mon", (1, 0, 0));
}

#[test]
fn postgres_input_one_hour() {
    assert_postgres_input("1 hour", (0, 0, HOUR));
}

#[test]
fn postgres_input_one_hour_colon_format() {
    assert_postgres_input("1:00:00", (0, 0, HOUR));
}

#[test]
fn postgres_input_fractional_time() {
    assert_postgres_input("01:01:01.123456", (0, 0, 3_661_123_456));
}

#[test]
fn postgres_input_fractional_year() {
    assert_postgres_input("1.2 years", (14, 0, 0));
}

#[test]
fn postgres_input_fractional_month() {
    assert_postgres_input("1.2 months", (1, 6, 0));
}

#[test]
fn postgres_input_fractional_second() {
    assert_postgres_input("1.2 seconds", (0, 0, 1_200_000));
}

#[test]
fn postgres_input_all_units() {
    assert_postgres_input(
        "1 days 2 hours 3 minutes 4.567 seconds",
        (0, 1, 7_384_567_000),
    );
}

#[test]
fn postgres_input_zero_unit() {
    assert_postgres_input("0 year", (0, 0, 0));
}

#[test]
fn postgres_input_large_year() {
    assert_postgres_input("9999 years", (119_988, 0, 0));
}

#[test]
fn postgres_input_mixed_signs() {
    assert_postgres_input("-1 days +02:00:00", (0, -1, 2 * HOUR));
}

#[test]
fn iso_input_matches_postgres_validation() {
    with_client(|client| {
        assert_eq!(server_parse(client, "iso_8601", "1Y").unwrap(), (12, 0, 0));
        assert_eq!(Interval::from_iso("1Y").map(parts).unwrap(), (12, 0, 0));

        for input in ["T1H", "P1YP2M"] {
            assert!(
                server_parse(client, "iso_8601", input).is_err(),
                "PostgreSQL accepted invalid ISO-8601 input {input:?}"
            );
            assert!(
                Interval::from_iso(input).is_err(),
                "Rust accepted invalid PostgreSQL ISO-8601 input {input:?}"
            );
        }
    });
}

#[test]
fn iso_input_postgres_edge_cases() {
    with_client(|client| {
        for (input, expected) in [
            ("PT", (0, 0, 0)),
            ("P1YT", (12, 0, 0)),
            ("P1D1Y", (12, 1, 0)),
            ("P1M1Y", (13, 0, 0)),
            ("PT1S1H", (0, 0, 3_601_000_000)),
            ("PT5S5S", (0, 0, 10_000_000)),
            ("P1.2Y1M", (15, 0, 0)),
            ("P1Y1.2M1D", (13, 6, 86_400_000_000)),
            ("PT.5S", (0, 0, 500_000)),
        ] {
            assert_eq!(server_parse(client, "iso_8601", input).unwrap(), expected);
        }

        for input in ["P1YDT", "P1H", "P1D1H", "P1YT1D", "PT1Y", "P1,5Y", "-P1Y"] {
            assert!(
                server_parse(client, "iso_8601", input).is_err(),
                "PostgreSQL rejected edge-case expectation for {input:?}"
            );
        }
    });
}

fn assert_sql_input(input: &str, expected: Parts) {
    with_client(|client| {
        // Given SQL-standard interval input with explicit signs
        // When both parsers consume it
        // Then sign handling and precision agree.
        assert_eq!(
            server_parse(client, "sql_standard", input).unwrap(),
            expected
        );
        assert_eq!(Interval::from_sql(input).map(parts).unwrap(), expected);
    });
}

#[test]
fn sql_input_positive_fractional_interval() {
    assert_sql_input("+1-1 +1 +1:10:15.123456", (13, 1, 4_215_123_456));
}

#[test]
fn sql_input_negative_interval() {
    assert_sql_input("-1-1 -1 -1:10:15", (-13, -1, -4_215_000_000));
}

#[test]
fn sql_input_inherited_negative_time_sign() {
    assert_sql_input("-1 1:00:00", (0, -1, -HOUR));
}

#[test]
fn sql_input_explicit_positive_time_sign() {
    assert_sql_input("-1 +1:00:00", (0, -1, HOUR));
}
