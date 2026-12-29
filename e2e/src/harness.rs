use std::fmt::Debug;

use pg::Client;
use pg_interval::Interval;

use crate::known_issues::KNOWN_ISSUES;

/// `(months, days, microseconds)`, the same three fields Postgres stores.
pub type Parts = (i32, i32, i64);

pub type DbResult<T> = Result<T, pg::Error>;

/// Converts the library interval into Postgres's three stored fields.
///
/// A shared conversion prevents individual suites from comparing different
/// representations of the same interval.
pub fn parts(interval: Interval) -> Parts {
    (interval.months, interval.days, interval.microseconds)
}

/// Splits the interval produced by the SQL expression `expr` into its fields.
/// This works without the `postgres` feature of `pg_interval`.
///
/// The text and arithmetic suites use it to obtain comparable values directly
/// from Postgres even when binary protocol bindings are disabled.
pub fn parts_query(expr: &str) -> String {
    format!(
        "SELECT (extract(year FROM i) * 12 + extract(month FROM i))::int4, \
                extract(day FROM i)::int4, \
                (extract(hour FROM i) * 3600000000 \
                 + extract(minute FROM i) * 60000000 \
                 + extract(microseconds FROM i))::int8 \
         FROM (SELECT {expr} AS i) AS source"
    )
}

/// SQL building an interval from the `int4`, `int4` and `int8` parameters
/// starting at `$first`.
///
/// Centralizing this expression keeps the parameter ordering identical across
/// all arithmetic and formatting checks.
pub fn make_interval(first: usize) -> String {
    format!(
        "(make_interval(months => ${first}, days => ${}) \
          + ${}::int8 * interval '1 microsecond')",
        first + 1,
        first + 2
    )
}

/// Extracts Postgres's interval fields from a query result row.
///
/// All suites use the same column ordering, so database decoding stays
/// consistent and does not have to be repeated at each call site.
pub fn row_parts(row: &pg::Row) -> Parts {
    (row.get(0), row.get(1), row.get(2))
}

/// Asks Postgres to parse `text` as an interval using the given `IntervalStyle`.
///
/// Returning fields rather than display text lets the framework test parsing
/// semantics independently from formatting differences.
pub fn server_parse(client: &mut Client, style: &str, text: &str) -> DbResult<Parts> {
    client.batch_execute(&format!("SET IntervalStyle = '{style}'"))?;
    let row = client.query_one(&parts_query("$1::text::interval"), &[&text])?;
    Ok(row_parts(&row))
}

/// Asks Postgres to print an interval using the given `IntervalStyle`, bound
/// as `text` and as `varchar`.
///
/// Comparing both casts verifies the exact textual output exposed by Postgres
/// to callers of either textual type.
pub fn server_format(client: &mut Client, style: &str, value: Parts) -> DbResult<(String, String)> {
    client.batch_execute(&format!("SET IntervalStyle = '{style}'"))?;
    let query = format!(
        "SELECT i::text, i::varchar FROM (SELECT {} AS i) AS source",
        make_interval(1)
    );
    let row = client.query_one(&query, &[&value.0, &value.1, &value.2])?;
    Ok((row.get(0), row.get(1)))
}

#[derive(Default)]
pub struct Report {
    passed: usize,
    known: usize,
    failures: Vec<String>,
}

impl Report {
    /// Records a check as passed, known, or unexpectedly failed.
    ///
    /// This keeps known compatibility gaps visible without allowing them to
    /// hide regressions or newly fixed issues in CI.
    pub fn check<T, E>(&mut self, name: &str, expected: T, actual: Result<T, E>)
    where
        T: PartialEq + Debug,
        E: Debug,
    {
        let issue = KNOWN_ISSUES
            .iter()
            .find(|issue| issue.checks.contains(&name));
        let matches = matches!(&actual, Ok(value) if *value == expected);
        match (matches, issue) {
            (true, None) => self.passed += 1,
            (false, Some(issue)) => {
                self.known += 1;
                println!(
                    "  KNOWN {name}: expected {expected:?}, got {actual:?} ({})",
                    issue.summary
                );
            }
            (true, Some(_)) => self.failures.push(format!(
                "{name}: passed but is listed as a known issue, remove it from the list"
            )),
            (false, None) => self
                .failures
                .push(format!("{name}: expected {expected:?}, got {actual:?}")),
        }
    }

    /// Prints the summary and returns `true` when nothing unexpected happened.
    ///
    /// Suites can finish collecting results before the process decides whether
    /// the complete E2E run should fail.
    pub fn finish(self) -> bool {
        for failure in &self.failures {
            println!("  FAIL {failure}");
        }
        println!(
            "  {} passed, {} known issues, {} failed",
            self.passed,
            self.known,
            self.failures.len()
        );
        self.failures.is_empty()
    }
}
