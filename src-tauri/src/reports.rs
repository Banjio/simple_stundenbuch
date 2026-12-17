use crate::domain::{clock, date, Error, Result};
use chrono::{Datelike, Days, NaiveDate};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum Period {
    Day,
    Week,
    Month,
    Year,
    Custom,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Selection {
    period: Period,
    anchor: String,
    end: String,
    employee_id: Option<String>,
}

fn parse(s: &str) -> Result<NaiveDate> {
    date(s)?;
    s.parse().map_err(|_| Error::Invalid)
}

impl Selection {
    fn bounds(&self) -> Result<(NaiveDate, NaiveDate)> {
        let d = parse(&self.anchor)?;
        let (a, b) = match self.period {
            Period::Day => (d, d),
            Period::Week => {
                let monday = d - Days::new(d.weekday().num_days_from_monday().into());
                (monday, monday + Days::new(6))
            }
            Period::Month => {
                let first = d.with_day(1).ok_or(Error::Invalid)?;
                let next = first + chrono::Months::new(1);
                (first, next - Days::new(1))
            }
            Period::Year => (
                d.with_ordinal(1).ok_or(Error::Invalid)?,
                NaiveDate::from_ymd_opt(d.year(), 12, 31).ok_or(Error::Invalid)?,
            ),
            Period::Custom => (d, parse(&self.end)?),
        };
        if a > b {
            return Err(Error::Invalid);
        }
        Ok((
            a,
            b.min(NaiveDate::from_ymd_opt(9999, 12, 31).ok_or(Error::Invalid)?),
        ))
    }
}
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Report {
    pub start: String,
    pub end: String,
    pub groups: Vec<Group>,
    pub total: i64,
}
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Group {
    pub id: String,
    pub name: String,
    pub archived: bool,
    pub entries: Vec<Booking>,
    pub total: i64,
}
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Booking {
    pub date: String,
    pub start: String,
    pub end: String,
    pub pause: i64,
    pub net: i64,
}

#[derive(sqlx::FromRow)]
struct Record {
    id: i64,
    name: String,
    active: bool,
    work_date: String,
    start_time: i64,
    end_time: i64,
    break_minutes: i64,
}

pub async fn read(db: &SqlitePool, filter: &Selection) -> Result<Report> {
    let (start, end) = filter.bounds()?;
    let id = filter
        .employee_id
        .as_deref()
        .map(str::parse::<i64>)
        .transpose()
        .map_err(|_| Error::Invalid)?;
    let mut report = Report {
        start: start.to_string(),
        end: end.to_string(),
        groups: vec![],
        total: 0,
    };
    let rows = sqlx::query_as::<_, Record>(
        "SELECT e.id,e.first_name || ' ' || e.last_name AS name,e.active,
 t.work_date,t.start_time,t.end_time,t.break_minutes
 FROM time_entries t JOIN employees e ON e.id=t.employee_id
 WHERE t.work_date BETWEEN ? AND ? AND (? IS NULL OR e.id=?)
 ORDER BY e.last_name,e.first_name,e.id,t.work_date",
    )
    .bind(&report.start)
    .bind(&report.end)
    .bind(id)
    .bind(id)
    .fetch_all(db)
    .await?;
    for r in rows {
        let id = r.id.to_string();
        if report.groups.last().is_none_or(|g| g.id != id) {
            report.groups.push(Group {
                id,
                name: r.name,
                archived: !r.active,
                entries: vec![],
                total: 0,
            });
        }
        let group = report.groups.last_mut().ok_or(Error::Storage)?;
        let net = r.end_time - r.start_time - r.break_minutes;
        group.entries.push(Booking {
            date: r.work_date,
            start: clock(r.start_time),
            end: clock(r.end_time),
            pause: r.break_minutes,
            net,
        });
        group.total += net;
        report.total += net;
    }
    Ok(report)
}

pub async fn verified(db: &SqlitePool, filter: &Selection, expected: Report) -> Result<Report> {
    let current = read(db, filter).await?;
    if current != expected {
        return Err(Error::Conflict);
    }
    if current.groups.is_empty() {
        return Err(Error::Invalid);
    }
    Ok(current)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn selection(period: Period, anchor: &str) -> Selection {
        Selection {
            period,
            anchor: anchor.into(),
            end: anchor.into(),
            employee_id: None,
        }
    }
    #[test]
    fn boundaries() {
        for (p, d, a, b) in [
            (Period::Day, "2024-02-29", "2024-02-29", "2024-02-29"),
            (Period::Week, "2025-01-01", "2024-12-30", "2025-01-05"),
            (Period::Week, "2025-01-05", "2024-12-30", "2025-01-05"),
            (Period::Month, "2024-02-07", "2024-02-01", "2024-02-29"),
            (Period::Month, "2025-12-31", "2025-12-01", "2025-12-31"),
            (Period::Year, "2024-03-31", "2024-01-01", "2024-12-31"),
        ] {
            assert_eq!(
                selection(p, d).bounds(),
                Ok((parse(a).unwrap(), parse(b).unwrap()))
            );
        }
        for d in ["", "2025-02-29", "2025-13-01"] {
            assert!(selection(Period::Day, d).bounds().is_err())
        }
        let mut s = selection(Period::Custom, "2025-01-01");
        s.end = "2024-12-31".into();
        assert!(s.bounds().is_err())
    }
    #[tokio::test]
    async fn history() {
        let tmp = tempfile::tempdir().unwrap();
        let db = crate::storage::open(&tmp.path().join("test.db"))
            .await
            .unwrap();
        sqlx::query("INSERT INTO employees(first_name,last_name,active) VALUES('A','Test',1),('A','Test',0)").execute(&db).await.unwrap();
        for (id, d, p) in [
            (1, "2024-12-29", 0),
            (1, "2024-12-30", 60),
            (2, "2025-01-01", 540),
            (2, "2025-01-05", 0),
            (2, "2025-01-06", 0),
        ] {
            sqlx::query("INSERT INTO time_entries(employee_id,work_date,start_time,end_time,break_minutes) VALUES(?,?,420,960,?)").bind(id).bind(d).bind(p).execute(&db).await.unwrap();
        }
        let mut s = selection(Period::Week, "2025-01-01");
        let r = read(&db, &s).await.unwrap();
        assert_eq!((r.groups.len(), r.total), (2, 1020));
        assert_eq!(r.groups[0].total, 480);
        assert!(r.groups[1].archived);
        assert_eq!(r.groups[1].entries[0].net, 0);
        s.employee_id = Some("2".into());
        assert_eq!(read(&db, &s).await.unwrap().total, 540);
        s.period = Period::Custom;
        s.end = "2025-01-05".into();
        let old = read(&db, &s).await.unwrap();
        assert_eq!(old.groups[0].entries.len(), 2);
        sqlx::query("UPDATE time_entries SET end_time=900 WHERE work_date='2025-01-05'")
            .execute(&db)
            .await
            .unwrap();
        assert_eq!(verified(&db, &s, old).await.unwrap_err(), Error::Conflict);
        s.anchor = "2025-01-02".into();
        s.end = "2025-01-04".into();
        assert!(read(&db, &s).await.unwrap().groups.is_empty());
    }
}
