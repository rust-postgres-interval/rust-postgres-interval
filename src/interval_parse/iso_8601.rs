use super::parse_error::ParseError;
use super::{
    DAYS_PER_MONTH, HOURS_PER_DAY, MICROS_PER_SECOND, MINUTES_PER_HOUR, MONTHS_PER_YEAR,
    SECONDS_PER_MIN, scale_date, scale_time,
};
use crate::{Interval, interval_norm::IntervalNorm};

enum ParserCode {
    BadFormat,
    Good,
    DelimFound,
}

impl Interval {
    pub fn from_iso(iso_str: &str) -> Result<Interval, ParseError> {
        let mut date_part = true;
        let delim = vec!['Y', 'M', 'D', 'H', 'S'];
        let mut number = String::new();
        let mut interval_norm = IntervalNorm::default();
        let has_iso_prefix = iso_str.starts_with('P');
        let mut saw_p = false;
        let mut fractional_month = false;
        if iso_str.len() < 2 {
            Err(ParseError::from_invalid_interval(
                "Invalid format length is less than 2.",
            ))
        } else {
            for (index, x) in iso_str.chars().enumerate() {
                if x == 'P' {
                    if index != 0 || saw_p {
                        return Err(ParseError::from_invalid_interval(
                            "Invalid format must contain only one P.",
                        ));
                    }
                    saw_p = true;
                    continue;
                }
                if x == 'T' && date_part {
                    if !has_iso_prefix {
                        return Err(ParseError::from_invalid_interval(
                            "Invalid format must start with P before T.",
                        ));
                    }
                    date_part = false;
                    continue;
                }
                let code = consume_number(&x, &mut number, &delim);
                match code {
                    ParserCode::BadFormat => {
                        return Err(ParseError::from_invalid_interval("Invalid format."));
                    }
                    ParserCode::Good => {
                        continue;
                    }
                    ParserCode::DelimFound => {
                        let val = parse_number(&mut number)?;
                        match x {
                            'Y' => {
                                if !date_part {
                                    return Err(ParseError::from_invalid_interval(
                                        "Cannot have Y in time part.",
                                    ));
                                }
                                let (year, month) = scale_date(val, MONTHS_PER_YEAR);
                                interval_norm.years += year;
                                interval_norm.months += month;
                            }
                            'M' => {
                                if date_part {
                                    let (month, day) = scale_date(val, DAYS_PER_MONTH);
                                    interval_norm.months += month;
                                    interval_norm.days += day;
                                    fractional_month = val.fract() != 0.0;
                                } else {
                                    let (minutes, seconds) = scale_time(val, SECONDS_PER_MIN);
                                    interval_norm.minutes += minutes;
                                    interval_norm.seconds += seconds;
                                }
                            }
                            'D' => {
                                if !date_part {
                                    return Err(ParseError::from_invalid_interval(
                                        "Cannot have D in time part.",
                                    ));
                                }
                                let (days, hours) = scale_date(val, HOURS_PER_DAY);
                                if fractional_month {
                                    interval_norm.microseconds +=
                                        (days as i64 * HOURS_PER_DAY as i64 + hours as i64)
                                            * 3_600_000_000;
                                } else {
                                    interval_norm.days += days;
                                    interval_norm.hours += hours as i64;
                                }
                            }
                            'H' => {
                                if date_part {
                                    return Err(ParseError::from_invalid_interval(
                                        "Cannot have H in date part.",
                                    ));
                                }
                                let (hours, minutes) = scale_time(val, MINUTES_PER_HOUR);
                                interval_norm.hours += hours;
                                interval_norm.minutes += minutes;
                            }
                            'S' => {
                                if date_part {
                                    return Err(ParseError::from_invalid_interval(
                                        "Cannot have S in date part.",
                                    ));
                                }
                                let (seconds, microseconds) = scale_time(val, MICROS_PER_SECOND);
                                interval_norm.seconds += seconds;
                                interval_norm.microseconds += microseconds;
                            }
                            _ => {
                                return Err(ParseError::from_invalid_interval(
                                    "Invalid format unknown delimiter.",
                                ));
                            }
                        }
                    }
                }
            }
            if !number.is_empty() {
                Err(ParseError::from_invalid_interval(
                    "Invalid format could not parse whole interval.",
                ))
            } else {
                interval_norm.try_into_interval()
            }
        }
    }
}

