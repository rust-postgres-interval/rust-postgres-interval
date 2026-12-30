use crate::interval_norm::IntervalNorm;
use std::fmt::Write as _;

impl IntervalNorm {
    fn write_sql_time(&self, output: &mut String, sign: &str) {
        write!(
            output,
            "{}{}:{:02}:{:02}",
            sign,
            super::safe_abs_u64(self.hours),
            super::safe_abs_u64(self.minutes),
            super::safe_abs_u64(self.seconds)
        )
        .expect("writing to a String cannot fail");
        super::write_fraction(output, self.microseconds);
    }

    pub fn into_sql(self) -> String {
        let has_negative = self.has_negative();
        let has_positive = self.has_positive();
        let has_year_month = self.is_year_month_present();
        let has_day_time = self.is_day_present() || self.is_time_present();
        let sql_standard_value = !(has_negative && has_positive || has_year_month && has_day_time);

        if !has_negative && !has_positive {
            return "0".to_owned();
        }

        let mut output = String::new();
        if !sql_standard_value {
            let year_sign = if self.years < 0 || self.months < 0 {
                '-'
            } else {
                '+'
            };
            let day_sign = if self.days < 0 { '-' } else { '+' };
            let time_sign = if self.hours < 0
                || self.minutes < 0
                || self.seconds < 0
                || self.microseconds < 0
            {
                "-"
            } else {
                "+"
            };

            write!(
                output,
                "{}{}-{} {}{} ",
                year_sign,
                self.years.abs(),
                self.months.abs(),
                day_sign,
                self.days.abs()
            )
            .expect("writing to a String cannot fail");
            self.write_sql_time(&mut output, time_sign);
        } else if has_year_month {
            let sign = if self.years < 0 || self.months < 0 {
                "-"
            } else {
                ""
            };
            write!(
                output,
                "{}{}-{}",
                sign,
                super::safe_abs_u32(self.years),
                super::safe_abs_u32(self.months)
            )
            .expect("writing to a String cannot fail");
        } else {
            if self.days != 0 {
                write!(output, "{} ", self.days).expect("writing to a String cannot fail");
            }
            let sign = if has_negative && self.days == 0 {
                "-"
            } else {
                ""
            };
            self.write_sql_time(&mut output, sign);
        }
        output
    }
}
