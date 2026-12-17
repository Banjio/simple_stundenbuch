mod domain;
mod export;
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
    app: tauri::AppHandle,
    book: State<'_, Book>,
    filter: reports::Selection,
    expected: reports::Report,
    format: export::Output,
) -> Result<String> {
    let report = reports::verified(book.db(&app).await?, &filter, expected).await?;
    let dir = app
        .path()
        .download_dir()
        .map(|dir| dir.join("Stundenbuch"))
        .or_else(|_| app.path().app_data_dir().map(|dir| dir.join("Exporte")))
        .map_err(|_| Error::Storage)?;
    tauri::async_runtime::spawn_blocking(move || export::write(&dir, &report, format))
        .await
        .map_err(|_| Error::Storage)?
}
fn main() -> std::result::Result<(), tauri::Error> {
    tauri::Builder::default()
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
            list_employees,
            put_employee,
            load_day,
            save_day,
            load_report,
            export_report
        ])
        .run(tauri::generate_context!())
}
