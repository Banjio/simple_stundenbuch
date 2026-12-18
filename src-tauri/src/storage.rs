use crate::domain::*;
use serde::{Deserialize, Serialize};
use sqlx::{sqlite::SqliteConnectOptions, Row, SqliteConnection, SqlitePool};
use std::path::Path;
pub async fn open(path: &Path) -> Result<SqlitePool> {
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(2)
        .connect_with(
            SqliteConnectOptions::new()
                .filename(path)
                .create_if_missing(true)
                .foreign_keys(true)
                .busy_timeout(std::time::Duration::from_secs(3)),
        )
        .await?;
    sqlx::migrate!()
        .run(&pool)
        .await
        .map_err(|_| Error::Storage)?;
    Ok(pool)
}
#[derive(Serialize, sqlx::FromRow, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Employee {
    id: String,
    first_name: String,
    last_name: String,
    address: Option<String>,
    active: bool,
    revision: i64,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Input {
    id: Option<String>,
    first_name: String,
    last_name: String,
    address: Option<String>,
    active: bool,
    revision: Option<i64>,
}
pub async fn list(db: &SqlitePool) -> Result<Vec<Employee>> {
    Ok(sqlx::query_as("SELECT CAST(id AS TEXT) id, first_name,last_name,address,active,revision FROM employees ORDER BY last_name,first_name,employees.id").fetch_all(db).await?)
}
pub async fn put(db: &SqlitePool, input: Input) -> Result<Employee> {
    let (a, b) = (input.first_name.trim(), input.last_name.trim());
    if [a, b]
        .iter()
        .any(|s| s.is_empty() || s.chars().count() > 100 || s.chars().any(char::is_control))
    {
        return Err(Error::Invalid);
    }
    let address = normalize_address(input.address.as_deref())?;
    let row = match (input.id, input.revision) {
        (None, None) if input.active => {
            sqlx::query_as(
                "INSERT INTO employees(first_name,last_name,address) VALUES(?,?,?)
             RETURNING CAST(id AS TEXT) id,first_name,last_name,address,active,revision",
            )
            .bind(a)
            .bind(b)
            .bind(address)
            .fetch_optional(db)
            .await?
        }
        (Some(id), Some(rev)) => sqlx::query_as(
            "UPDATE employees SET first_name=?,last_name=?,address=?,active=?,revision=revision+1,
             updated_at=CURRENT_TIMESTAMP WHERE id=? AND revision=? AND active=1
             RETURNING CAST(id AS TEXT) id,first_name,last_name,address,active,revision",
        )
        .bind(a)
        .bind(b)
        .bind(address)
        .bind(input.active)
        .bind(id)
        .bind(rev)
        .fetch_optional(db)
        .await?,
        _ => return Err(Error::Invalid),
    };
    row.ok_or(Error::Conflict)
}
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
struct Entry {
    start: String,
    end: String,
    break_minutes: i64,
    revision: i64,
    net: i64,
}
#[derive(Serialize, Debug)]
struct Line {
    employee: Employee,
    entry: Option<Entry>,
}
#[derive(Serialize, Debug)]
pub struct Day {
    date: String,
    rows: Vec<Line>,
    pub(crate) total: i64,
}
pub async fn read(conn: &mut SqliteConnection, day: &str) -> Result<Day> {
    date(day)?;
    let records=sqlx::query("SELECT CAST(e.id AS TEXT) id,e.first_name,e.last_name,e.address,e.active,e.revision,t.start_time,t.end_time,t.break_minutes,t.revision ver FROM employees e LEFT JOIN time_entries t ON t.employee_id=e.id AND t.work_date=? WHERE e.active OR t.id IS NOT NULL ORDER BY e.last_name,e.first_name,e.id").bind(day).fetch_all(conn).await?;
    let mut total = 0;
    let mut rows = Vec::new();
    for r in records {
        let employee = sqlx::FromRow::from_row(&r)?;
        let entry = if let Some(revision) = r.try_get("ver")? {
            let a = r.try_get("start_time")?;
            let b = r.try_get("end_time")?;
            let break_minutes: i64 = r.try_get("break_minutes")?;
            let net = b - a - break_minutes;
            total += net;
            Some(Entry {
                start: clock(a),
                end: clock(b),
                break_minutes,
                revision,
                net,
            })
        } else {
            None
        };
        rows.push(Line { employee, entry });
    }
    Ok(Day {
        date: day.into(),
        rows,
        total,
    })
}
pub async fn save(db: &SqlitePool, day: &str, changes: Vec<Change>) -> Result<Day> {
    date(day)?;
    let mut seen = std::collections::HashSet::new();
    let mut tx = db.begin().await?;
    for c in changes {
        let id = c.employee_id.parse::<i64>().map_err(|_| Error::Invalid)?;
        if !seen.insert(id) {
            return Err(Error::Invalid);
        }
        write_entry(&mut tx, day, id, &c).await?;
    }
    let result = read(&mut tx, day).await?;
    tx.commit().await?;
    Ok(result)
}
#[cfg(test)]
mod tests;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Hours {
    pub(crate) start: String,
    pub(crate) end: String,
    pub(crate) break_minutes: i64,
}
impl Hours {
    pub(crate) fn new((a, b, p): (i64, i64, i64)) -> Self {
        Self {
            start: clock(a),
            end: clock(b),
            break_minutes: p,
        }
    }
}
pub async fn standard(db: &SqlitePool) -> Result<Option<Hours>> {
    Ok(
        sqlx::query_as("SELECT start_time,end_time,pause FROM standard_hours")
            .fetch_optional(db)
            .await?
            .map(Hours::new),
    )
}
pub async fn set_standard(db: &SqlitePool, h: Hours) -> Result<Hours> {
    let (a, b, _) = interval(&h.start, &h.end, h.break_minutes)?;
    Ok(Hours::new(sqlx::query_as("INSERT INTO standard_hours VALUES(1,?,?,?) ON CONFLICT(id) DO UPDATE SET start_time=excluded.start_time,end_time=excluded.end_time,pause=excluded.pause RETURNING start_time,end_time,pause").bind(a).bind(b).bind(h.break_minutes).fetch_one(db).await?))
}
#[derive(Serialize, Debug)]
pub struct Correction {
    pub person: String,
    at: String,
    before: Hours,
    after: Hours,
}
pub async fn history(db: &SqlitePool, day: &str) -> Result<Vec<Correction>> {
    date(day)?;
    let rows=sqlx::query("SELECT e.first_name || ' ' || e.last_name || ' · ' || e.id, c.changed_at, old_start,old_end,old_pause,new_start,new_end,new_pause FROM corrections c JOIN time_entries t ON c.entry_id=t.id JOIN employees e ON e.id=t.employee_id WHERE t.work_date=? ORDER BY c.id DESC").bind(day).fetch_all(db).await?;
    rows.into_iter()
        .map(|r| {
            Ok(Correction {
                person: r.try_get(0)?,
                at: format!("{}Z", r.try_get::<String, _>(1)?.replace(' ', "T")),
                before: Hours::new((r.try_get(2)?, r.try_get(3)?, r.try_get(4)?)),
                after: Hours::new((r.try_get(5)?, r.try_get(6)?, r.try_get(7)?)),
            })
        })
        .collect()
}

pub(crate) async fn write_entry(
    conn: &mut SqliteConnection,
    day: &str,
    id: i64,
    c: &Change,
) -> Result<()> {
    let (a, b, _) = c.interval()?;
    let query=match c.expected_revision{
 None=>sqlx::query("INSERT INTO time_entries(start_time,end_time,break_minutes,work_date,employee_id) SELECT ?,?,?,?,id FROM employees WHERE id=? AND active ON CONFLICT(employee_id,work_date) DO NOTHING").bind(a).bind(b).bind(c.break_minutes).bind(day).bind(id),
 Some(rev)=>sqlx::query("UPDATE time_entries SET start_time=?,end_time=?,break_minutes=?,revision=revision+1,updated_at=CURRENT_TIMESTAMP WHERE work_date=? AND employee_id=? AND revision=?").bind(a).bind(b).bind(c.break_minutes).bind(day).bind(id).bind(rev)};
    if query.execute(conn).await?.rows_affected() != 1 {
        return Err(Error::Conflict);
    }
    Ok(())
}
