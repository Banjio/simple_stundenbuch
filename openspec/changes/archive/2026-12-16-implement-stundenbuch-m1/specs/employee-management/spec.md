## ADDED Requirements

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
