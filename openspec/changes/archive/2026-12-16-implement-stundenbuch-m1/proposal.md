## Why

Ein Arbeitgeber soll die Tagesliste direkt prüfen und gemeinsam sichern können. Korrekturen dürfen weder doppelte Zeiten noch verlorene Entwürfe erzeugen.

## What Changes

- M1 gemäß [Projektsteckbrief](../../projektsteckbrief-stundenbuch.md), Abschnitte 5 und 8, F01–F07 und Q01–Q06.
- Zwei deutsche Ansichten für die lokale Einzelplatznutzung. Auswertungen, Export, Backups, Pakete und Sprache bleiben M2–M4 vorbehalten.

## Capabilities

### New Capabilities

- `employee-management` – Stammdaten und Archivierung.
- `daily-time-capture` – Tageswahl, Eingabe, Vorschau und Korrektur.
- `local-persistence` – Transaktionsgrenzen und Neustart.

### Modified Capabilities

Keine bestehenden Specs.

## Impact

Neue Desktop-App mit Svelte, TypeScript, Vite, Tauri 2, Rust, SQLx und SQLite. Keine Übernahme bestehender Excel-Daten. Windows als erstes Produktziel, Linux als mögliches natives M1-Prüfziel.
