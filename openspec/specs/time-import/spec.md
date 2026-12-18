# time-import Specification

## Purpose

Lokale Stundenlisten vor der Übernahme prüfen, Konflikte sichtbar machen und bestätigte Buchungen gemeinsam speichern.

## Requirements

### Requirement: F16a Vorlage und Prüfung
Die App SHALL direkt aus der Stundenerfassung eine leere lokale CSV-Vorlage mit Tag, Nachname, Vorname, Adresse, Beginn, Ende, Pause in Minuten und Mitarbeiter-ID speichern, Formate erklären und vor jedem Import alle Eingaben nach den Regeln der Tageserfassung prüfen.

#### Scenario: Datei auswählen
- **WHEN** eine ausgefüllte Vorlage gewählt wird
- **THEN** zeigt die App vor dem Schreiben die Anzahl neuer, identischer und abweichender Buchungen für die Zuordnung nach ID und Tag.

#### Scenario: Ungültige Datei
- **WHEN** Format, Datum, Zeit, Pause oder ID ungültig sind, ein Schlüssel doppelt vorkommt oder eine archivierte Person eine neue Buchung erhalten soll
- **THEN** wird der Import mit einem verständlichen Hinweis abgelehnt und die Datenbank bleibt unverändert.

#### Scenario: Personenzuordnung
- **WHEN** die bisherige Vorlage oder eine neue mit optionalen Personenangaben importiert wird
- **THEN** gilt weiterhin ID und Arbeitstag als Schlüssel. Ausgefüllte Namen und Adressen müssen zum Bestand passen. Abweichungen verhindern den Import mit Zeilenhinweis. Stammdaten bleiben unverändert.

### Requirement: F16b Konflikte entscheiden
Die App SHALL alle Konflikte mit CSV-Zeilennummer, Mitarbeiter, Datum und gespeicherten sowie eingelesenen Werten nebeneinander zeigen und eine gemeinsame Entscheidung verlangen.

#### Scenario: Gemischte Liste
- **WHEN** eine neue, eine identische und eine abweichende Buchung vorliegen
- **THEN** erscheint nur die abweichende im Vergleich. Überschreiben erfasst die neue und protokolliert die Korrektur, Ignorieren erfasst ausschließlich die neue und Abbrechen verwirft alles.

#### Scenario: Ohne Konflikte
- **WHEN** der Nutzer die konfliktfreie Vorschau bestätigt
- **THEN** werden nur neue Buchungen gespeichert und identische bleiben unverändert.

### Requirement: F16c Sichere Übernahme
Rust SHALL den bestätigten Stand in einer Transaktion erneut prüfen und atomar speichern.

#### Scenario: Zwischenzeitliche Änderung
- **WHEN** sich betroffene Daten seit der Vorschau geändert haben
- **THEN** erfolgt keine Übernahme ohne erneute Prüfung und Entscheidung über die aktualisierte Vorschau.

#### Scenario: Schreibfehler
- **WHEN** eine Teiloperation scheitert
- **THEN** bleiben alle Buchungen und der Korrekturverlauf unverändert und die App meldet den Fehler.
