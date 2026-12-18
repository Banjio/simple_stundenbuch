# M4 – Ergänzung am 18.12.2026

## Linux PASS
- Q01, Q06. OPENSPEC_TELEMETRY=0, OpenSpec 2.4.1, validate --all --strict vor Beginn und validate extend-employee-template --strict vor Implementierung. npm run build, check, lint, format, npm test und npm audit --offline erfolgreich. Der Offline-Audit hat nur lokale Informationen. Keine neuen Abhängigkeiten. In src-tauri cargo fmt -- --check, cargo clippy --offline --locked --all-targets -- -D warnings, cargo build und test mit --offline --locked erfolgreich.
- Q02, Q03. 12 Rust-Tests einschließlich optional_address, restore_v1, upgrade_history_and_restore und template_identity. Altbestand mit NULL migriert, Adresse gesetzt, geändert, entfernt und per Sicherung wiederhergestellt. V1 ohne Adresse wieder eingelesen. F16a prüft Umlaute, Semikolon in Anführungszeichen, leere und abweichende Personendaten sowie die alte Vorlage.
- Q04, Q05. npm run ui mit Chromium und simuliertem IPC. Download bei leerer Datenbank, Adresse anlegen, bearbeiten und entfernen. Sichtprüfung docs/evidence/formular.png, personen.png, tag-360.png und tag-1280.png. GSETTINGS_BACKEND=memory python3 tests/native.py mit temporärem Profil, vier nativen Starts, Adressprüfung in SQLite, GTK-Download, neuer Kopfzeile und Import mit Konflikten. Beide Tests außerhalb der Sandbox wegen blockierter Sockets.

## Android PASS
- API 36 im x86_64-Emulator, Flugmodus, tauri android build --ci --debug --apk --target x86_64 und adb install -r. SHA-256 0ad57f2958bb4658d99b1d956bdb4d6d71ec3aef1c1c9fba75dbc3bd45810a8c.
- [Adresse](android-adresse.png) bei Test Muster auf Testweg 4 gesetzt, App-Prozess beendet und neu gestartet. test.csv aus Downloads mit Tag 2040-02-02, Muster, Test, Testweg 4, 07:00–16:00, 60 min, ID 1 über Systemdialog erfolgreich importiert. [Direkter Download](android-vorlage.png) und acht Spalten der gespeicherten Vorlage über ADB geprüft.

## Windows 11 x64 PASS
- cargo build --manifest-path src-tauri/Cargo.toml --release --locked --offline --target x86_64-pc-windows-gnu mit LLVM-MinGW wie beim ursprünglichen M4. EXE SHA-256 5a897f91369a2e3406d868b45f63336ea916c580650990377494555e8b490b15.
- KVM-Snapshot offline mit Test-CD. Nach Anmeldung die neue EXE von E: gestartet, Test Muster (ID 1) um Testweg 4 ergänzt und die gespeicherte Adresse in der Verwaltung geprüft. App beendet und neu gestartet. E:\test.csv mit denselben acht Spalten und Testwerten wie auf Android über den Dateidialog geöffnet und bestätigt. [Ergebnis](windows-import.png) mit einer neuen Buchung und keinen Konflikten. Kein Installer-Test.
