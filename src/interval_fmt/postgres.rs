use crate::interval_norm::IntervalNorm;
use std::fmt::Write as _;

fn get_year_suffix(value: i32) -> &'static str {
    if value == 1 { "year" } else { "years" }
}

fn get_mon_suffix(value: i32) -> &'static str {
    if value == 1 { "mon" } else { "mons" }
}

fn get_day_suffix(value: i32) -> &'static str {
    if value == 1 { "day" } else { "days" }
}

fn get_hour_suffix(value: i64) -> &'static str {
    if value == 1 { "hour" } else { "hours" }
}

fn get_min_suffix(value: i64) -> &'static str {
    if value == 1 { "min" } else { "mins" }
}

fn get_sec_suffix(seconds: i64, microseconds: i64) -> &'static str {
    if seconds == 1 && microseconds == 0 {
        "sec"
    } else {
        "secs"
    }
}

fn get_postgres_sign(is_negative: bool, previous_negative: Option<bool>) -> &'static str {
    if is_negative {
        "-"
    } else if previous_negative == Some(true) {
        "+"
    } else {
        ""
    }
}

fn write_verbose_component(
    output: &mut String,
    sign: &str,
    value: impl std::fmt::Display,
    suffix: &str,
) {
    write!(output, " {sign}{value} {suffix}").expect("writing to a String cannot fail");
}

impl IntervalNorm {
    /// Produces a postgres compliant interval string.
    pub fn into_postgres(self) -> String {
        if self.is_zeroed() {
            return "00:00:00".to_owned();
        }

        let mut output = String::new();
        let mut previous_negative = None;
        if self.years != 0 {
            write!(
                output,
                "{}{} {} ",
                get_postgres_sign(self.years < 0, previous_negative),
                super::safe_abs_u32(self.years),
                get_year_suffix(self.years)
            )
            .expect("writing to a String cannot fail");
            previous_negative = Some(self.years < 0);
        }
        if self.months != 0 {
            write!(
                output,
                "{}{} {} ",
                get_postgres_sign(self.months < 0, previous_negative),
                super::safe_abs_u32(self.months),
                get_mon_suffix(self.months)
            )
            .expect("writing to a String cannot fail");
            previous_negative = Some(self.months < 0);
        }
        if self.days != 0 {
            write!(
                output,
                "{}{} {} ",
                get_postgres_sign(self.days < 0, previous_negative),
                super::safe_abs_u32(self.days),
                get_day_suffix(self.days)
            )
            .expect("writing to a String cannot fail");
            previous_negative = Some(self.days < 0);
        }
        self.write_postgres_time_interval(&mut output, previous_negative);
        output.truncate(output.trim_end().len());
        output
    }

    fn write_postgres_time_interval(&self, output: &mut String, previous_negative: Option<bool>) {
        if self.is_time_present() {
            let sign = get_postgres_sign(!self.is_time_interval_pos(), previous_negative);
            write!(
                output,
                "{}{:02}:{:02}:{:02}",
                sign,
                super::safe_abs_u64(self.hours),
                super::safe_abs_u64(self.minutes),
                super::safe_abs_u64(self.seconds)
            )
            .expect("writing to a String cannot fail");
            super::write_fraction(output, self.microseconds);
        }
    }

    /// Produces a postgres_verbose compliant interval string.
    pub fn into_postgres_verbose(self) -> String {
        if self.is_zeroed() {
            return "@ 0".to_owned();
        }
        let first_negative = if self.years != 0 {
            self.years < 0
        } else if self.months != 0 {
            self.months < 0
        } else if self.days != 0 {
            self.days < 0
        } else {
            !self.is_time_interval_pos()
        };
        let mut output = String::from("@");

        if self.years != 0 {
            let value = super::safe_abs_u32(self.years);
            let sign = if (self.years < 0) == first_negative {
                ""
            } else {
                "-"
            };
            let suffix = get_year_suffix(if sign.is_empty() && value == 1 { 1 } else { 2 });
            write_verbose_component(&mut output, sign, value, suffix);
        }
        if self.months != 0 {
            let value = super::safe_abs_u32(self.months);
            let sign = if (self.months < 0) == first_negative {
                ""
            } else {
                "-"
            };
            let suffix = get_mon_suffix(if sign.is_empty() && value == 1 { 1 } else { 2 });
            write_verbose_component(&mut output, sign, value, suffix);
        }
        if self.days != 0 {
            let value = super::safe_abs_u32(self.days);
            let sign = if (self.days < 0) == first_negative {
                ""
            } else {
                "-"
            };
            let suffix = get_day_suffix(if sign.is_empty() && value == 1 { 1 } else { 2 });
            write_verbose_component(&mut output, sign, value, suffix);
        }
        if self.hours != 0 {
            let value = super::safe_abs_u64(self.hours);
            let sign = if (self.hours < 0) == first_negative {
                ""
            } else {
                "-"
            };
            let suffix = get_hour_suffix(if sign.is_empty() && value == 1 { 1 } else { 2 });
            write_verbose_component(&mut output, sign, value, suffix);
        }
        if self.minutes != 0 {
            let value = super::safe_abs_u64(self.minutes);
            let sign = if (self.minutes < 0) == first_negative {
                ""
            } else {
                "-"
            };
            let suffix = get_min_suffix(if sign.is_empty() && value == 1 { 1 } else { 2 });
            write_verbose_component(&mut output, sign, value, suffix);
        }
        if self.seconds != 0 || self.microseconds != 0 {
            let sign = if !self.is_time_interval_pos() == first_negative {
                ""
            } else {
                "-"
            };
            let seconds = super::safe_abs_u64(self.seconds);
            let micros = super::safe_abs_u64(self.microseconds);
            let suffix = get_sec_suffix(
                if sign.is_empty() && seconds == 1 {
                    1
                } else {
                    2
                },
                0,
            );
            if micros != 0 {
                let value = seconds as f64 + micros as f64 / 1_000_000.0;
                write_verbose_component(&mut output, sign, value, suffix);
            } else {
                write_verbose_component(&mut output, sign, seconds, suffix);
            }
        }

        if first_negative {
            output.push_str(" ago");
        }
        output
    }
}
