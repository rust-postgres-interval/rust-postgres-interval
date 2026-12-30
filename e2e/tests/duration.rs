#[path = "common/mod.rs"]
mod test_util;

use std::time::Duration as StdDuration;

use pg_interval::Interval;

use test_util::{make_interval, parts, parts_query, row_parts, with_client};

#[test]
fn arithmetic_checked_add_matches_postgres() {
    // Given two intervals
    // When checked addition is compared with PostgreSQL
    // Then both produce the same stored fields.
    with_client(|client| {
        let a = Interval::new(14, 3, 14_706_789_000);
        let b = Interval::new(-2, 10, -3_600_000_001);
        let query = parts_query(&format!("{} + {}", make_interval(1), make_interval(4)));
        let row = client
            .query_one(
                &query,
                &[
                    &a.months,
                    &a.days,
                    &a.microseconds,
                    &b.months,
                    &b.days,
                    &b.microseconds,
                ],
            )
            .unwrap();
        assert_eq!(a.checked_add(b).map(parts), Some(row_parts(&row)));
    });
}

#[test]
fn arithmetic_add_operator_matches_postgres() {
    // Given two intervals
    // When operator addition is compared with PostgreSQL
    // Then both produce the same stored fields.
    with_client(|client| {
        let a = Interval::new(14, 3, 14_706_789_000);
        let b = Interval::new(-2, 10, -3_600_000_001);
        let query = parts_query(&format!("{} + {}", make_interval(1), make_interval(4)));
        let row = client
            .query_one(
                &query,
                &[
                    &a.months,
                    &a.days,
                    &a.microseconds,
                    &b.months,
                    &b.days,
                    &b.microseconds,
                ],
            )
            .unwrap();
        assert_eq!(parts(a + b), row_parts(&row));
    });
}

#[test]
fn arithmetic_checked_sub_matches_postgres() {
    // Given two intervals
    // When checked subtraction is compared with PostgreSQL
    // Then both produce the same stored fields.
    with_client(|client| {
        let a = Interval::new(14, 3, 14_706_789_000);
        let b = Interval::new(-2, 10, -3_600_000_001);
        let query = parts_query(&format!("{} - {}", make_interval(1), make_interval(4)));
        let row = client
            .query_one(
                &query,
                &[
                    &a.months,
                    &a.days,
                    &a.microseconds,
                    &b.months,
                    &b.days,
                    &b.microseconds,
                ],
            )
            .unwrap();
        assert_eq!(a.checked_sub(b).map(parts), Some(row_parts(&row)));
    });
}

#[test]
fn arithmetic_sub_operator_matches_postgres() {
    // Given two intervals
    // When operator subtraction is compared with PostgreSQL
    // Then both produce the same stored fields.
    with_client(|client| {
        let a = Interval::new(14, 3, 14_706_789_000);
        let b = Interval::new(-2, 10, -3_600_000_001);
        let query = parts_query(&format!("{} - {}", make_interval(1), make_interval(4)));
        let row = client
            .query_one(
                &query,
                &[
                    &a.months,
                    &a.days,
                    &a.microseconds,
                    &b.months,
                    &b.days,
                    &b.microseconds,
                ],
            )
            .unwrap();
        assert_eq!(parts(a - b), row_parts(&row));
    });
}

#[test]
fn arithmetic_add_day_time_matches_postgres() {
    // Given an interval and a day-time delta
    // When the delta is added
    // Then Rust and PostgreSQL agree.
    with_client(|client| {
        let value = Interval::new(14, 3, 14_706_789_000);
        let query = parts_query(&format!(
            "{} + interval '2 days 3 hours 4 minutes 5.5 seconds'",
            make_interval(1)
        ));
        let row = client
            .query_one(&query, &[&value.months, &value.days, &value.microseconds])
            .unwrap();
        assert_eq!(parts(value.add_day_time(2, 3, 4, 5.5)), row_parts(&row));
    });
}

