# Zwischenstand vom 19.12.2026 – Dependabot

Branch `milestone_creation`, zuletzt gepusht bis `8367b7e`. Alle folgenden Änderungen sind lokal, ohne Commit oder Push. Der separate Lerntext `docs/learning/git_push.md` gehört nicht zum Sicherheitsupdate.

## Bisher erledigt

Alle sieben GitHub-Meldungen betreffen `src-tauri/Cargo.lock`. SQLx 0.9.1 entfernt die indirekte RSA-Abhängigkeit aus der Sperrdatei. rust_xlsxwriter 0.106 bringt zip 9.10.0 für die drei ZIP-Meldungen mit. serde_with steht auf 3.25.0 und time auf 0.3.55. Rust 1.94.0 ist parallel installiert und für Projekt und Release-Workflow eingestellt.

GTK 3 benötigt weiterhin glib 0.18. Die lokale Kopie enthält die zwei geänderten Zeilen aus dem offiziellen Patch. Herkunft, Prüfsumme und Wartung stehen in [der Patch-Dokumentation](../src-tauri/vendor/README.md). Die Versionsnummer bleibt 0.18.5. GitHub hat den geänderten Stand noch nicht bewertet.

Unter Linux waren npm test, npm run build und die 12 bisherigen Rust-Tests mit GLib-Patch erfolgreich. Die lokale GLib-Kopie erzeugt 34 Compilerwarnungen.

## Morgen fortsetzen

1. Clippy und den letzten Testlauf mit dem neuen GLib-Regressionstest auswerten. Beim Schreiben der Notiz liefen die Prüfungen noch. Logs, falls noch vorhanden, unter `/tmp/stundenbuch-clippy.log` und `/tmp/stundenbuch-final-tests.log`.
2. Im Ordner `src-tauri` bei Bedarf erneut ausführen.

   ```sh
   cargo fmt -- --check
   cargo clippy --locked --all-targets -- -D warnings
   cargo test --locked
   cargo tree --locked -i glib
   ```

3. Offene Fehler beheben, den Iterator mit Optimierung und einen erfolgreichen XLSX-Export prüfen. Änderungen einschließlich neuer Dateien durchsehen. Windows und Android wurden nicht getestet.
4. Nach Übernahme auf den Standardbranch die [Dependabot-Meldungen](https://github.com/Banjio/simple_stundenbuch/security/dependabot) erneut prüfen.
