use crate::{
    domain::{self, Change, Error, Result},
    export, files,
    storage::{self, Hours},
    Book,
};
use serde::{Deserialize, Serialize};
use sqlx::{SqliteConnection, SqlitePool};
use std::{collections::HashSet, io::Read};
use tauri::{State, WebviewWindow};

const HEADER: &str = "Mitarbeiter-ID;Arbeitsdatum;Beginn;Ende;Pause (Min.)";
const LIMIT: u64 = 4 * 1024 * 1024;

#[tauri::command]
pub async fn save_template(window: WebviewWindow) -> Result<Option<String>> {
    let Some(doc) = files::destination(&window, "Stundenbuch_Vorlage".into(), "csv").await? else {
        return Ok(None);
    };
    let path = doc.path.clone();
    tauri::async_runtime::spawn_blocking(move || {
        export::write_file(&path, format!("\u{feff}{HEADER}\r\n").as_bytes())
    })
    .await
    .map_err(|_| Error::Storage)??;
    doc.publish(&window).await
}

#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum Failure {
    File { message: String },
    System(Error),
}
impl From<Error> for Failure {
    fn from(e: Error) -> Self {
        Self::System(e)
    }
}
impl From<sqlx::Error> for Failure {
    fn from(e: sqlx::Error) -> Self {
        Self::System(e.into())
    }
}
type Checked<T> = std::result::Result<T, Failure>;
fn invalid(line: usize, reason: &str) -> Failure {
    Failure::File {
        message: format!("Zeile {line} – {reason}"),
    }
}
struct Record {
    line: usize,
    id: i64,
    date: String,
    hours: Hours,
}
fn fields(line: &str) -> impl Iterator<Item = &str> {
    line.split(';').map(|s| {
        let s = s.trim();
        s.strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .unwrap_or(s)
    })
}
fn number(s: &str) -> Option<i64> {
    s.bytes()
        .all(|b| b.is_ascii_digit())
        .then(|| s.parse().ok())
        .flatten()
}
fn parse(bytes: &[u8]) -> Checked<Vec<Record>> {
    if bytes.len() as u64 > LIMIT {
        return Err(Failure::File {
            message: "Die Datei darf höchstens 4 MiB groß sein.".into(),
        });
    }
    let text = std::str::from_utf8(bytes).map_err(|_| Failure::File {
        message: "Bitte als UTF-8 speichern.".into(),
    })?;
    let mut lines = text.trim_start_matches('\u{feff}').lines().enumerate();
    if !lines
        .next()
        .is_some_and(|(_, s)| fields(s).eq(HEADER.split(';')))
    {
        return Err(invalid(1, "Bitte die Kopfzeile der CSV-Vorlage verwenden."));
    }
    let mut rows = Vec::new();
    let mut keys = HashSet::new();
    for (index, s) in lines {
        if s.trim().is_empty() {
            continue;
        }
        let line = index + 1;
        if rows.len() >= 10000 {
            return Err(invalid(line, "Maximal 10 000 Buchungen pro Datei."));
        }
        let mut parts = fields(s);
        let (Some(key), Some(day), Some(start), Some(end), Some(pause), None) = (
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
        ) else {
            return Err(invalid(line, "Fünf Spalten mit Semikolon trennen."));
        };
        let id = number(key)
            .filter(|n| *n > 0)
            .ok_or_else(|| invalid(line, "Mitarbeiter-ID prüfen."))?;
        domain::date(day)
            .map_err(|_| invalid(line, "Arbeitsdatum im Format JJJJ-MM-TT angeben."))?;
        let break_minutes =
            number(pause).ok_or_else(|| invalid(line, "Pause in ganzen Minuten angeben."))?;
        domain::interval(start, end, break_minutes)
            .map_err(|_| invalid(line, "Beginn, Ende und Pausendauer prüfen."))?;
        if !keys.insert((id, day)) {
            return Err(invalid(line, "Mitarbeiter und Datum kommen mehrfach vor."));
        }
        rows.push(Record {
            line,
            id,
            date: day.into(),
            hours: Hours {
                start: start.into(),
                end: end.into(),
                break_minutes,
            },
        });
    }
    if rows.is_empty() {
        return Err(invalid(2, "Keine Buchungen vorhanden."));
    }
    Ok(rows)
}