#[test]
fn arithmetic_sub_day_time_matches_postgres() {
    // Given an interval and a day-time delta
    // When the delta is subtracted
    // Then Rust and PostgreSQL agree.
    with_client(|client| {
        let value = Interval::new(14, 3, 14_706_789_000);
        let query = parts_query(&format!(
            "{} - interval '2 days 3 hours 4 minutes 5.5 seconds'",
            make_interval(1)
        ));
        let row = client
            .query_one(&query, &[&value.months, &value.days, &value.microseconds])
            .unwrap();
        assert_eq!(parts(value.sub_day_time(2, 3, 4, 5.5)), row_parts(&row));
    });
}

#[test]
fn arithmetic_add_year_month_matches_postgres() {
    // Given an interval and a year-month delta
    // When the delta is added
    // Then Rust and PostgreSQL agree.
    with_client(|client| {
        let value = Interval::new(14, 3, 14_706_789_000);
        let query = parts_query(&format!(
            "{} + interval '1 year 2 months'",
            make_interval(1)
        ));
        let row = client
            .query_one(&query, &[&value.months, &value.days, &value.microseconds])
            .unwrap();
        assert_eq!(parts(value.add_year_month(1, 2)), row_parts(&row));
    });
}

#[test]
fn arithmetic_sub_year_month_matches_postgres() {
    // Given an interval and a year-month delta
    // When the delta is subtracted
    // Then Rust and PostgreSQL agree.
    with_client(|client| {
        let value = Interval::new(14, 3, 14_706_789_000);
        let query = parts_query(&format!(
            "{} - interval '1 year 2 months'",
            make_interval(1)
        ));
        let row = client
            .query_one(&query, &[&value.months, &value.days, &value.microseconds])
            .unwrap();
        assert_eq!(parts(value.sub_year_month(1, 2)), row_parts(&row));
    });
}

#[test]
fn arithmetic_checked_add_overflow_is_rejected() {
    // Given the maximum representable month value
    // When one more month is added
    // Then checked addition rejects the overflow.
    assert_eq!(
        Interval::new(i32::MAX, i32::MAX, i64::MAX).checked_add(Interval::new(1, 0, 0)),
        None
    );
}

#[test]
fn arithmetic_add_day_time_precision_documents_postgres_rounding() {
    // Given a fractional day-time delta
    // When Rust and PostgreSQL apply it
    // Then Rust truncates while PostgreSQL rounds to the nearest microsecond.
    with_client(|client| {
        let value = Interval::new(13, 0, 0);
        let query = parts_query(&format!(
            "{} + interval '2 days 2.123456789 seconds'",
            make_interval(1)
        ));
        let row = client
            .query_one(&query, &[&value.months, &value.days, &value.microseconds])
            .unwrap();
        assert_eq!(
            parts(value.add_day_time(2, 0, 0, 2.123456789)),
            (13, 2, 2_123_456)
        );
        assert_eq!(row_parts(&row), (13, 2, 2_123_457));
    });
}

#[test]
fn arithmetic_sub_day_time_precision_matches_postgres() {
    // Given a fractional day-time delta
    // When Rust and PostgreSQL subtract it
    // Then their microsecond precision behavior is equivalent.
    with_client(|client| {
        let value = Interval::new(13, 0, 0);
        let query = parts_query(&format!(
            "{} - interval '2 days 2.12 seconds'",
            make_interval(1)
        ));
        let row = client
            .query_one(&query, &[&value.months, &value.days, &value.microseconds])
            .unwrap();
        assert_eq!(parts(value.sub_day_time(2, 0, 0, 2.12)), row_parts(&row));
    });
}

