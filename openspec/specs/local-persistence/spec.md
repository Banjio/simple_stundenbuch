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

### Requirement: F11 Datensicherung
Die App SHALL alle gespeicherten Personen, Zeiten, Korrekturen und die Vorlage konsistent in eine wählbare lokale Datei sichern und erst nach ausdrücklicher Bestätigung atomar wiederherstellen.
#### Scenario: Rückkehr zum gesicherten Stand
- **WHEN** eine gültige Sicherung bestätigt und die App erneut geöffnet wird
- **THEN** entspricht der Bestand der Sicherung und der vorherige Stand ist separat gesichert
#### Scenario: Schutz
- **WHEN** abgebrochen wird, die Prüfsumme oder Struktur ungültig ist oder Schreiben scheitert
- **THEN** bleibt der aktuelle Bestand unverändert und die App meldet keinen Erfolg

### Requirement: F11a Sicherung mit Adresse
Die App SHALL optionale Adressen sichern und alte Sicherungen weiter einlesen.
#### Scenario: Wiederherstellung
- **WHEN** eine Sicherung vor oder nach der Erweiterung geladen wird
- **THEN** entsprechen die Adressen dem gesicherten Stand und bei alten Sicherungen sind sie leer.
