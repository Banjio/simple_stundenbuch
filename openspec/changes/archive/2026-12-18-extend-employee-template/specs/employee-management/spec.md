## ADDED Requirements
### Requirement: F01a Mitarbeiteradresse
Die App SHALL eine optionale einzeilige Adresse erfassen, anzeigen, bearbeiten und löschen lassen sowie bei Archivierung erhalten.
#### Scenario: Leere Adresse
- **WHEN** eine Adresse fehlt, entfernt wird oder ein bestehender Datensatz migriert wird
- **THEN** bleibt die Person gültig und die Adresse ist NULL.
#### Scenario: Adresse speichern
- **WHEN** eine gültige Adresse gespeichert wird
- **THEN** erscheint sie nach Neustart in der Verwaltung und beim Bearbeiten.
