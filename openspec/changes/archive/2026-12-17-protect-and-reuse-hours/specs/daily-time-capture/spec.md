## ADDED Requirements
### Requirement: F12 Korrekturverlauf
Die App SHALL echte Zeitänderungen zusammen mit dem Speichervorgang protokollieren und pro Arbeitstag mit Person, Zeitpunkt, vorherigen und neuen Werten anzeigen.
#### Scenario: Korrektur und Konflikt
- **WHEN** eine Änderung gespeichert wird und eine weitere Transaktion scheitert
- **THEN** ist nach Neustart nur die erfolgreiche Änderung im Verlauf, auch nach Archivierung

### Requirement: F13 Zeiten übernehmen
Die App SHALL eine validierte globale Standardzeit lokal speichern und diese oder die gespeicherten Zeiten des vorherigen Kalendertags als Entwurf für aktive Personen anbieten.
#### Scenario: Schutz vor Überschreiben
- **WHEN** eine Vorlage auf einen teilweise ausgefüllten Tag angewendet wird
- **THEN** bleiben vorhandene Zeiten und Entwürfe erhalten und nur komplett leere Zeilen mit passender Quelle werden zur Prüfung gefüllt
