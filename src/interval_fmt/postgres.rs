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

impl IntervalNorm {
    /// Produces a postgres compliant interval string.
    pub fn into_postgres(self) -> String {
        if self.is_zeroed() {
            return "00:00:00".to_owned();
        }
        let mut year_interval = String::new();
        let mut previous_negative = None;
        if self.years != 0 {
            year_interval.push_str(&format!(
                "{}{} {} ",
                get_postgres_sign(self.years < 0, previous_negative),
                super::safe_abs_u32(self.years),
                get_year_suffix(self.years)
            ));
            previous_negative = Some(self.years < 0);
        }
        if self.months != 0 {
            year_interval.push_str(&format!(
                "{}{} {} ",
                get_postgres_sign(self.months < 0, previous_negative),
                super::safe_abs_u32(self.months),
                get_mon_suffix(self.months)
            ));
            previous_negative = Some(self.months < 0);
        }
        if self.days != 0 {
            year_interval.push_str(&format!(
                "{}{} {} ",
                get_postgres_sign(self.days < 0, previous_negative),
                super::safe_abs_u32(self.days),
                get_day_suffix(self.days)
            ));
            previous_negative = Some(self.days < 0);
        }
        let time_interval = self.get_postgres_time_interval(previous_negative);
        year_interval.push_str(&time_interval);
        year_interval.trim().to_owned()
    }

    fn get_postgres_time_interval(&self, previous_negative: Option<bool>) -> String {
        let mut time_interval = String::new();
        if self.is_time_present() {
            let time_negative = !self.is_time_interval_pos();
            let sign = get_postgres_sign(time_negative, previous_negative);
            write!(
                &mut time_interval,
                "{}{:02}:{:02}:{:02}",
                sign,
                super::safe_abs_u64(self.hours),
                super::safe_abs_u64(self.minutes),
                super::safe_abs_u64(self.seconds)
            )
            .expect("writing to a String cannot fail");
            if self.microseconds != 0 {
                time_interval.push('.');
                write!(
                    &mut time_interval,
                    "{:06}",
                    super::safe_abs_u64(self.microseconds)
                )
                .expect("writing to a String cannot fail");
                while time_interval.ends_with('0') {
                    time_interval.pop();
                }
            }
        }
        time_interval
    }

    /// Produces a postgres_verbose compliant interval string.
    pub fn into_postgres_verbose(self) -> String {
        let mut parts = Vec::new();
        let first_negative = if self.years != 0 {
            self.years < 0
        } else if self.months != 0 {
            self.months < 0
        } else if self.days != 0 {
            self.days < 0
        } else {
            !self.is_time_interval_pos()
        };

        if self.years != 0 {
            let abs_years = super::safe_abs_u32(self.years);
            let sign = if (self.years < 0) == first_negative {
                ""
            } else {
                "-"
            };
            parts.push(format!(
                "{}{} {}",
                sign,
                abs_years,
                get_year_suffix(if sign.is_empty() && abs_years == 1 {
                    1
                } else {
                    2
                })
            ));
        }

        if self.months != 0 {
            let abs_months = super::safe_abs_u32(self.months);
            let sign = if (self.months < 0) == first_negative {
                ""
            } else {
                "-"
            };
            parts.push(format!(
                "{}{} {}",
                sign,
                abs_months,
                get_mon_suffix(if sign.is_empty() && abs_months == 1 {
                    1
                } else {
                    2
                })
            ));
        }

        if self.days != 0 {
            let abs_days = super::safe_abs_u32(self.days);
            let sign = if (self.days < 0) == first_negative {
                ""
            } else {
                "-"
            };
            parts.push(format!(
                "{}{} {}",
                sign,
                abs_days,
                get_day_suffix(if sign.is_empty() && abs_days == 1 {
                    1
                } else {
                    2
                })
            ));
        }

        if self.hours != 0 {
            let abs_hours = super::safe_abs_u64(self.hours);
            let sign = if (self.hours < 0) == first_negative {
                ""
            } else {
                "-"
            };
            parts.push(format!(
                "{}{} {}",
                sign,
                abs_hours,
                get_hour_suffix(if sign.is_empty() && abs_hours == 1 {
                    1
                } else {
                    2
                })
            ));
        }

        if self.minutes != 0 {
            let abs_minutes = super::safe_abs_u64(self.minutes);
            let sign = if (self.minutes < 0) == first_negative {
                ""
            } else {
                "-"
            };
            parts.push(format!(
                "{}{} {}",
                sign,
                abs_minutes,
                get_min_suffix(if sign.is_empty() && abs_minutes == 1 {
                    1
                } else {
                    2
                })
            ));
        }

        if self.seconds != 0 || self.microseconds != 0 {
            let time_negative = !self.is_time_interval_pos();
            let abs_seconds = super::safe_abs_u64(self.seconds);
            let abs_micros = super::safe_abs_u64(self.microseconds);
            let sign = if time_negative == first_negative {
                ""
            } else {
                "-"
            };
            if abs_micros != 0 {
                let secs_with_micros = abs_seconds as f64 + abs_micros as f64 / 1_000_000.0;
                parts.push(format!(
                    "{}{} {}",
                    sign,
                    secs_with_micros,
                    get_sec_suffix(
                        if sign.is_empty() && abs_seconds == 1 {
                            1
                        } else {
                            2
                        },
                        0,
                    )
                ));
            } else {
                parts.push(format!(
                    "{}{} {}",
                    sign,
                    abs_seconds,
                    get_sec_suffix(
                        if sign.is_empty() && abs_seconds == 1 {
                            1
                        } else {
                            2
                        },
                        0,
                    )
                ));
            }
        }

        if parts.is_empty() {
            return "@ 0".to_owned();
        }

        let result = format!("@ {}", parts.join(" "));
        if first_negative {
            format!("{} ago", result)
        } else {
            result
        }
    }
}
