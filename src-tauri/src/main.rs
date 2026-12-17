#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

fn main() -> std::result::Result<(), tauri::Error> {
    stundenbuch_lib::run()
}
