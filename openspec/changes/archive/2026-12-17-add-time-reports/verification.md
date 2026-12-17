# M2 – Prüfung vom 17.12.2026

Linux x86_64, Cargo 1.87, Node 26.15, OpenSpec 2.4.1 mit OPENSPEC_TELEMETRY=0. Start und Reproduktion siehe README.md. Testdaten ausschließlich synthetisch.

| Aufgabe | Nachweis | Ergebnis |
| --- | --- | --- |
| 1.1 F08 | reports::tests::boundaries, Kalenderjahr, Wochenwechsel, Schaltmonat, ungültige und vertauschte Grenzen | PASS |
| 1.2 F09 | reports::tests::history mit temporärer SQLite-Datei, gleichnamigen Personen, Archiv, gespeicherter Null, Nachbartagen, Korrektur und veralteter Auswahl | PASS |
| 1.3 F10 | export::tests::csv_roundtrip prüft Umlaute, Anführungszeichen, Trennzeichen, Formelschutz, Dateikollision und Schreibfehler. tests/native.py prüft beide Formate | PASS |
| 1.4 F08–F10 | npm run ui mit Chromium und simulierten Befehlen. Tastatur, Navigation, ungültige Auswahl, Archiv, leere Auswahl, verspätete Antwort, Ladefehler, Schreibfehler, Konflikt und Wiederholung. Sichtprüfung docs/evidence/auswertung-{360,768,1280}.png und zeitraum-fehler.png. Keine externen Anfragen | PASS |
| 1.5 Q01–Q06 | npm run check, lint, format, build, npm test, cargo fmt --check, cargo clippy --all-targets -- -D warnings, cargo test (5), cargo build, npm audit (0 Funde). Cargo-Build und Tests offline mit Lockfile | PASS |
| 1.5 F08–F10 Q05 | python3 tests/native.py, zwei native Starts mit echtem IPC, lokalen Testpfaden und externem HTTP(S)-Sperrproxy. Wochenwert 15:30 und nach Personenfilter 7:30. CSV und XLSX aus dem temporären Downloadordner gelesen. Einzelne Zeile vom 05.01.2025 mit 450 Minuten, Tagesbruchteil, Datum und Name geprüft. 06.01. ausgeschlossen. M1-Neuanlage, Schreibsperre, Wiederholung, Speicherung und Neustart bestanden | PASS |
| Q06 | openspec new change add-time-reports, instructions apply, validate add-time-reports --strict, validate --all --strict. Abschluss siehe CHANGELOG.md | PASS vor Archivierung |

Excel-Datei über ZIP und XML geprüft, keine interaktive Office-Sitzung. Kein cargo-audit installiert. Keine Datenbankmigration. Windows- und Mobilpakete bleiben M3 vorbehalten.
