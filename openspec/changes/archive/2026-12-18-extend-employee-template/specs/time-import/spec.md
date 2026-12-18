## MODIFIED Requirements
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
