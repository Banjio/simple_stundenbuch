# employee-management Specification

## Purpose

Mitarbeiter eindeutig zuordnen und historische Zeiteinträge bei der Archivierung erhalten.

## Requirements

### Requirement: F01 Stammdaten
Das System SHALL Namen unter stabiler ID verwalten und Archivierung ohne Löschung ermöglichen.

#### Scenario: Person bearbeiten
- **WHEN** eine angelegte Person umbenannt und anschließend archiviert wird
- **THEN** bleiben ID und historische Zeiten erhalten, neue Tage bieten sie nicht an.

### Requirement: F01 Pflichtfelder
Das System SHALL leere Namen ablehnen.

#### Scenario: Nur Leerzeichen
- **WHEN** ein Nachname nur Leerzeichen enthält
- **THEN** bleibt das Formular mit Feldhinweis geöffnet und die Datenbank unverändert.

### Requirement: F01 Neuanlage und Wiederholung
Das System SHALL gültige Namen aus Tagesliste und Verwaltung dauerhaft übernehmen und bei einem Schreibfehler das ausgefüllte Formular erhalten.

#### Scenario: Weitere Person
- **WHEN** nach einer ersten Neuanlage in der Verwaltung eine zweite Person mit Umlaut gespeichert wird
- **THEN** erscheinen beide nach Neustart in der Tagesliste

#### Scenario: Schreibsperre
- **WHEN** eine andere Verbindung den Schreibzugriff blockiert
- **THEN** wird die Sperre angezeigt und nach ihrer Aufhebung kann die Eingabe ohne Duplikat erneut gespeichert werden
