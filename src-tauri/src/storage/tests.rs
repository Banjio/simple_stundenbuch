use super::*;
fn person(name: &str) -> Input {
    Input {
        id: None,
        first_name: name.into(),
        address: None,
        last_name: "Probe".into(),
        active: true,
        revision: None,
    }
}
fn shift(id: &str, rev: Option<i64>) -> Change {
    Change {
        employee_id: id.into(),
        start: "07:00".into(),
        end: "16:00".into(),
        break_minutes: 60,
        expected_revision: rev,
    }
}
#[tokio::test]
async fn lifecycle() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.db");
    let db = open(&path).await.unwrap();
    let d = "2026-03-29";
    assert!(put(&db, person(" ")).await.is_err());
    let p = put(&db, person("A")).await.unwrap();
    let q = put(&db, person("B")).await.unwrap();
    let p = put(
        &db,
        Input {
            id: Some(p.id),
            revision: Some(1),
            ..person("AA")
        },
    )
    .await
    .unwrap();
    assert_eq!(list(&db).await.unwrap()[0].first_name, "AA");
    assert!(sqlx::query("INSERT INTO time_entries(employee_id,work_date,start_time,end_time,break_minutes) VALUES(99,'2026-03-29',0,1,0)").execute(&db).await.is_err());
    let a = &p.id;
    let b = &q.id;
    assert_eq!(
        save(&db, d, vec![shift(a, None), shift(b, None)])
            .await
            .unwrap()
            .total,
        960
    );
    assert!(save(&db, d, vec![shift(a, None)]).await.is_err());
    let correction = || Change {
        end: "15:00".into(),
        ..shift(a, Some(1))
    };
    assert_eq!(
        save(&db, d, vec![correction(), shift(b, Some(3))])
            .await
            .unwrap_err(),
        Error::Conflict
    );
    assert_eq!(
        read(&mut db.acquire().await.unwrap(), d)
            .await
            .unwrap()
            .total,
        960
    );
    put(
        &db,
        Input {
            id: Some(a.clone()),
            revision: Some(2),
            active: false,
            ..person("AA")
        },
    )
    .await
    .unwrap();
    assert!(save(&db, "2026-03-30", vec![shift(a, None)]).await.is_err());
    assert_eq!(save(&db, d, vec![correction()]).await.unwrap().total, 900);
    db.close().await;
    let db = open(&path).await.unwrap();
    let day = read(&mut db.acquire().await.unwrap(), d).await.unwrap();
    assert_eq!((day.total, day.rows.len()), (900, 2));
    assert!(!day.rows[0].employee.active);
    assert_eq!(day.rows[0].entry.as_ref().unwrap().end, "15:00");
    assert_eq!(
        read(&mut db.acquire().await.unwrap(), "2026-03-30")
            .await
            .unwrap()
            .rows
            .len(),
        1
    );
}

#[tokio::test]
async fn upgrade_history_and_restore() {
    use crate::backup;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book");
    let old = SqlitePool::connect_with(
        SqliteConnectOptions::new()
            .filename(&path)
            .create_if_missing(true),
    )
    .await
    .unwrap();
    let migrations = dir.path().join("old");
    std::fs::create_dir(&migrations).unwrap();
    std::fs::write(
        migrations.join("0001_book.sql"),
        include_str!("../../migrations/0001_book.sql"),
    )
    .unwrap();
    sqlx::migrate::Migrator::new(migrations)
        .await
        .unwrap()
        .run(&old)
        .await
        .unwrap();
    // Seed the original schema without calling application code that needs newer columns.
    let d = "2024-02-29";
    sqlx::raw_sql(
        "INSERT INTO employees(first_name,last_name) VALUES('Alt','Probe');
    INSERT INTO time_entries(employee_id,work_date,start_time,end_time,break_minutes)
    VALUES(1,'2024-02-29',420,960,60);",
    )
    .execute(&old)
    .await
    .unwrap();
    old.close().await;
    let db = open(&path).await.unwrap();
    assert_eq!(list(&db).await.unwrap()[0].address, None);
    let change = || Change {
        end: "15:00".into(),
        ..shift("1", Some(1))
    };
    assert!(save(&db, d, vec![change(), shift("99", Some(1))])
        .await
        .is_err());
    assert!(history(&db, d).await.unwrap().is_empty());
    save(&db, d, vec![change()]).await.unwrap();
    let hours = |p| Hours {
        start: "08:00".into(),
        end: "16:00".into(),
        break_minutes: p,
    };
    set_standard(&db, hours(30)).await.unwrap();
    assert!(set_standard(&db, hours(481)).await.is_err());
    let file = dir.path().join("copy");
    let safety = dir.path().join("before");
    backup::save(&db, &file).await.unwrap();
    assert!(backup::save(&db, &file).await.is_err());
    put(&db, person("Neu")).await.unwrap();
    let bad = dir.path().join("bad");
    std::fs::write(&bad, b"invalid").unwrap();
    assert!(backup::restore(&db, &bad, &safety).await.is_err());
    assert!(backup::restore(&db, &file, &file).await.is_err());
    assert_eq!(list(&db).await.unwrap().len(), 2);
    backup::restore(&db, &file, &safety).await.unwrap();
    db.close().await;
    let db = open(&path).await.unwrap();
    assert_eq!(list(&db).await.unwrap().len(), 1);
    assert_eq!(standard(&db).await.unwrap().unwrap().break_minutes, 30);
    let log = history(&db, d).await.unwrap();
    assert_eq!(log.len(), 1);
    assert_eq!(log[0].before.end, "16:00");
    assert_eq!(log[0].after.end, "15:00");
    backup::restore(&db, &safety, &dir.path().join("again"))
        .await
        .unwrap();
    assert_eq!(list(&db).await.unwrap().len(), 2);
}

#[tokio::test]
async fn optional_address() {
    let dir = tempfile::tempdir().unwrap();
    let db = open(&dir.path().join("db")).await.unwrap();
    let change = |rev: Option<i64>, value: &str| Input {
        id: rev.map(|_| "1".into()),
        revision: rev,
        address: Some(value.into()),
        ..person("Test")
    };
    for bad in ["A\nB", &"a".repeat(251)] {
        assert!(put(&db, change(None, bad)).await.is_err())
    }
    let p = put(&db, change(None, "  Testweg 1  ")).await.unwrap();
    assert_eq!(p.address.as_deref(), Some("Testweg 1"));
    put(&db, change(Some(1), "Testweg 2")).await.unwrap();
    let file = dir.path().join("backup");
    crate::backup::save(&db, &file).await.unwrap();
    put(&db, change(Some(2), "  ")).await.unwrap();
    assert_eq!(list(&db).await.unwrap()[0].address, None);
    crate::backup::restore(&db, &file, &dir.path().join("before"))
        .await
        .unwrap();
    assert_eq!(
        list(&db).await.unwrap()[0].address.as_deref(),
        Some("Testweg 2")
    );
}
