## Why

M4 (F16) soll die Übernahme lokaler Stundenlisten ermöglichen, ohne dabei unbemerkt ältere Buchungen zu verändern.

## What Changes

- Vorlage, sichtbare Mitarbeiter-IDs, Dateiprüfung, Vorschau, Konfliktentscheidung und atomarer Import.
- Der verbindliche Umfang endet bei F16. Die laut Roadmap optionalen Sprachfunktionen bleiben zurückgestellt. Keine Mikrofonrechte, Sprachmodelle oder neuen Dienste.

## Capabilities

### New Capabilities
- `time-import` für F16.

### Modified Capabilities

Keine. F01, F04, F05 und F12 gelten weiterhin.

## Impact

Svelte-Tagesansicht, Tauri-Dateidialoge und Rust mit bestehender SQLite-Datenbank. Keine Migration oder neuen Abhängigkeiten.
