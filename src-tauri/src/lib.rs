mod backup;
mod domain;
mod export;
mod files;
mod import;
mod reports;
mod storage;
use domain::{Change, Error, Result};
use sqlx::SqlitePool;
use storage::{Day, Employee, Input};
use tauri::{Manager, State};
struct Book(tokio::sync::OnceCell<SqlitePool>);
impl Book {
    async fn db(&self, app: &tauri::AppHandle) -> Result<&SqlitePool> {
        self.0
            .get_or_try_init(|| async {
                let dir = app.path().app_data_dir().map_err(|_| Error::Storage)?;
                std::fs::create_dir_all(&dir).map_err(|_| Error::Storage)?;
                storage::open(&dir.join("stundenbuch.sqlite3")).await
            })
            .await
    }
}
#[tauri::command]
async fn list_employees(app: tauri::AppHandle, book: State<'_, Book>) -> Result<Vec<Employee>> {
    storage::list(book.db(&app).await?).await
}
#[tauri::command]
async fn put_employee(
    app: tauri::AppHandle,
    book: State<'_, Book>,
    input: Input,
) -> Result<Employee> {
    storage::put(book.db(&app).await?, input).await
}
#[tauri::command]
async fn load_day(app: tauri::AppHandle, book: State<'_, Book>, date: String) -> Result<Day> {
    storage::read(&mut *book.db(&app).await?.acquire().await?, &date).await
}
#[tauri::command]
async fn save_day(
    app: tauri::AppHandle,
    book: State<'_, Book>,
    date: String,
    changes: Vec<Change>,
) -> Result<Day> {
    storage::save(book.db(&app).await?, &date, changes).await
}
#[tauri::command]
async fn load_report(
    app: tauri::AppHandle,
    book: State<'_, Book>,
    filter: reports::Selection,
) -> Result<reports::Report> {
    reports::read(book.db(&app).await?, &filter).await
}
#[tauri::command]
async fn export_report(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    book: State<'_, Book>,
    filter: reports::Selection,
    expected: reports::Report,
    format: export::Output,
) -> Result<Option<String>> {
    let db = book.db(&app).await?;
    let report = reports::verified(db, &filter, expected).await?;
    let stem = format!("Stundenbuch_{}_{}", report.start, report.end);
    let ext = match format {
        export::Output::Csv => "csv",
        export::Output::Xlsx => "xlsx",
    };
    let Some(path) = files::destination(&window, stem, ext).await? else {
        return Ok(None);
    };
    let report = reports::verified(db, &filter, report).await?;
    let dest = path.path.clone();
    tauri::async_runtime::spawn_blocking(move || export::write(&dest, &report, format))
        .await
        .map_err(|_| Error::Storage)??;
    path.publish(&window).await
}

#[tauri::command]
async fn load_history(
    app: tauri::AppHandle,
    book: State<'_, Book>,
    date: String,
) -> Result<Vec<storage::Correction>> {
    storage::history(book.db(&app).await?, &date).await
}
#[tauri::command]
async fn load_standard(
    app: tauri::AppHandle,
    book: State<'_, Book>,
) -> Result<Option<storage::Hours>> {
    storage::standard(book.db(&app).await?).await
}
#[tauri::command]
async fn save_standard(
    app: tauri::AppHandle,
    book: State<'_, Book>,
    hours: storage::Hours,
) -> Result<storage::Hours> {
    storage::set_standard(book.db(&app).await?, hours).await
}
fn timestamp() -> String {
    chrono::Local::now()
        .format("%Y-%m-%d_%H-%M-%S-%3f")
        .to_string()
}
#[tauri::command]
async fn save_backup(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    book: State<'_, Book>,
) -> Result<Option<String>> {
    let Some(path) = files::destination(
        &window,
        format!("Stundenbuch_{}", timestamp()),
        "stundenbuch",
    )
    .await?
    else {
        return Ok(None);
    };
    backup::save(book.db(&app).await?, &path.path).await?;
    path.publish(&window).await
}
#[derive(Default)]
struct Pending(tokio::sync::Mutex<Option<files::Document>>);
#[tauri::command]
async fn choose_backup(
    previous: bool,
    window: tauri::WebviewWindow,
    pending: State<'_, Pending>,
) -> Result<Option<String>> {
    let mut slot = pending.0.lock().await;
    *slot = None;
    *slot = if previous {
        let dir = window
            .path()
            .app_data_dir()
            .map_err(|_| Error::Storage)?
            .join("Sicherungen");
        files::previous(&dir)?
    } else {
        files::open(window, "stundenbuch").await?
    };
    Ok(slot.as_ref().map(|p| p.label.clone()))
}
#[tauri::command]
async fn finish_restore(
    app: tauri::AppHandle,
    book: State<'_, Book>,
    pending: State<'_, Pending>,
    confirm: bool,
) -> Result<Option<String>> {
    let path = pending.0.lock().await.take().ok_or(Error::Invalid)?;
    if !confirm {
        return Ok(None);
    }
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|_| Error::Storage)?
        .join("Sicherungen");
    std::fs::create_dir_all(&dir).map_err(|_| Error::Storage)?;
    let safety = dir.join(format!("Vor_Wiederherstellung_{}.stundenbuch", timestamp()));
    backup::restore(book.db(&app).await?, &path.path, &safety).await?;
    Ok(Some(safety.to_string_lossy().into_owned()))
}
#[cfg(mobile)]
#[tauri::mobile_entry_point]
fn mobile_start() {
    if run().is_err() {
        eprintln!("Stundenbuch konnte nicht gestartet werden.");
    }
}

pub fn run() -> std::result::Result<(), tauri::Error> {
    let builder = tauri::Builder::default();
    #[cfg(target_os = "android")]
    let builder = builder.plugin(
        tauri::plugin::Builder::<tauri::Wry>::new("documents")
            .setup(|app, api| {
                let handle =
                    api.register_android_plugin("de.stundenbuch.desktop", "DocumentsPlugin")?;
                app.manage(handle);
                Ok(())
            })
            .build(),
    );
    builder
        .manage(import::Session::default())
        .manage(Pending::default())
        .manage(Book(tokio::sync::OnceCell::new()))
        .setup(|app| {
            if std::env::var("TAURI_WEBVIEW_AUTOMATION").as_deref() == Ok("true") {
                if let Some(window) = app.get_webview_window("main") {
                    window.set_title("Stundenbuch – automatisierter Test")?;
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            import::save_template,
            import::choose_csv,
            import::finish_csv,
            load_history,
            load_standard,
            save_standard,
            save_backup,
            choose_backup,
            finish_restore,
            list_employees,
            put_employee,
            load_day,
            save_day,
            load_report,
            export_report
        ])
        .run(tauri::generate_context!())
}
