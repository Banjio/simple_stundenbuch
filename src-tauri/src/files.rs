use crate::domain::{Error, Result};
use std::path::PathBuf;
use tauri::WebviewWindow;

#[cfg(target_os = "linux")]
pub async fn choose(
    window: WebviewWindow,
    name: Option<String>,
    ext: &'static str,
) -> Result<Option<PathBuf>> {
    use gtk::{prelude::*, FileChooserAction, FileChooserDialog, ResponseType};
    let (send, receive) = tokio::sync::oneshot::channel();
    window
        .clone()
        .run_on_main_thread(move || {
            let Ok(parent) = window.gtk_window() else {
                return;
            };
            let (title, action, accept) = if name.is_some() {
                ("Speichern unter", FileChooserAction::Save, "Speichern")
            } else {
                ("Sicherung öffnen", FileChooserAction::Open, "Öffnen")
            };
            let dialog = FileChooserDialog::with_buttons(
                Some(title),
                Some(&parent),
                action,
                &[
                    ("Abbrechen", ResponseType::Cancel),
                    (accept, ResponseType::Accept),
                ],
            );
            dialog.set_modal(true);
            dialog.set_local_only(true);
            dialog.set_default_response(ResponseType::Accept);
            let filter = gtk::FileFilter::new();
            filter.add_pattern(&format!("*.{ext}"));
            filter.set_name(Some(&ext.to_uppercase()));
            dialog.add_filter(filter);
            if let Some(name) = name {
                dialog.set_current_name(&name);
            }
            let send = std::cell::RefCell::new(Some(send));
            dialog.connect_response(move |dialog, response| {
                let path = if response == ResponseType::Accept {
                    dialog.filename().map(Some).ok_or(Error::Storage)
                } else {
                    Ok(None)
                };
                if let Some(sender) = send.borrow_mut().take() {
                    let _ = sender.send(path);
                }
                dialog.close();
            });
            dialog.show();
        })
        .map_err(|_| Error::Storage)?;
    receive.await.map_err(|_| Error::Storage)?
}

#[cfg(not(target_os = "linux"))]
pub async fn choose(
    window: WebviewWindow,
    name: Option<String>,
    ext: &'static str,
) -> Result<Option<PathBuf>> {
    tauri::async_runtime::spawn_blocking(move || {
        let dialog = rfd::FileDialog::new()
            .set_parent(&window)
            .add_filter(ext, &[ext]);
        match name {
            Some(name) => dialog.set_file_name(name).save_file(),
            None => dialog.pick_file(),
        }
    })
    .await
    .map_err(|_| Error::Storage)
}

pub async fn destination(
    window: WebviewWindow,
    stem: String,
    ext: &'static str,
) -> Result<Option<PathBuf>> {
    let Some(mut path) = choose(window, Some(format!("{stem}.{ext}")), ext).await? else {
        return Ok(None);
    };
    if path.extension().is_none() {
        path.set_extension(ext);
    }
    if !path
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case(ext))
    {
        return Err(Error::Invalid);
    }
    Ok(Some(path))
}
