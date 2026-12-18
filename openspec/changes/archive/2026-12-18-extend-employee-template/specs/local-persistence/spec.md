## ADDED Requirements
### Requirement: F11a Sicherung mit Adresse
Die App SHALL optionale Adressen sichern und alte Sicherungen weiter einlesen.
#### Scenario: Wiederherstellung
- **WHEN** eine Sicherung vor oder nach der Erweiterung geladen wird
- **THEN** entsprechen die Adressen dem gesicherten Stand und bei alten Sicherungen sind sie leer.
