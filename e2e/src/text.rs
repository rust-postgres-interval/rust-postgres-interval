//! The string formatters and parsers, checked against the server in both
//! directions. These need no `pg_interval` feature.

use pg::Client;
use pg_interval::{Interval, ParseError};

use crate::harness::{DbResult, Parts, Report, parts, server_format, server_parse};

const HOUR: i64 = 3_600_000_000;
/// 04:05:06.789
const TIME: i64 = 4 * HOUR + 5 * 60_000_000 + 6_789_000;

pub const SAMPLES: &[(&str, Parts)] = &[
    ("zero", (0, 0, 0)),
    ("one-month", (1, 0, 0)),
    ("full", (14, 3, TIME)),
    ("negative-full", (-14, -3, -TIME)),
    ("negative-month", (-1, 0, 0)),
    ("negative-day", (0, -1, 0)),
    ("negative-day-time", (0, -1, -HOUR)),
    ("half-second", (0, 0, 500_000)),
    ("negative-half-second", (0, 0, -500_000)),
    ("one-microsecond", (0, 0, 1)),
    ("hundred-hours", (0, 0, 100 * HOUR)),
    ("mixed-month-day", (1, -1, 0)),
    ("mixed-day-time", (0, -1, 2 * HOUR)),
    ("mixed-all", (-14, 3, -TIME)),
];

type Formatter = fn(&Interval) -> String;
type Parser = fn(&str) -> Result<Interval, ParseError>;

const STYLES: &[(&str, Formatter, Parser)] = &[
    ("postgres", Interval::to_postgres, Interval::from_postgres),
    (
        "postgres_verbose",
        Interval::to_postgres_verbose,
        Interval::from_postgres_verbose,
    ),
    ("sql_standard", Interval::to_sql, Interval::from_sql),
    ("iso_8601", Interval::to_iso_8601, Interval::from_iso),
];

/// Compares all supported text formatters and parsers with Postgres.
///
/// Each style is checked in both directions and round-tripped locally so the
/// framework can distinguish formatting, parsing, and compatibility failures.
pub fn run(client: &mut Client, report: &mut Report) -> DbResult<()> {
    for &(style, format, parse) in STYLES {
        for &(sample, value) in SAMPLES {
            let interval = Interval::new(value.0, value.1, value.2);
            let formatted = format(&interval);

            // Rust formats, Postgres parses.
            report.check(
                &format!("format/{style}/{sample}"),
                value,
                server_parse(client, style, &formatted),
            );
            let (server_text, server_varchar) = server_format(client, style, value)?;
            // Both format, and the strings must be identical.
            report.check(
                &format!("output/{style}/{sample}"),
                server_varchar,
                Ok::<_, pg::Error>(formatted.clone()),
            );
            // Postgres formats, Rust parses.
            report.check(
                &format!("parse/{style}/{sample}"),
                value,
                parse(&server_text).map(parts),
            );
            // Rust formats, Rust parses.
            report.check(
                &format!("roundtrip/{style}/{sample}"),
                value,
                parse(&formatted).map(parts),
            );
        }
    }
    client.batch_execute("RESET IntervalStyle")
}
