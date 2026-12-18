use crate::domain::{Error, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{SqliteConnection, SqlitePool};
use std::{
    io::{Read, Write},
    path::Path,
};

const LIMIT: u64 = 128 * 1024 * 1024;
type Person = (i64, String, String, i64, i64, String, String);
type Entry = (i64, i64, String, i64, i64, i64, i64, String, String);
type Correction = (i64, i64, String, i64, i64, i64, i64, i64, i64);
#[derive(Serialize, Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    version: u8,
    people: Vec<Person>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    addresses: Option<std::collections::BTreeMap<i64, String>>,
    entries: Vec<Entry>,
    corrections: Vec<Correction>,
    standard: Vec<(i64, i64, i64, i64)>,
}
async fn snapshot(conn: &mut SqliteConnection) -> Result<Snapshot> {
    Ok(Snapshot{version:2,
    addresses:Some(sqlx::query_as("SELECT id,address FROM employees WHERE address IS NOT NULL").fetch_all(&mut *conn).await?.into_iter().collect()),
    people:sqlx::query_as("SELECT id,first_name,last_name,active,revision,created_at,updated_at FROM employees ORDER BY id").fetch_all(&mut *conn).await?,
    entries:sqlx::query_as("SELECT id,employee_id,work_date,start_time,end_time,break_minutes,revision,created_at,updated_at FROM time_entries ORDER BY id").fetch_all(&mut *conn).await?,
    corrections:sqlx::query_as("SELECT id,entry_id,changed_at,old_start,old_end,old_pause,new_start,new_end,new_pause FROM corrections ORDER BY id").fetch_all(&mut *conn).await?,
    standard:sqlx::query_as("SELECT id,start_time,end_time,pause FROM standard_hours").fetch_all(conn).await?})
}
fn read(path: &Path) -> Result<Snapshot> {
    let file = std::fs::File::open(path).map_err(|_| Error::Storage)?;
    if !file.metadata().map_err(|_| Error::Storage)?.is_file() {
        return Err(Error::Invalid);
    }
    let mut bytes = Vec::new();
    file.take(LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| Error::Storage)?;
    if bytes.len() as u64 > LIMIT
        || bytes.len() < 32
        || Sha256::digest(&bytes[32..])[..] != bytes[..32]
    {
        return Err(Error::Invalid);
    }
    let mut data: Snapshot = serde_json::from_slice(&bytes[32..]).map_err(|_| Error::Invalid)?;
    match (data.version, &data.addresses) {
        (1, None) => {
            data.version = 2;
            data.addresses = Some(Default::default());
        }
        (2, Some(_)) => {}
        _ => return Err(Error::Invalid),
    }
    Ok(data)
}
fn write(path: &Path, data: &Snapshot) -> Result<()> {
    let bytes = serde_json::to_vec(data).map_err(|_| Error::Storage)?;
    if bytes.len() as u64 + 32 > LIMIT {
        return Err(Error::Storage);
    }
    let mut file = tempfile::NamedTempFile::new_in(path.parent().ok_or(Error::Storage)?)
        .map_err(|_| Error::Storage)?;
    file.write_all(&Sha256::digest(&bytes))
        .and_then(|_| file.write_all(&bytes))
        .and_then(|_| file.as_file().sync_all())
        .map_err(|_| Error::Storage)?;
    if &read(file.path())? != data {
        return Err(Error::Storage);
    }
    file.persist_noclobber(path).map_err(|_| Error::Storage)?;
    Ok(())
}
pub async fn save(db: &SqlitePool, path: &Path) -> Result<()> {
    let mut tx = db.begin().await?;
    let data = snapshot(&mut tx).await?;
    tx.commit().await?;
    write(path, &data)
}
pub async fn restore(db: &SqlitePool, path: &Path, safety: &Path) -> Result<()> {
    let data = read(path)?;
    let mut tx = db.begin_with("BEGIN IMMEDIATE").await?;
    write(safety, &snapshot(&mut tx).await?)?;
    for statement in [
        "DELETE FROM corrections",
        "DELETE FROM time_entries",
        "DELETE FROM employees",
        "DELETE FROM standard_hours",
    ] {
        sqlx::query(statement).execute(&mut *tx).await?;
    }
    for (id, a, b, active, rev, created, updated) in &data.people {
        if *id <= 0
            || [a, b].iter().any(|s| {
                s.trim().is_empty() || s.chars().any(char::is_control) || s.chars().count() > 100
            })
        {
            return Err(Error::Invalid);
        }
        let address = data
            .addresses
            .as_ref()
            .and_then(|map| map.get(id))
            .map(String::as_str);
        sqlx::query("INSERT INTO employees(id,first_name,last_name,active,revision,created_at,updated_at,address) VALUES(?,?,?,?,?,?,?,?)")
            .bind(id)
            .bind(a)
            .bind(b)
            .bind(active)
            .bind(rev)
            .bind(created)
            .bind(updated)
            .bind(crate::domain::normalize_address(address)?)
            .execute(&mut *tx)
            .await?;
    }
    for (id, person, day, a, b, p, rev, created, updated) in &data.entries {
        crate::domain::date(day)?;
        sqlx::query("INSERT INTO time_entries VALUES(?,?,?,?,?,?,?,?,?)")
            .bind(id)
            .bind(person)
            .bind(day)
            .bind(a)
            .bind(b)
            .bind(p)
            .bind(rev)
            .bind(created)
            .bind(updated)
            .execute(&mut *tx)
            .await?;
    }
    for (id, entry, at, a, b, p, c, d, q) in &data.corrections {
        sqlx::query("INSERT INTO corrections VALUES(?,?,?,?,?,?,?,?,?)")
            .bind(id)
            .bind(entry)
            .bind(at)
            .bind(a)
            .bind(b)
            .bind(p)
            .bind(c)
            .bind(d)
            .bind(q)
            .execute(&mut *tx)
            .await?;
    }
    for (id, a, b, p) in &data.standard {
        sqlx::query("INSERT INTO standard_hours VALUES(?,?,?,?)")
            .bind(id)
            .bind(a)
            .bind(b)
            .bind(p)
            .execute(&mut *tx)
            .await?;
    }
    if snapshot(&mut tx).await? != data {
        return Err(Error::Invalid);
    }
    tx.commit().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn restore_v1() {
        let dir = tempfile::tempdir().unwrap();
        let db = crate::storage::open(&dir.path().join("db")).await.unwrap();
        sqlx::query(
            "INSERT INTO employees(first_name,last_name,address) VALUES('A','Test','Testweg')",
        )
        .execute(&db)
        .await
        .unwrap();
        let mut old = snapshot(&mut db.acquire().await.unwrap()).await.unwrap();
        old.version = 1;
        old.addresses = None;
        let bytes = serde_json::to_vec(&old).unwrap();
        let file = dir.path().join("old");
        std::fs::write(&file, [Sha256::digest(&bytes).to_vec(), bytes].concat()).unwrap();
        restore(&db, &file, &dir.path().join("before"))
            .await
            .unwrap();
        assert_eq!(
            snapshot(&mut db.acquire().await.unwrap())
                .await
                .unwrap()
                .addresses,
            Some(Default::default())
        );
    }
    #[tokio::test]
    async fn rollback_on_invalid_interval() {
        let dir = tempfile::tempdir().unwrap();
        let db = crate::storage::open(&dir.path().join("db")).await.unwrap();
        sqlx::query("INSERT INTO employees(first_name,last_name) VALUES('A','Test')")
            .execute(&db)
            .await
            .unwrap();
        let mut data = snapshot(&mut db.acquire().await.unwrap()).await.unwrap();
        data.people.clear();
        data.standard.push((1, 600, 400, 0));
        let bad = dir.path().join("bad");
        write(&bad, &data).unwrap();
        assert!(restore(&db, &bad, &dir.path().join("before"))
            .await
            .is_err());
        assert_eq!(crate::storage::list(&db).await.unwrap().len(), 1);
    }
}