fn consume_number<'a>(val: &'a char, number: &'a mut String, delim: &[char]) -> ParserCode {
    let is_first_char = number.is_empty() && *val == '-';
    let is_period_char = *val == '.' && !number.contains('.');
    if val.is_ascii_digit() || is_first_char || is_period_char {
        number.push(*val);
        ParserCode::Good
    } else if delim.contains(val) {
        ParserCode::DelimFound
    } else {
        ParserCode::BadFormat
    }
}

fn parse_number(number: &mut String) -> Result<f64, ParseError> {
    let parse_num = number.parse::<f64>()?;
    if parse_num > i32::MAX as f64 {
        Err(ParseError::from_invalid_interval("Exceeded max value"))
    } else {
        *number = "".to_owned();
        Ok(parse_num)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_iso_1() {
        let interval = Interval::from_iso("P1Y").unwrap();
        let interval_exp = Interval::new(12, 0, 0);
        assert_eq!(interval, interval_exp);
    }

    #[test]
    fn test_from_8601_2() {
        let interval = Interval::from_iso("P1Y1M").unwrap();
        let interval_exp = Interval::new(13, 0, 0);
        assert_eq!(interval, interval_exp);
    }

    #[test]
    fn test_from_8601_3() {
        let interval = Interval::from_iso("P1Y1M1D").unwrap();
        let interval_exp = Interval::new(13, 1, 0);
        assert_eq!(interval, interval_exp);
    }

    #[test]
    fn test_from_8601_4() {
        let interval = Interval::from_iso("P1Y1M1DT1H").unwrap();
        let interval_exp = Interval::new(13, 1, 3600000000);
        assert_eq!(interval, interval_exp);
    }

    #[test]
    fn test_from_8601_5() {
        let interval = Interval::from_iso("P1Y1M1DT1H10M").unwrap();
        let interval_exp = Interval::new(13, 1, 4200000000);
        assert_eq!(interval, interval_exp);
    }

    #[test]
    fn test_from_8601_6() {
        let interval = Interval::from_iso("P1Y1M1DT1H10M15S").unwrap();
        let interval_exp = Interval::new(13, 1, 4215000000);
        assert_eq!(interval, interval_exp);
    }

    #[test]
    fn test_from_8601_7() {
        let interval = Interval::from_iso("PT1H").unwrap();
        let interval_exp = Interval::new(0, 0, 3600000000);
        assert_eq!(interval, interval_exp);
    }

    #[test]
    fn test_from_8601_8() {
        let interval = Interval::from_iso("PT1H10M").unwrap();
        let interval_exp = Interval::new(0, 0, 4200000000);
        assert_eq!(interval, interval_exp);
    }

    #[test]
    fn test_from_8601_9() {
        let interval = Interval::from_iso("PT1H10M15S").unwrap();
        let interval_exp = Interval::new(0, 0, 4215000000);
        assert_eq!(interval, interval_exp);
    }

    #[test]
    fn test_from_8601_10() {
        let interval = Interval::from_iso("P-1Y").unwrap();
        let interval_exp = Interval::new(-12, 0, 0);
        assert_eq!(interval, interval_exp);
    }

    #[test]
    fn test_from_8601_11() {
        let interval = Interval::from_iso("P-1Y-1M").unwrap();
        let interval_exp = Interval::new(-13, 0, 0);
        assert_eq!(interval, interval_exp);
    }

    #[test]
    fn test_from_8601_12() {
        let interval = Interval::from_iso("P-1Y-1M-1D").unwrap();
        let interval_exp = Interval::new(-13, -1, 0);
        assert_eq!(interval, interval_exp);
    }

    #[test]
    fn test_from_8601_13() {
        let interval = Interval::from_iso("P-1Y-1M-1DT-1H").unwrap();
        let interval_exp = Interval::new(-13, -1, -3600000000);
        assert_eq!(interval, interval_exp);
    }

    #[test]
    fn test_from_8601_14() {
        let interval = Interval::from_iso("P-1Y-1M-1DT-1H-10M").unwrap();
        let interval_exp = Interval::new(-13, -1, -4200000000);
        assert_eq!(interval, interval_exp);
    }

    #[test]
    fn test_from_8601_15() {
        let interval = Interval::from_iso("P-1Y-1M-1DT-1H-10M-15S").unwrap();
        let interval_exp = Interval::new(-13, -1, -4215000000);
        assert_eq!(interval, interval_exp);
    }

    #[test]
    fn test_from_8601_16() {
        let interval = Interval::from_iso("PT-1H").unwrap();
        let interval_exp = Interval::new(0, 0, -3600000000);
        assert_eq!(interval, interval_exp);
    }

    #[test]
    fn test_from_8601_17() {
        let interval = Interval::from_iso("PT-1H-10M").unwrap();
        let interval_exp = Interval::new(0, 0, -4200000000);
        assert_eq!(interval, interval_exp);
    }

    #[test]
    fn test_from_8601_18() {
        let interval = Interval::from_iso("PT-1H-10M-15S").unwrap();
        let interval_exp = Interval::new(0, 0, -4215000000);
        assert_eq!(interval, interval_exp);
    }

    #[test]
    fn test_from_8601_19() {
        let interval = Interval::from_iso("PTT");
        assert!(interval.is_err());
    }

    #[test]
    fn test_from_8601_20() {
        let interval = Interval::from_iso("PT-");
        assert!(interval.is_err());
    }

    #[test]
    fn test_from_8601_21() {
        let interval = Interval::from_iso("PT10");
        assert!(interval.is_err());
    }

    #[test]
    fn test_from_8601_22() {
        let interval = Interval::from_iso("P1.2YT0S").unwrap();
        let interval_exp = Interval::new(14, 0, 0);
        assert_eq!(interval, interval_exp);
    }

    #[test]
    fn test_from_8601_23() {
        let interval = Interval::from_iso("P1.2MT0S").unwrap();
        let interval_exp = Interval::new(1, 6, 0);
        assert_eq!(interval, interval_exp);
    }

    #[test]
    fn test_from_8601_24() {
        let interval = Interval::from_iso("PT1.2S").unwrap();
        let interval_exp = Interval::new(0, 0, 1_200_000);
        assert_eq!(interval, interval_exp);
    }

    #[test]
    fn test_from_8601_25() {
        let interval = Interval::from_iso("PT5S5S").unwrap();
        let interval_exp = Interval::new(0, 0, 10000000);
        assert_eq!(interval, interval_exp);
    }

    #[test]
    fn test_from_iso_leading_decimal_seconds() {
        assert_eq!(
            Interval::from_iso("PT.500000S").unwrap(),
            Interval::new(0, 0, 500000)
        );
        assert_eq!(
            Interval::from_iso("PT.000001S").unwrap(),
            Interval::new(0, 0, 1)
        );
    }

    #[test]
    fn test_from_iso_decimal_requires_digits() {
        assert!(Interval::from_iso("PT.S").is_err());
    }

    #[test]
    fn test_from_iso_postgres_edge_cases() {
        for (input, expected) in [
            ("PT", Interval::new(0, 0, 0)),
            ("P1YT", Interval::new(12, 0, 0)),
            ("P1D1Y", Interval::new(12, 1, 0)),
            ("P1M1Y", Interval::new(13, 0, 0)),
            ("PT1S1H", Interval::new(0, 0, 3_601_000_000)),
            ("PT5S5S", Interval::new(0, 0, 10_000_000)),
            ("P1.2Y1M", Interval::new(15, 0, 0)),
            ("P1Y1.2M1D", Interval::new(13, 6, 86_400_000_000)),
            ("PT.5S", Interval::new(0, 0, 500_000)),
        ] {
            assert_eq!(Interval::from_iso(input).unwrap(), expected, "{input}");
        }
    }

    #[test]
    fn test_from_iso_rejects_hour_without_time_marker() {
        assert!(Interval::from_iso("P1H").is_err());
    }

    #[test]
    fn test_from_iso_rejects_time_after_date_without_marker() {
        assert!(Interval::from_iso("P1D1H").is_err());
    }

    #[test]
    fn test_from_iso_rejects_date_after_time_marker() {
        assert!(Interval::from_iso("P1YT1D").is_err());
    }

    #[test]
    fn test_from_iso_rejects_year_after_time_marker() {
        assert!(Interval::from_iso("PT1Y").is_err());
    }
}
