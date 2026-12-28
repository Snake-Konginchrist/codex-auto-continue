//! 允许自动恢复的时间段。

use std::fmt;
use std::str::FromStr;

use chrono::{NaiveTime, Timelike};
use serde::{Deserialize, Serialize};

use crate::error::DomainError;

/// 一天中的一段时间，以本地时间表示，例如 `22:00-08:00`。结束早于开始表示跨越午夜。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ActiveHours {
    start: NaiveTime,
    end: NaiveTime,
}

impl ActiveHours {
    /// 包含开始时刻，不包含结束时刻。
    pub fn contains(&self, time: NaiveTime) -> bool {
        if self.start < self.end {
            (self.start..self.end).contains(&time)
        } else {
            time >= self.start || time < self.end
        }
    }
}

impl FromStr for ActiveHours {
    type Err = DomainError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let invalid = || DomainError::InvalidSetting {
            field: "active_hours",
            reason: "expected two different times such as 22:00-08:00".to_owned(),
        };
        let (start, end) = text.split_once('-').ok_or_else(invalid)?;
        let parse = |part: &str| NaiveTime::parse_from_str(part.trim(), "%H:%M");
        let (Ok(start), Ok(end)) = (parse(start), parse(end)) else {
            return Err(invalid());
        };
        if start == end {
            return Err(invalid());
        }
        Ok(Self { start, end })
    }
}

impl TryFrom<String> for ActiveHours {
    type Error = DomainError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<ActiveHours> for String {
    fn from(hours: ActiveHours) -> Self {
        hours.to_string()
    }
}

impl fmt::Display for ActiveHours {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { start, end } = self;
        write!(f, "{:02}:{:02}-{:02}:{:02}", start.hour(), start.minute(), end.hour(), end.minute())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(hour: u32, minute: u32) -> NaiveTime {
        NaiveTime::from_hms_opt(hour, minute, 0).unwrap()
    }

    #[test]
    fn covers_day_and_overnight_ranges() {
        let day: ActiveHours = "09:00-18:30".parse().unwrap();
        assert!(day.contains(at(9, 0)) && day.contains(at(18, 29)));
        assert!(!day.contains(at(18, 30)) && !day.contains(at(8, 59)));

        let night: ActiveHours = "22:00-08:00".parse().unwrap();
        assert!(night.contains(at(23, 0)) && night.contains(at(0, 0)) && night.contains(at(7, 59)));
        assert!(!night.contains(at(8, 0)) && !night.contains(at(21, 59)));
    }

    #[test]
    fn rejects_unclear_ranges() {
        for text in ["", "9", "09:00", "09:00-09:00", "25:00-08:00", "a-b"] {
            assert!(text.parse::<ActiveHours>().is_err(), "{text}");
        }
        assert_eq!("9:00 - 8:05".parse::<ActiveHours>().unwrap().to_string(), "09:00-08:05");
    }
}
