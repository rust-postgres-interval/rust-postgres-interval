#![allow(dead_code)]

use pg::{Client, Row};
use pg_interval::Interval;
use testcontainers::{Container, runners::SyncRunner};
use testcontainers_modules::postgres::Postgres;

pub type Parts = (i32, i32, i64);

pub struct Database {
    _container: Container<Postgres>,
    client: Client,
}

impl Database {
    pub fn start() -> Self {
        let container = Postgres::default()
            .start()
            .expect("PostgreSQL container should start");
        let host = container
            .get_host()
            .expect("container host should be available");
        let port = container
            .get_host_port_ipv4(5432)
            .expect("PostgreSQL port should be mapped");
        let url = format!("postgres://postgres:postgres@{host}:{port}/postgres");
        let client =
            Client::connect(&url, pg::NoTls).expect("PostgreSQL should accept connections");

        Self {
            _container: container,
            client,
        }
    }

    pub fn client(&mut self) -> &mut Client {
        &mut self.client
    }
}

pub fn with_client(test: impl FnOnce(&mut Client)) {
    let mut database = Database::start();
    test(database.client());
}

pub fn parts(interval: Interval) -> Parts {
    (interval.months, interval.days, interval.microseconds)
}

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

pub fn make_interval(first: usize) -> String {
    format!(
        "(make_interval(months => ${first}, days => ${}) \
          + ${}::int8 * interval '1 microsecond')",
        first + 1,
        first + 2
    )
}

pub fn row_parts(row: &Row) -> Parts {
    (row.get(0), row.get(1), row.get(2))
}

pub fn server_parse(client: &mut Client, style: &str, text: &str) -> Result<Parts, pg::Error> {
    client.batch_execute(&format!("SET IntervalStyle = '{style}'"))?;
    let row = client.query_one(&parts_query("$1::text::interval"), &[&text])?;
    Ok(row_parts(&row))
}

pub fn server_format(
    client: &mut Client,
    style: &str,
    value: Parts,
) -> Result<(String, String), pg::Error> {
    client.batch_execute(&format!("SET IntervalStyle = '{style}'"))?;
    let query = format!(
        "SELECT i::text, i::varchar FROM (SELECT {} AS i) AS source",
        make_interval(1)
    );
    let row = client.query_one(&query, &[&value.0, &value.1, &value.2])?;
    Ok((row.get(0), row.get(1)))
}

pub const HOUR: i64 = 3_600_000_000;
pub const TIME: i64 = 4 * HOUR + 5 * 60_000_000 + 6_789_000;
