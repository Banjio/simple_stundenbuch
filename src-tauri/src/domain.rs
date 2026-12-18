use serde::{Deserialize, Serialize};
#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum Error {
    Invalid,
    Conflict,
    Busy,
    ReadOnly,
    Storage,
}
pub type Result<T> = std::result::Result<T, Error>;
impl From<sqlx::Error> for Error {
    fn from(error: sqlx::Error) -> Self {
        // SQLite extended result codes carry the primary code in the low byte.
        let code = error
            .as_database_error()
            .and_then(|db| db.code())
            .and_then(|value| value.parse::<u32>().ok());
        match code.map(|n| n & 255) {
            Some(5 | 6) => Self::Busy,
            Some(8) => Self::ReadOnly,
            _ => Self::Storage,
        }
    }
}
pub fn normalize_address(value: Option<&str>) -> Result<Option<&str>> {
    let address = value.map(str::trim).filter(|s| !s.is_empty());
    if address.is_some_and(|s| s.chars().count() > 250 || s.chars().any(char::is_control)) {
        return Err(Error::Invalid);
    }
    Ok(address)
}
pub fn date(value: &str) -> Result<()> {
    if value.len() != 10
        || value.starts_with("0000")
        || chrono::NaiveDate::parse_from_str(value, "%Y-%m-%d")
            .map(|d| d.to_string())
            .as_deref()
            != Ok(value)
    {
        return Err(Error::Invalid);
    }
    Ok(())
}
pub fn minutes(value: &str) -> Result<i64> {
    match value.as_bytes() {
        [a @ b'0'..=b'2', b @ b'0'..=b'9', b':', c @ b'0'..=b'5', d @ b'0'..=b'9'] => {
            let h = (a - 48) * 10 + b - 48;
            if h < 24 {
                return Ok(i64::from(h) * 60 + i64::from((c - 48) * 10 + d - 48));
            }
            Err(Error::Invalid)
        }
        _ => Err(Error::Invalid),
    }
}
pub fn clock(n: i64) -> String {
    format!("{:02}:{:02}", n / 60, n % 60)
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Change {
    pub employee_id: String,
    pub start: String,
    pub end: String,
    pub break_minutes: i64,
    pub expected_revision: Option<i64>,
}
impl Change {
    pub fn interval(&self) -> Result<(i64, i64, i64)> {
        interval(&self.start, &self.end, self.break_minutes)
    }
}
pub fn interval(start: &str, end: &str, pause: i64) -> Result<(i64, i64, i64)> {
    let (a, b) = (minutes(start)?, minutes(end)?);
    if b <= a || !(0..=b - a).contains(&pause) {
        return Err(Error::Invalid);
    }
    Ok((a, b, b - a - pause))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boundaries() {
        for t in ["", "9:00", "24:00", "00:60", "12:3a", "-1:00"] {
            assert!(minutes(t).is_err())
        }
        for n in 0..1440 {
            assert_eq!(minutes(&clock(n)), Ok(n))
        }
        for d in ["2024-02-29", "2026-03-29", "2026-10-25"] {
            assert!(date(d).is_ok())
        }
        assert!(date("2025-02-29").is_err());
        let mut c = Change {
            employee_id: "1".into(),
            start: "07:00".into(),
            end: "16:00".into(),
            break_minutes: 60,
            expected_revision: None,
        };
        assert_eq!(c.interval(), Ok((420, 960, 480)));
        for p in [-1, 541, i64::MAX] {
            c.break_minutes = p;
            assert!(c.interval().is_err())
        }
        c.break_minutes = 540;
        assert_eq!(c.interval(), Ok((420, 960, 0)));
        c.break_minutes = 0;
        for end in ["07:00", "06:59"] {
            c.end = end.into();
            assert!(c.interval().is_err())
        }
    }
}
