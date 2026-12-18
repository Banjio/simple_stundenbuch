use crate::domain::{Error, Result};
use std::path::PathBuf;
use tauri::WebviewWindow;

#[cfg(target_os = "linux")]
async fn desktop_choose(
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
                (
                    if ext == "csv" {
                        "CSV öffnen"
                    } else {
                        "Sicherung öffnen"
                    },
                    FileChooserAction::Open,
                    "Öffnen",
                )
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
            filter.add_pattern(&format!("*.{}", ext.to_uppercase()));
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

#[cfg(any(windows, target_os = "macos"))]
async fn desktop_choose(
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

pub struct Document {
    pub path: PathBuf,
    pub label: String,
    #[cfg(target_os = "android")]
    _cache: Option<tempfile::TempDir>,
}
impl Document {
    pub async fn publish(self, _window: &WebviewWindow) -> Result<Option<String>> {
        #[cfg(target_os = "android")]
        return android::transfer(_window, &self.path, Some(&self.label)).await;
        #[cfg(desktop)]
        Ok(Some(self.label))
    }
}
pub async fn open(window: WebviewWindow, ext: &'static str) -> Result<Option<Document>> {
    #[cfg(desktop)]
    {
        Ok(desktop_choose(window, None, ext)
            .await?
            .map(|path| Document {
                label: path.to_string_lossy().into_owned(),
                path,
            }))
    }
    #[cfg(target_os = "android")]
    {
        let mut doc = android::staged(&window, format!("Import.{ext}"))?;
        let Some(label) = android::transfer(&window, &doc.path, None).await? else {
            return Ok(None);
        };
        doc.label = label;
        Ok(Some(doc))
    }
}
pub async fn destination(
    window: &WebviewWindow,
    stem: String,
    ext: &'static str,
) -> Result<Option<Document>> {
    let name = format!("{stem}.{ext}");
    #[cfg(target_os = "android")]
    return android::staged(window, name).map(Some);
    #[cfg(desktop)]
    {
        let Some(mut path) = desktop_choose(window.clone(), Some(name), ext).await? else {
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
        Ok(Some(Document {
            label: path.to_string_lossy().into_owned(),
            path,
        }))
    }
}

#[cfg(target_os = "android")]
mod android {
    use super::*;
    use tauri::Manager;
    pub fn staged(window: &WebviewWindow, label: String) -> Result<Document> {
        let dir = window.path().app_cache_dir().map_err(|_| Error::Storage)?;
        std::fs::create_dir_all(&dir).map_err(|_| Error::Storage)?;
        let cache = tempfile::tempdir_in(dir).map_err(|_| Error::Storage)?;
        Ok(Document {
            path: cache.path().join("transfer"),
            label,
            _cache: Some(cache),
        })
    }
    pub async fn transfer(
        window: &WebviewWindow,
        path: &std::path::Path,
        name: Option<&str>,
    ) -> Result<Option<String>> {
        let plugin = window.state::<tauri::plugin::PluginHandle<tauri::Wry>>();
        plugin
            .run_mobile_plugin_async("transfer", serde_json::json!({"path":path,"name":name}))
            .await
            .map_err(|_| Error::Storage)
    }
}

pub fn previous(dir: &std::path::Path) -> Result<Option<Document>> {
    if !dir.try_exists().map_err(|_| Error::Storage)? {
        return Ok(None);
    }
    let mut latest = None;
    for entry in std::fs::read_dir(dir).map_err(|_| Error::Storage)? {
        let entry = entry.map_err(|_| Error::Storage)?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with("Vor_Wiederherstellung_")
            && name.ends_with(".stundenbuch")
            && entry.file_type().map_err(|_| Error::Storage)?.is_file()
            && latest.as_ref().is_none_or(|d: &Document| name > d.label)
        {
            latest = Some(Document {
                label: name,
                path: entry.path(),
                #[cfg(target_os = "android")]
                _cache: None,
            });
        }
    }
    Ok(latest)
}
