## ADDED Requirements

### Requirement: F01 Neuanlage und Wiederholung
Das System SHALL gültige Namen aus Tagesliste und Verwaltung dauerhaft übernehmen und bei einem Schreibfehler das ausgefüllte Formular erhalten.

#### Scenario: Weitere Person
- **WHEN** nach einer ersten Neuanlage in der Verwaltung eine zweite Person mit Umlaut gespeichert wird
- **THEN** erscheinen beide nach Neustart in der Tagesliste

#### Scenario: Schreibsperre
- **WHEN** eine andere Verbindung den Schreibzugriff blockiert
- **THEN** wird die Sperre angezeigt und nach ihrer Aufhebung kann die Eingabe ohne Duplikat erneut gespeichert werden
