# GLib für GTK 3

Tauri 2 nutzt unter Linux GTK 3 mit `glib` 0.18. Die veröffentlichte Korrektur ab 0.20 passt nicht zu dieser Abhängigkeit. Deshalb bindet [Cargo.toml](../Cargo.toml) die lokale Kopie über `[patch.crates-io]` ein.

Grundlage ist das unveränderte [Archiv glib 0.18.5](https://crates.io/api/v1/crates/glib/0.18.5/download) mit SHA-256 `233daaf6e83ae6a12a52055f568f9d7cf4671dabb78ff9560ab6da230ce00ee5`. Lizenz und Urheberangaben stehen in [LICENSE](glib-0.18.5/LICENSE) und [COPYRIGHT](glib-0.18.5/COPYRIGHT).

Die einzige Änderung im Archivinhalt ist die [Originalkorrektur aus gtk-rs 1343](https://github.com/gtk-rs/gtk-rs-core/pull/1343) in [variant_iter.rs](glib-0.18.5/src/variant_iter.rs). Der Ausgabezeiger ist veränderbar und wird als `&mut p` übergeben. Die Versionsnummer bleibt 0.18.5. Rein versionsbasierte Scanner können daher weiterhin [RUSTSEC-2024-0429](https://rustsec.org/advisories/RUSTSEC-2024-0429.html) melden.

Unter Linux im Ordner `src-tauri` mit `cargo tree --locked -i glib` die Quelle und mit `cargo test --locked --test glib_variant` den Iterator prüfen. Sobald die gesamte GTK-Abhängigkeitskette eine korrigierte Ausgabe unterstützt, den lokalen Patch und die Kopie entfernen und die Sperrdatei aktualisieren.