#[test]
fn arithmetic_add_day_overflow_is_rejected_by_both() {
    // Given the maximum representable day value
    // When one more day is added
    // Then PostgreSQL and checked Rust arithmetic reject the overflow.
    with_client(|client| {
        let value = Interval::new(0, i32::MAX, 0);
        let query = parts_query(&format!("{} + interval '1 day'", make_interval(1)));
        let result = client.query_one(&query, &[&value.months, &value.days, &value.microseconds]);
        assert!(result.is_err());
        assert!(value.checked_add_day_time(1, 0, 0, 0.0).is_none());
    });
}

#[test]
fn arithmetic_sub_day_overflow_is_rejected_by_both() {
    // Given the minimum representable day value
    // When one more day is subtracted
    // Then PostgreSQL and checked Rust arithmetic reject the overflow.
    with_client(|client| {
        let value = Interval::new(0, i32::MIN, 0);
        let query = parts_query(&format!("{} - interval '1 day'", make_interval(1)));
        let result = client.query_one(&query, &[&value.months, &value.days, &value.microseconds]);
        assert!(result.is_err());
        assert!(value.checked_sub_day_time(1, 0, 0, 0.0).is_none());
    });
}

#[test]
fn arithmetic_add_month_overflow_is_rejected_by_both() {
    // Given the maximum representable month value
    // When one more month is added
    // Then PostgreSQL and checked Rust arithmetic reject the overflow.
    with_client(|client| {
        let value = Interval::new(i32::MAX, 0, 0);
        let query = parts_query(&format!("{} + interval '1 month'", make_interval(1)));
        let result = client.query_one(&query, &[&value.months, &value.days, &value.microseconds]);
        assert!(result.is_err());
        assert!(value.checked_add_year_month(0, 1).is_none());
    });
}

fn expected_duration_query() -> String {
    parts_query("justify_hours($1::int8 * interval '1 microsecond')")
}

#[test]
fn std_duration_zero_matches_postgres() {
    // Given a zero standard duration
    // When it is converted to an interval
    // Then Rust and PostgreSQL agree.
    with_client(|client| {
        let duration = StdDuration::ZERO;
        let micros = duration.as_micros() as i64;
        let row = client
            .query_one(&expected_duration_query(), &[&micros])
            .unwrap();
        assert_eq!(
            Interval::from_std_duration(duration).map(parts),
            Some(row_parts(&row))
        );
    });
}

#[test]
fn std_duration_subsecond_matches_postgres() {
    // Given a sub-second standard duration
    // When it is converted to an interval
    // Then Rust and PostgreSQL agree.
    with_client(|client| {
        let duration = StdDuration::from_micros(1_500);
        let micros = duration.as_micros() as i64;
        let row = client
            .query_one(&expected_duration_query(), &[&micros])
            .unwrap();
        assert_eq!(
            Interval::from_std_duration(duration).map(parts),
            Some(row_parts(&row))
        );
    });
}

#[test]
fn std_duration_over_a_day_matches_postgres() {
    // Given a standard duration longer than one day
    // When it is converted to an interval
    // Then Rust and PostgreSQL agree.
    with_client(|client| {
        let duration = StdDuration::new(90_061, 500_000_000);
        let micros = duration.as_micros() as i64;
        let row = client
            .query_one(&expected_duration_query(), &[&micros])
            .unwrap();
        assert_eq!(
            Interval::from_std_duration(duration).map(parts),
            Some(row_parts(&row))
        );
    });
}

#[test]
fn std_duration_many_days_matches_postgres() {
    // Given a standard duration spanning many days
    // When it is converted to an interval
    // Then Rust and PostgreSQL agree.
    with_client(|client| {
        let duration = StdDuration::from_secs(400 * 86_400 + 1);
        let micros = duration.as_micros() as i64;
        let row = client
            .query_one(&expected_duration_query(), &[&micros])
            .unwrap();
        assert_eq!(
            Interval::from_std_duration(duration).map(parts),
            Some(row_parts(&row))
        );
    });
}

