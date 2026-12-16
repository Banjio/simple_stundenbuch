# Prüfnachweis vom 16.12.2026

## Erster Versuch (überholt)

OpenSpec 2.4.1 mit OPENSPEC_TELEMETRY=0. Bestehende Projektintegration vorhanden. Der frühere Hinweis in docs/setup-blocker.md zur fehlenden Integration und zum fehlenden Steckbrief ist überholt.

- PASS Planung. openspec list, openspec list --specs, openspec new change implement-stundenbuch-m1, openspec status --change implement-stundenbuch-m1 (4/4 Artefakte), openspec validate implement-stundenbuch-m1 --strict. Die Aufgaben ordnen F01–F07 und Q01–Q06 ihren Prüffällen zu.
- Sichtprüfung des statischen SVG mit rsvg-convert bei 760 px Breite. Beispielsummen 8 + 6 + 4 = 18. Kein Nachweis einer laufenden UI.
- BLOCKED Aufgabe 1.1. Node 26.15.0, Cargo 1.87.0, WebKitGTK 2.54.5 vorhanden. npm view svelte version --offline meldet ENOTCACHED, cargo info tauri --offline findet kein Paket. Lokale Suche ohne passende Quellen. npm view svelte version und cargo search tauri scheitern an DNS, ebenso Abrufe von registry.npmjs.org und index.crates.io.
- NOT RUN Q01–Q05 und Build/Archivierung aus Q06. Keine Implementierung oder Freigabe. Gemäß build-local-app bei fehlender zwingender Voraussetzung aktiv belassen.

Fortsetzung bei Aufgabe 1.1 in einer Umgebung mit npm- und Cargo-Registry-Zugriff oder vollständigen lokalen Abhängigkeiten. Zuerst Versionskompatibilität und Auflösung prüfen, dann native und gerenderte Tests gemäß tasks.md. Netzwerk wird nur zur Beschaffung der Entwicklungsabhängigkeiten gebraucht.

## Abschlussprüfung auf Linux x86_64

Paketabruf über freigegebene Befehle erfolgreich. npm install meldete 0 bekannte Schwachstellen und eine Warnung zum Wartungsende von ESLint 9. Kein Rust-Advisory-Scan. Reproduktionsbefehle und Versionen in README.md im Projektstamm.

| Kriterien / Aufgaben | Nachweis | Ergebnis |
| --- | --- | --- |
| Q01, 1.1, 4.2 | npm run format, lint, check und build, cargo fmt --check, clippy --all-targets mit -D warnings, cargo test, cargo build mit Lockfile | PASS, Svelte ohne Warnungen |
| F01, F05–F07, Q02, 2.1 / 2.3 | src-tauri/src/storage/tests.rs lifecycle, echte temporäre SQLite-Datei, Migration, Umbenennung, Fremdschlüssel, doppelter Insert, Konflikt der zweiten Zeile, Rollback, Archivkorrektur, Reopen | PASS |
| F02–F04, Q03, 2.2 | src-tauri/src/domain.rs boundaries und npm test (tests/book.test.ts), alle 1440 Minuten, ungültige Formate, Schaltjahr, lokale Kalendertage, Pausengrenzen und Summen | PASS |
| F01–F06, Q04, 2.3 / 2.4 / 4.1 | npm run ui, tests/ui.mjs mit simuliertem IPC, Ladefehler, Pflichtfelder, Tab-Fokus, Datumswechsel und Abbruch, verspätete Antwort, Schreibfehler und Doppelklick, Korrektur nach Archivierung. Sichtprüfung docs/evidence/ bei 360/768/1280 px | PASS, keine Konsolenfehler oder externen Requests |
| F07, Q05, 2.5 | python3 tests/native.py, zwei native Starts mit temporärem XDG-Profil und gesperrtem externen HTTP(S)-Proxy, lokaler WebKitWebDriver. Echte IPC, Test Muster 07:00–16:00 abzüglich 60 ergibt 8:00. SQLite nach beiden Läufen auf genau (420,960,60) geprüft | PASS. Kein vollständiges Abschalten der Netzwerkhardware |
| Q06, 3.1 | OpenSpec 2.4.1, validate implement-stundenbuch-m1 --strict, Abgleich mit Aufgaben und Szenarien, Archiv und Endprüfung siehe CHANGELOG.md | Planung und Build PASS |

Windows-Installer und native Mobiltests sind für M1 nicht gefordert. Keine vorherige Datenbankversion für ein Upgrade vorhanden.
