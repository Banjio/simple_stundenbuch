# local-persistence Specification

## Purpose

Tagesänderungen lokal als Einheit speichern und nach einem Neustart ohne Netzwerk bereitstellen.

## Requirements

### Requirement: F05 Q02 Tagestransaktion
Das System SHALL alle Änderungen gemeinsam sichern und Erfolg erst nach Commit melden.

#### Scenario: Konflikt
- **WHEN** die zweite Zeile eine veraltete Revision hat
- **THEN** bleibt auch die erste unverändert und der Entwurf zur Korrektur verfügbar.

### Requirement: F07 Q05 Offline-Neustart
Das System SHALL lokale SQLite-Daten ohne Netzwerk dauerhaft verfügbar machen.

#### Scenario: Neustart
- **WHEN** nach dem Speichern die native App offline geschlossen und erneut gestartet wird
- **THEN** stimmen Personen, Zeiten und Summen mit dem gespeicherten Tag überein.
