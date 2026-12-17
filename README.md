# Stundenbuch

Lokale Einzelplatz-App für die tägliche Erfassung. Unter Linux x86_64 geprüft mit Node 26.15, npm, Rust/Cargo 1.87, C-Toolchain, pkg-config, GTK 3 und WebKitGTK 4.1 (2.54.5). Tauri 2 nutzt die System-WebView. Die Datenbankbibliothek wird mit SQLx eingebunden.

## Start

Im Projektverzeichnis bei der ersten Einrichtung mit Zugriff auf npm und crates.io ausführen.

```sh
npm ci
npm start
```

npm start baut das Frontend und startet die Tauri-App über Cargo. Nach dem Build kann die Linux-App direkt offline gestartet werden.

```sh
./src-tauri/target/debug/stundenbuch
```

Beim ersten Start eine Person anlegen, am gewählten Datum Beginn und Ende als HH:MM eintragen, optional Pausenminuten ergänzen und „Alle Stunden speichern“ wählen. Zum Korrigieren den Tag erneut öffnen. Archivierte Personen bleiben an Tagen mit gespeicherten Zeiten sichtbar.

Die Datei stundenbuch.sqlite3 liegt im Tauri-App-Datenverzeichnis de.stundenbuch.desktop, unter Linux standardmäßig in ~/.local/share/de.stundenbuch.desktop/. Pro Benutzerprofil eigener Bestand. Keine Synchronisation. Ungespeicherte Eingaben überleben keinen Prozessabbruch. Für eine manuelle Dateisicherung alle App-Instanzen schließen und das vollständige Datenverzeichnis kopieren. Vor Rückspielen den aktuellen Ordner separat sichern. Integrierte Sicherung und Wiederherstellung sind für M3 vorgesehen.

## Auswertungen und Export

Nach dem Start **Auswertungen** öffnen. Voreingestellt ist der Monat des zuletzt gewählten Arbeitstags. Das Bezugsdatum bestimmt den Tag, die Woche von Montag bis Sonntag, den Kalendermonat oder das Kalenderjahr. Bei „Freier Zeitraum“ zählen beide Grenztage mit. Die Auswahl umfasst gespeicherte Zeiten, auch von archivierten Personen. Eine Person anklicken oder mit Enter öffnen, um die einzelnen Tage zu sehen.

**CSV exportieren** und **Excel exportieren** schreiben jeweils alle Buchungen der Auswahl, auch bei eingeklappten Details. Jede Zeile enthält einen Arbeitstag einer Person. Die Spalte „Netto (Min.)“ eignet sich zum Summieren. CSV verwendet UTF-8 mit BOM und Semikolon. Namen mit möglichem Formelanfang erhalten in CSV ein schützendes Apostroph. XLSX enthält zusätzlich die numerische Zeitdauer im Format [h]:mm.

Die Dateien liegen im Unterordner Stundenbuch des Downloadordners. Fehlt die Betriebssystemzuordnung, dient der Unterordner Exporte im App-Datenverzeichnis als Ziel. Die App zeigt den vollständigen Pfad an. Weitere Exporte erhalten bei Bedarf eine laufende Nummer. Ändert sich die Auswahl in der Datenbank, die Auswertung vor dem Export neu laden.

## Prüfen

```sh
npm run format
npm run lint
npm run check
npm test
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path src-tauri/Cargo.toml
cargo build --locked --manifest-path src-tauri/Cargo.toml
npm run ui
python3 tests/native.py
OPENSPEC_TELEMETRY=0 openspec validate --all --strict
```

Der Browserlauf benötigt Chromium (Pfad über CHROMIUM einstellbar) und simuliert IPC. Der native Test benötigt Linux mit grafischer Sitzung, Python 3 und WebKitWebDriver. Er öffnet zwei Instanzen nacheinander mit temporärem Datenordner. Nur der lokale Treiber benötigt eine Loopback-Verbindung. OpenSpec 2.4.1 dient der Entwicklung.

[Steckbrief](openspec/projektsteckbrief-stundenbuch.md) · [Änderungen](openspec/CHANGELOG.md) · [Screenshots](docs/evidence/)
