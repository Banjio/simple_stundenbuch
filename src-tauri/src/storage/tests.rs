use super::*;
fn person(name: &str) -> Input {
    Input {
        id: None,
        first_name: name.into(),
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
