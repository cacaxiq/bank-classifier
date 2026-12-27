use std::fmt;
use std::str::FromStr;

use thiserror::Error;
use time::Date;

/// A calendar month, written `YYYY-MM`. Months compare in time order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Month {
    year: u16,
    number: u8,
}

/// The text is not a month in the form `YYYY-MM`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("not a month in the form YYYY-MM")]
pub struct MonthUnreadable;

impl Month {
    /// The month of a date; `None` outside the years 0 to 9999, which the
    /// written form cannot hold.
    pub fn of(date: Date) -> Option<Self> {
        let year = u16::try_from(date.year())
            .ok()
            .filter(|year| *year <= 9999)?;
        Some(Month {
            year,
            number: u8::from(date.month()),
        })
    }
}

impl fmt::Display for Month {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:04}-{:02}", self.year, self.number)
    }
}

impl FromStr for Month {
    type Err = MonthUnreadable;

    fn from_str(text: &str) -> Result<Self, MonthUnreadable> {
        let (year, number) = text.split_once('-').ok_or(MonthUnreadable)?;
        let digits = |part: &str, length: usize| {
            part.len() == length && part.bytes().all(|byte| byte.is_ascii_digit())
        };
        if !digits(year, 4) || !digits(number, 2) {
            return Err(MonthUnreadable);
        }
        let number = number.parse().map_err(|_| MonthUnreadable)?;
        if !(1..=12).contains(&number) {
            return Err(MonthUnreadable);
        }
        Ok(Month {
            year: year.parse().map_err(|_| MonthUnreadable)?,
            number,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_month_is_written_and_read_the_same_way() {
        for text in ["2026-03", "2025-12", "0001-01"] {
            assert_eq!(text.parse::<Month>().unwrap().to_string(), text);
        }
    }

    #[test]
    fn what_is_not_a_month_is_refused() {
        for text in [
            "",
            "2026",
            "2026-3",
            "2026-00",
            "2026-13",
            "26-03",
            "2026-03-01",
            "2026/03",
            "+026-03",
            "2026-+3",
        ] {
            assert_eq!(text.parse::<Month>(), Err(MonthUnreadable), "{text:?}");
        }
    }

    #[test]
    fn the_month_of_a_date() {
        let date = Date::from_calendar_date(2026, time::Month::March, 31).unwrap();
        assert_eq!(Month::of(date), Some("2026-03".parse().unwrap()));
        let before = Date::from_calendar_date(-1, time::Month::March, 31).unwrap();
        assert_eq!(Month::of(before), None);
    }

    #[test]
    fn months_follow_time() {
        let month = |text: &str| text.parse::<Month>().unwrap();
        assert!(month("2025-12") < month("2026-01"));
        assert!(month("2026-02") < month("2026-10"));
    }
}