#[test]
fn std_duration_submicrosecond_precision_matches_postgres() {
    // Given a standard duration smaller than one microsecond
    // When it is converted to an interval
    // Then both discard the sub-microsecond remainder.
    with_client(|client| {
        let duration = StdDuration::new(1, 999);
        let micros = duration.as_micros() as i64;
        let row = client
            .query_one(&expected_duration_query(), &[&micros])
            .unwrap();
        assert_eq!(
            Interval::from_std_duration(duration).map(parts),
            Some(row_parts(&row))
        );
    });
}

#[test]
fn std_duration_overflow_is_rejected() {
    // Given a standard duration too large for Interval
    // When it is converted
    // Then the conversion returns None.
    assert_eq!(Interval::from_std_duration(StdDuration::MAX), None);
}

#[cfg(feature = "chrono")]
#[test]
fn chrono_duration_zero_matches_postgres() {
    // Given a zero chrono duration
    // When it is converted to an interval
    // Then Rust and PostgreSQL agree.
    with_client(|client| {
        let duration = chrono::Duration::zero();
        let micros = duration.num_microseconds().unwrap();
        let row = client
            .query_one(&expected_duration_query(), &[&micros])
            .unwrap();
        assert_eq!(
            Interval::from_duration(duration).map(parts),
            Some(row_parts(&row))
        );
    });
}

#[cfg(feature = "chrono")]
#[test]
fn chrono_duration_over_a_day_matches_postgres() {
    // Given a positive chrono duration longer than one day
    // When it is converted to an interval
    // Then Rust and PostgreSQL agree.
    with_client(|client| {
        let duration = chrono::Duration::microseconds(90_061_500_000);
        let micros = duration.num_microseconds().unwrap();
        let row = client
            .query_one(&expected_duration_query(), &[&micros])
            .unwrap();
        assert_eq!(
            Interval::from_duration(duration).map(parts),
            Some(row_parts(&row))
        );
    });
}

#[cfg(feature = "chrono")]
#[test]
fn chrono_duration_negative_matches_postgres() {
    // Given a negative chrono duration
    // When it is converted to an interval
    // Then Rust and PostgreSQL agree.
    with_client(|client| {
        let duration = chrono::Duration::microseconds(-90_061_500_000);
        let micros = duration.num_microseconds().unwrap();
        let row = client
            .query_one(&expected_duration_query(), &[&micros])
            .unwrap();
        assert_eq!(
            Interval::from_duration(duration).map(parts),
            Some(row_parts(&row))
        );
    });
}

#[cfg(feature = "chrono")]
#[test]
fn chrono_duration_negative_subsecond_matches_postgres() {
    // Given a negative sub-second chrono duration
    // When it is converted to an interval
    // Then Rust and PostgreSQL agree.
    with_client(|client| {
        let duration = chrono::Duration::microseconds(-500_000);
        let micros = duration.num_microseconds().unwrap();
        let row = client
            .query_one(&expected_duration_query(), &[&micros])
            .unwrap();
        assert_eq!(
            Interval::from_duration(duration).map(parts),
            Some(row_parts(&row))
        );
    });
}

#[cfg(feature = "chrono")]
#[test]
fn chrono_duration_many_days_matches_postgres() {
    // Given a chrono duration spanning many days
    // When it is converted to an interval
    // Then Rust and PostgreSQL agree.
    with_client(|client| {
        let duration = chrono::Duration::days(400) + chrono::Duration::seconds(1);
        let micros = duration.num_microseconds().unwrap();
        let row = client
            .query_one(&expected_duration_query(), &[&micros])
            .unwrap();
        assert_eq!(
            Interval::from_duration(duration).map(parts),
            Some(row_parts(&row))
        );
    });
}

#[cfg(feature = "chrono")]
#[test]
fn chrono_duration_overflow_is_rejected() {
    // Given a chrono duration too large for Interval
    // When it is converted
    // Then the conversion returns None.
    assert_eq!(
        Interval::from_duration(chrono::Duration::days(100_000_000_000)),
        None
    );
}
