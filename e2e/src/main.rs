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

/// Lists the Cargo features compiled into the E2E binary.
///
/// The shell runner uses this value to ensure each feature combination is
/// tested by the binary that was actually built.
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
///
/// Retrying here keeps database startup concerns out of each individual suite.
fn connect(url: &str) -> Result<Client, pg::Error> {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        match Client::connect(url, NoTls) {
            Err(_) if Instant::now() < deadline => sleep(Duration::from_millis(500)),
            result => return result,
        }
    }
}

/// Validates the requested feature set, connects to Postgres, and runs all
/// enabled E2E suites.
///
/// Keeping orchestration in one function gives every suite the same database
/// connection and shared failure report.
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

/// Maps the aggregate E2E result to the process exit status used by CI.
///
/// The shell wrapper can therefore treat any unexpected check or setup error
/// as a failed test run.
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
