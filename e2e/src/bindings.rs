//! `ToSql` and `FromSql` over the binary protocol.

use pg::Client;
use pg_interval::Interval;

use crate::harness::{DbResult, Parts, Report, parts, parts_query, row_parts};
use crate::text::SAMPLES;

/// Values too large to build through SQL arithmetic.
const EXTREMES: &[(&str, Parts)] = &[
    ("max", (i32::MAX, i32::MAX, i64::MAX - 1)),
    ("min", (i32::MIN, i32::MIN, i64::MIN + 1)),
];

/// Tests the `ToSql` and `FromSql` implementations against a real server.
///
/// This suite is needed because binary protocol behavior, null handling,
/// arrays, and unsupported types cannot be verified by text formatting tests.
pub fn run(client: &mut Client, report: &mut Report) -> DbResult<()> {
    client
        .batch_execute("CREATE TEMPORARY TABLE intervals (id int4 PRIMARY KEY, value interval)")?;
    let insert = client.prepare("INSERT INTO intervals VALUES ($1, $2)")?;
    let select = client.prepare("SELECT value FROM intervals WHERE id = $1")?;

    for (id, &(sample, value)) in (0i32..).zip(SAMPLES.iter().chain(EXTREMES)) {
        let interval = Interval::new(value.0, value.1, value.2);

        // ToSql: the server must see the same three fields.
        let row = client.query_one(&parts_query("$1::interval"), &[&interval]);
        // `extract` cannot represent the extremes, so only the round trip covers them.
        if !EXTREMES.iter().any(|&(name, _)| name == sample) {
            report.check(
                &format!("to-sql/{sample}"),
                value,
                row.map(|row| row_parts(&row)),
            );
        }

        client.execute(&insert, &[&id, &interval])?;
        let stored: Interval = client.query_one(&select, &[&id])?.get(0);
        report.check(
            &format!("table-roundtrip/{sample}"),
            value,
            Ok::<_, pg::Error>(parts(stored)),
        );
    }

    // FromSql on a value the server created by itself.
    let row = client.query_one("SELECT interval '1 year 2 months 3 days 04:05:06.789'", &[])?;
    report.check(
        "from-sql/literal",
        Interval::new(14, 3, 14_706_789_000),
        row.try_get::<_, Interval>(0),
    );

    let row = client.query_one("SELECT NULL::interval, $1::interval", &[&None::<Interval>])?;
    report.check("from-sql/null", None, row.try_get::<_, Option<Interval>>(0));
    report.check("to-sql/null", None, row.try_get::<_, Option<Interval>>(1));

    let array = vec![Interval::new(1, 2, 3), Interval::new(-1, -2, -3)];
    let row = client.query_one("SELECT $1::interval[]", &[&array])?;
    report.check("array-roundtrip", array, row.try_get::<_, Vec<Interval>>(0));

    let row = client.query_one("SELECT 1::int4", &[])?;
    report.check(
        "from-sql/rejects-other-types",
        true,
        Ok::<_, pg::Error>(row.try_get::<_, Interval>(0).is_err()),
    );
    let wrong_type = client.query_one("SELECT $1::int4", &[&Interval::new(1, 0, 0)]);
    report.check(
        "to-sql/rejects-other-types",
        true,
        Ok::<_, pg::Error>(wrong_type.is_err()),
    );
    Ok(())
}
