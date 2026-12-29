/// A confirmed `pg_interval` bug. The listed checks must keep failing: once one
/// passes, the run fails so that the entry gets removed.
pub struct KnownIssue {
    pub summary: &'static str,
    pub checks: &'static [&'static str],
}

pub const KNOWN_ISSUES: &[KnownIssue] = &[];
