//! Interval arithmetic and `Duration` conversions, compared with the result
//! Postgres computes for the same operation.

use std::time::Duration as StdDuration;

use pg::Client;
use pg_interval::Interval;

use crate::harness::{DbResult, Report, make_interval, parts, parts_query, row_parts};

/// Compares interval arithmetic and duration conversions with Postgres.
///
/// Keeping these checks in one suite verifies both core arithmetic and the
/// optional `chrono` conversion behavior under the same server semantics.
pub fn run(client: &mut Client, report: &mut Report) -> DbResult<()> {
    arithmetic(client, report)?;
    std_duration(client, report)?;
    #[cfg(feature = "chrono")]
    chrono_duration(client, report)?;
    Ok(())
}

/// Compares checked and operator-based interval arithmetic with Postgres.
///
/// The E2E comparison catches normalization and overflow differences that
/// unit tests cannot detect without reproducing Postgres's interval rules.
fn arithmetic(client: &mut Client, report: &mut Report) -> DbResult<()> {
    let a = Interval::new(14, 3, 14_706_789_000);
    let b = Interval::new(-2, 10, -3_600_000_001);

    for (name, operator, result) in [
        ("add", "+", a.checked_add(b)),
        ("add-operator", "+", Some(a + b)),
        ("sub", "-", a.checked_sub(b)),
        ("sub-operator", "-", Some(a - b)),
    ] {
        let query = parts_query(&format!(
            "{} {operator} {}",
            make_interval(1),
            make_interval(4)
        ));
        let row = client.query_one(
            &query,
            &[
                &a.months,
                &a.days,
                &a.microseconds,
                &b.months,
                &b.days,
                &b.microseconds,
            ],
        )?;
        report.check(
            &format!("arithmetic/{name}"),
            Some(row_parts(&row)),
            Ok::<_, pg::Error>(result.map(parts)),
        );
    }

    for (name, delta, result) in [
        (
            "add-day-time",
            "+ interval '2 days 3 hours 4 minutes 5.5 seconds'",
            a.add_day_time(2, 3, 4, 5.5),
        ),
        (
            "sub-day-time",
            "- interval '2 days 3 hours 4 minutes 5.5 seconds'",
            a.sub_day_time(2, 3, 4, 5.5),
        ),
        (
            "add-year-month",
            "+ interval '1 year 2 months'",
            a.add_year_month(1, 2),
        ),
        (
            "sub-year-month",
            "- interval '1 year 2 months'",
            a.sub_year_month(1, 2),
        ),
    ] {
        let query = parts_query(&format!("{} {delta}", make_interval(1)));
        let row = client.query_one(&query, &[&a.months, &a.days, &a.microseconds])?;
        report.check(
            &format!("arithmetic/{name}"),
            row_parts(&row),
            Ok::<_, pg::Error>(parts(result)),
        );
    }

    let max = Interval::new(i32::MAX, i32::MAX, i64::MAX);
    report.check(
        "arithmetic/add-overflow",
        None,
        Ok::<_, pg::Error>(max.checked_add(Interval::new(1, 0, 0))),
    );
    Ok(())
}

/// Postgres keeps seconds as they are, `justify_hours` moves whole days out of
/// them the way the `Duration` conversions do.
///
/// The shared query gives both duration implementations the same server-side
/// normalization when producing expected values.
fn expected_duration_query() -> String {
    parts_query("justify_hours($1::int8 * interval '1 microsecond')")
}

/// Tests conversion from `std::time::Duration`, including precision loss and
/// overflow.
///
/// These cases ensure the public conversion follows the same microsecond
/// representation that Postgres uses.
fn std_duration(client: &mut Client, report: &mut Report) -> DbResult<()> {
    for (name, duration) in [
        ("zero", StdDuration::ZERO),
        ("sub-second", StdDuration::from_micros(1_500)),
        ("over-a-day", StdDuration::new(90_061, 500_000_000)),
        ("many-days", StdDuration::from_secs(400 * 86_400 + 1)),
        ("drops-nanos", StdDuration::new(1, 999)),
    ] {
        let micros = duration.as_micros() as i64;
        let row = client.query_one(&expected_duration_query(), &[&micros])?;
        report.check(
            &format!("std-duration/{name}"),
            Some(row_parts(&row)),
            Ok::<_, pg::Error>(Interval::from_std_duration(duration).map(parts)),
        );
    }
    report.check(
        "std-duration/overflow",
        None,
        Ok::<_, pg::Error>(Interval::from_std_duration(StdDuration::MAX)),
    );
    Ok(())
}

#[cfg(feature = "chrono")]
/// Tests conversion from `chrono::Duration`, including negative values and
/// overflow.
///
/// This is conditional because the conversion is only compiled when the
/// `chrono` feature is enabled.
fn chrono_duration(client: &mut Client, report: &mut Report) -> DbResult<()> {
    use chrono::Duration;

    for (name, duration) in [
        ("zero", Duration::zero()),
        ("over-a-day", Duration::microseconds(90_061_500_000)),
        ("negative", Duration::microseconds(-90_061_500_000)),
        ("negative-sub-second", Duration::microseconds(-500_000)),
        ("many-days", Duration::days(400) + Duration::seconds(1)),
    ] {
        let micros = duration.num_microseconds().expect("sample fits in i64");
        let row = client.query_one(&expected_duration_query(), &[&micros])?;
        report.check(
            &format!("chrono-duration/{name}"),
            Some(row_parts(&row)),
            Ok::<_, pg::Error>(Interval::from_duration(duration).map(parts)),
        );
    }
    report.check(
        "chrono-duration/overflow",
        None,
        Ok::<_, pg::Error>(Interval::from_duration(Duration::days(100_000_000_000))),
    );
    Ok(())
}
