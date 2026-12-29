//! End-to-end checks of `pg_interval` against a real Postgres server.
//!
//! Usage: `e2e [EXPECTED_FEATURES]`, with the server given by `DATABASE_URL`.

#[cfg(feature = "postgres")]
mod bindings;
mod duration;
mod harness;
mod known_issues;
mod text;

use std::error::Error;
use std::process::ExitCode;
use std::thread::sleep;
use std::time::{Duration, Instant};

use pg::{Client, NoTls};

fn compiled_features() -> String {
    let features: Vec<&str> = [
        cfg!(feature = "postgres").then_some("postgres"),
        cfg!(feature = "chrono").then_some("chrono"),
    ]
    .into_iter()
    .flatten()
    .collect();
    if features.is_empty() {
        "none".to_owned()
    } else {
        features.join(",")
    }
}

/// Waits for the server, since not every compose implementation honors
/// `depends_on` health conditions.
fn connect(url: &str) -> Result<Client, pg::Error> {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        match Client::connect(url, NoTls) {
            Err(_) if Instant::now() < deadline => sleep(Duration::from_millis(500)),
            result => return result,
        }
    }
}

fn run() -> Result<bool, Box<dyn Error>> {
    let features = compiled_features();
    if let Some(expected) = std::env::args().nth(1)
        && expected != features
    {
        return Err(format!("built with features {features}, expected {expected}").into());
    }
    println!("features: {features}");

    let url = std::env::var("DATABASE_URL").map_err(|_| "DATABASE_URL is not set")?;
    let mut client = connect(&url)?;
    let mut report = harness::Report::default();

    #[cfg(feature = "postgres")]
    bindings::run(&mut client, &mut report)?;
    duration::run(&mut client, &mut report)?;
    text::run(&mut client, &mut report)?;

    Ok(report.finish())
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("e2e could not run: {error:?}");
            ExitCode::FAILURE
        }
    }
}
