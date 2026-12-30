#![cfg(feature = "postgres")]

#[path = "common/mod.rs"]
mod test_util;

use pg_interval::Interval;

use test_util::{parts, parts_query, row_parts, with_client};

macro_rules! sample_binding_test {
    ($name:ident, $value:expr) => {
        #[test]
        fn $name() {
            with_client(|client| {
                let interval = Interval::new($value.0, $value.1, $value.2);
                let row = client
                    .query_one(&parts_query("$1::interval"), &[&interval])
                    .unwrap();
                assert_eq!(row_parts(&row), $value);
            });
        }
    };
}

sample_binding_test!(binding_zero, (0, 0, 0));
sample_binding_test!(binding_one_year, (12, 0, 0));
sample_binding_test!(binding_one_month, (1, 0, 0));
sample_binding_test!(binding_year_month, (13, 0, 0));
sample_binding_test!(binding_year_month_day, (13, 1, 0));
sample_binding_test!(binding_full, (14, 3, test_util::TIME));
sample_binding_test!(binding_negative_full, (-14, -3, -test_util::TIME));
sample_binding_test!(binding_negative_complex, (-13, -1, -4_215_000_000_i64));
sample_binding_test!(binding_negative_month, (-1, 0, 0));
sample_binding_test!(binding_negative_day, (0, -1, 0));
sample_binding_test!(binding_negative_day_time, (0, -1, -test_util::HOUR));
sample_binding_test!(binding_half_second, (0, 0, 500_000));
sample_binding_test!(binding_negative_half_second, (0, 0, -500_000));
sample_binding_test!(binding_one_microsecond, (0, 0, 1));
sample_binding_test!(binding_hundred_hours, (0, 0, 100 * test_util::HOUR));
sample_binding_test!(binding_mixed_month_day, (1, -1, 0));
sample_binding_test!(binding_mixed_all, (-14, 3, -test_util::TIME));

#[test]
fn binding_maximum_roundtrip() {
    // Given the largest representable interval fields
    // When the value is sent through PostgreSQL's binary protocol
    // Then the value round-trips unchanged.
    with_client(|client| {
        let value = Interval::new(i32::MAX, i32::MAX, i64::MAX - 1);
        let insert = client
            .prepare("SELECT $1::interval")
            .expect("prepare interval roundtrip");
        let row = client.query_one(&insert, &[&value]).unwrap();
        assert_eq!(parts(row.get(0)), (i32::MAX, i32::MAX, i64::MAX - 1));
    });
}

#[test]
fn binding_minimum_roundtrip() {
    // Given the smallest representable interval fields
    // When the value is sent through PostgreSQL's binary protocol
    // Then the value round-trips unchanged.
    with_client(|client| {
        let value = Interval::new(i32::MIN, i32::MIN, i64::MIN + 1);
        let row = client.query_one("SELECT $1::interval", &[&value]).unwrap();
        assert_eq!(parts(row.get(0)), (i32::MIN, i32::MIN, i64::MIN + 1));
    });
}

#[test]
fn binding_server_literal_decodes() {
    // Given an interval created by PostgreSQL
    // When it is decoded through FromSql
    // Then Rust receives the same fields.
    with_client(|client| {
        let row = client
            .query_one("SELECT interval '1 year 2 months 3 days 04:05:06.789'", &[])
            .unwrap();
        assert_eq!(
            row.try_get::<_, Interval>(0).unwrap(),
            Interval::new(14, 3, 14_706_789_000)
        );
    });
}

#[test]
fn binding_null_roundtrip() {
    // Given null interval values
    // When they cross the binary protocol
    // Then both directions preserve null.
    with_client(|client| {
        let row = client
            .query_one("SELECT NULL::interval, $1::interval", &[&None::<Interval>])
            .unwrap();
        assert_eq!(row.try_get::<_, Option<Interval>>(0).unwrap(), None);
        assert_eq!(row.try_get::<_, Option<Interval>>(1).unwrap(), None);
    });
}

#[test]
fn binding_array_roundtrip() {
    // Given an array of intervals
    // When it crosses the binary protocol
    // Then every element round-trips unchanged.
    with_client(|client| {
        let values = vec![Interval::new(1, 2, 3), Interval::new(-1, -2, -3)];
        let row = client
            .query_one("SELECT $1::interval[]", &[&values])
            .unwrap();
        assert_eq!(row.try_get::<_, Vec<Interval>>(0).unwrap(), values);
    });
}

#[test]
fn binding_rejects_other_postgres_type_from_sql() {
    // Given a non-interval PostgreSQL value
    // When it is decoded as Interval
    // Then FromSql rejects the type.
    with_client(|client| {
        let row = client.query_one("SELECT 1::int4", &[]).unwrap();
        assert!(row.try_get::<_, Interval>(0).is_err());
    });
}

#[test]
fn binding_rejects_other_postgres_type_to_sql() {
    // Given an Interval parameter
    // When PostgreSQL expects int4
    // Then ToSql rejects the type mismatch.
    with_client(|client| {
        let value = Interval::new(1, 0, 0);
        assert!(client.query_one("SELECT $1::int4", &[&value]).is_err());
    });
}
