use crate::interval_norm::IntervalNorm;
use std::fmt::Write as _;

impl IntervalNorm {
    /// Produces a iso 8601 compliant interval string.
    pub fn into_iso_8601(self) -> String {
        if self.is_zeroed() {
            return "PT0S".to_owned();
        }

        let mut output = String::from("P");
        if self.years != 0 {
            write!(output, "{}Y", self.years).expect("writing to a String cannot fail");
        }
        if self.months != 0 {
            write!(output, "{}M", self.months).expect("writing to a String cannot fail");
        }
        if self.days != 0 {
            write!(output, "{}D", self.days).expect("writing to a String cannot fail");
        }

        if self.is_time_present() {
            output.push('T');
            if self.hours != 0 {
                write!(output, "{}H", self.hours).expect("writing to a String cannot fail");
            }
            if self.minutes != 0 {
                write!(output, "{}M", self.minutes).expect("writing to a String cannot fail");
            }
            if self.seconds != 0 || self.microseconds != 0 {
                if self.seconds < 0 || self.microseconds < 0 {
                    output.push('-');
                }
                write!(output, "{}", super::safe_abs_u64(self.seconds))
                    .expect("writing to a String cannot fail");
                super::write_fraction(&mut output, self.microseconds);
                output.push('S');
            }
        }
        output
    }
}