#[derive(PartialEq, sqlx::FromRow)]
struct Stored {
    person: String,
    active: bool,
    revision: Option<i64>,
    start: Option<i64>,
    end: Option<i64>,
    pause: Option<i64>,
}
impl Stored {
    fn hours(&self) -> Option<Hours> {
        Some(Hours::new((self.start?, self.end?, self.pause?)))
    }
}
async fn snapshot(conn: &mut SqliteConnection, rows: &[Record]) -> Checked<Vec<Stored>> {
    let mut state = Vec::with_capacity(rows.len());
    for row in rows {
        let stored = sqlx::query_as::<_, Stored>(
            "SELECT first_name || ' ' || last_name || ' · ID ' || e.id AS person, e.active,
 t.revision,t.start_time AS start,t.end_time AS end,t.break_minutes AS pause
 FROM employees e LEFT JOIN time_entries t ON t.employee_id=e.id AND t.work_date=? WHERE e.id=?",
        )
        .bind(&row.date)
        .bind(row.id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| invalid(row.line, "Unbekannte Mitarbeiter-ID."))?;
        if !stored.active && stored.revision.is_none() {
            return Err(invalid(
                row.line,
                "Keine neue Buchung für archivierte Mitarbeiter möglich.",
            ));
        }
        state.push(stored);
    }
    Ok(state)
}
#[derive(Serialize)]
struct Conflict {
    line: usize,
    person: String,
    date: String,
    before: Hours,
    after: Hours,
}
#[derive(Serialize)]
pub struct Preview {
    token: u32,
    added: usize,
    identical: usize,
    conflicts: Vec<Conflict>,
}
#[derive(Default)]
struct Batch {
    token: u32,
    rows: Vec<Record>,
    state: Vec<Stored>,
}
#[derive(Default)]
pub struct Session(tokio::sync::Mutex<Batch>);
#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Decision {
    Cancel,
    Ignore,
    Overwrite,
    Add,
}
impl Batch {
    fn preview(&mut self, state: Vec<Stored>) -> Preview {
        self.token = self.token.wrapping_add(1);
        self.state = state;
        let mut view = Preview {
            token: self.token,
            added: 0,
            identical: 0,
            conflicts: vec![],
        };
        for (row, current) in self.rows.iter().zip(&self.state) {
            match current.hours() {
                None => view.added += 1,
                Some(h) if h == row.hours => view.identical += 1,
                Some(before) => view.conflicts.push(Conflict {
                    line: row.line,
                    person: current.person.clone(),
                    date: row.date.clone(),
                    before,
                    after: row.hours.clone(),
                }),
            }
        }
        view
    }
    async fn finish(
        &mut self,
        db: &SqlitePool,
        token: u32,
        decision: Decision,
    ) -> Checked<Option<Preview>> {
        if token != self.token || self.rows.is_empty() {
            return Err(Error::Conflict.into());
        }
        if decision != Decision::Cancel {
            let mut tx = db.begin_with("BEGIN IMMEDIATE").await?;
            let current = snapshot(&mut tx, &self.rows).await?;
            if current != self.state {
                tx.rollback().await?;
                return Ok(Some(self.preview(current)));
            }
            for (row, old) in self.rows.iter().zip(current) {
                let h = &row.hours;
                if let Some(before) = old.hours() {
                    if before == *h || decision == Decision::Ignore {
                        continue;
                    }
                    if decision != Decision::Overwrite {
                        return Err(Error::Conflict.into());
                    }
                }
                let change = Change {
                    employee_id: row.id.to_string(),
                    start: h.start.clone(),
                    end: h.end.clone(),
                    break_minutes: h.break_minutes,
                    expected_revision: old.revision,
                };
                storage::write_entry(&mut tx, &row.date, row.id, &change).await?;
            }
            tx.commit().await?;
        }
        self.rows.clear();
        self.state.clear();
        Ok(None)
    }
}
#[tauri::command]
pub async fn choose_csv(
    window: WebviewWindow,
    app: tauri::AppHandle,
    book: State<'_, Book>,
    session: State<'_, Session>,
) -> Checked<Option<Preview>> {
    let mut batch = session.0.lock().await;
    batch.rows.clear();
    batch.state.clear();
    let Some(doc) = files::open(window, "csv").await? else {
        return Ok(None);
    };
    let rows = tauri::async_runtime::spawn_blocking(move || {
        let mut data = Vec::new();
        std::fs::File::open(&doc.path)
            .and_then(|f| f.take(LIMIT + 1).read_to_end(&mut data))
            .map_err(|_| Error::Storage)?;
        parse(&data)
    })
    .await
    .map_err(|_| Error::Storage)??;
    let mut tx = book.db(&app).await?.begin().await?;
    let state = snapshot(&mut tx, &rows).await?;
    tx.commit().await?;
    batch.rows = rows;
    Ok(Some(batch.preview(state)))
}
#[tauri::command]
pub async fn finish_csv(
    app: tauri::AppHandle,
    book: State<'_, Book>,
    session: State<'_, Session>,
    token: u32,
    decision: Decision,
) -> Checked<Option<Preview>> {
    session
        .0
        .lock()
        .await
        .finish(book.db(&app).await?, token, decision)
        .await
}

#[cfg(test)]
mod tests {
    use super::*;
    fn records(s: &str) -> Checked<Vec<Record>> {
        parse(format!("\u{feff}{HEADER}\r\n{s}").as_bytes())
    }
    #[test]
    fn format_and_limits() {
        let rows = records("\n\"1\";2024-02-29;07:00;16:00;540").unwrap();
        assert_eq!(rows[0].line, 3);
        for s in [
            "",
            "1;2025-02-29;07:00;16:00;0",
            "1;2024-02-29;07:00;16:00;541",
            "1;2024-02-29;07:00;16:00;-1",
            "=2;2024-02-29;07:00;16:00;0",
            "1;2024-02-29;17:00;16:00;0",
            "1;2024-02-29;07:00;16:00;0\n01;2024-02-29;07:00;16:00;1",
            "1;2024-02-29;07:00;16:00;0;",
        ] {
            assert!(records(s).is_err())
        }
        assert!(parse(&[255]).is_err());
        assert!(parse(b"wrong").is_err());
        assert!(parse(&vec![0; LIMIT as usize + 1]).is_err());
    }
    async fn preview(db: &SqlitePool, s: &str) -> Checked<(Batch, Preview)> {
        let mut batch = Batch {
            rows: records(s)?,
            ..Default::default()
        };
        let state = snapshot(&mut *db.acquire().await?, &batch.rows).await?;
        let view = batch.preview(state);
        Ok((batch, view))
    }
    #[tokio::test]
    async fn mixed_import() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.db");
        let db = storage::open(&path).await.unwrap();
        sqlx::raw_sql("INSERT INTO employees(first_name,last_name) VALUES('Test','Person');
 INSERT INTO time_entries(employee_id,work_date,start_time,end_time,break_minutes) VALUES (1,'2026-01-02',420,960,60),(1,'2026-01-03',420,960,60);").execute(&db).await.unwrap();
        let data =
            "1;2026-01-01;07:00;16:00;60\n1;2026-01-02;07:00;16:00;60\n1;2026-01-03;07:00;15:00;60";
        assert!(preview(&db, "2;2026-01-01;07:00;16:00;60").await.is_err());
        for decision in [Decision::Cancel, Decision::Ignore, Decision::Overwrite] {
            let (mut batch, v) = preview(&db, data).await.unwrap();
            assert_eq!(
                (v.added, v.identical, v.conflicts.len(), v.conflicts[0].line),
                (1, 1, 1, 4)
            );
            let cancel = decision == Decision::Cancel;
            let overwrite = decision == Decision::Overwrite;
            if overwrite {
                sqlx::query("CREATE TRIGGER fail BEFORE UPDATE ON time_entries BEGIN SELECT RAISE(ABORT,'test'); END").execute(&db).await.unwrap();
                assert!(batch
                    .finish(&db, v.token, Decision::Overwrite)
                    .await
                    .is_err());
                assert_eq!(
                    storage::read(&mut db.acquire().await.unwrap(), "2026-01-01")
                        .await
                        .unwrap()
                        .total,
                    0
                );
                sqlx::query("DROP TRIGGER fail").execute(&db).await.unwrap();
            }
            assert!(batch
                .finish(&db, v.token, decision)
                .await
                .unwrap()
                .is_none());
            assert!(batch
                .finish(&db, v.token, Decision::Overwrite)
                .await
                .is_err());
            assert_eq!(
                storage::history(&db, "2026-01-03").await.unwrap().len(),
                usize::from(overwrite)
            );
            assert_eq!(
                storage::read(&mut db.acquire().await.unwrap(), "2026-01-01")
                    .await
                    .unwrap()
                    .total,
                if cancel { 0 } else { 480 }
            );
            sqlx::query("DELETE FROM time_entries WHERE work_date='2026-01-01'")
                .execute(&db)
                .await
                .unwrap();
        }
        let (mut batch, v) = preview(&db, data).await.unwrap();
        sqlx::query("UPDATE time_entries SET break_minutes=30 WHERE work_date='2026-01-02'")
            .execute(&db)
            .await
            .unwrap();
        let fresh = batch
            .finish(&db, v.token, Decision::Add)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(fresh.conflicts[0].line, 3);
        assert!(batch
            .finish(&db, v.token, Decision::Overwrite)
            .await
            .is_err());
        batch
            .finish(&db, fresh.token, Decision::Ignore)
            .await
            .unwrap();
        sqlx::query("UPDATE employees SET active=0")
            .execute(&db)
            .await
            .unwrap();
        assert!(preview(&db, "1;2026-01-04;07:00;16:00;60").await.is_err());
        assert!(preview(&db, data).await.is_ok());
        db.close().await;
        let db = storage::open(&path).await.unwrap();
        assert_eq!(
            storage::read(&mut db.acquire().await.unwrap(), "2026-01-03")
                .await
                .unwrap()
                .total,
            420
        );
    }
}
