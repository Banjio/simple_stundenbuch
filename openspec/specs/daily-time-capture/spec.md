# daily-time-capture Specification

## Purpose

Arbeitszeiten eines Tages direkt erfassen, prüfen und auch nachträglich korrigieren.

## Requirements

### Requirement: F02 Tageswahl
Das System SHALL heute lokal starten und nur den gewählten Tag anzeigen.

#### Scenario: Schneller Wechsel
- **WHEN** eine ältere Antwort nach der zuletzt gewählten eintrifft
- **THEN** bleibt das zuletzt gewählte Datum mit seinen Daten sichtbar.

### Requirement: F03 Leere Zeilen
Das System SHALL neue leere Zeilen überspringen und bestehende schützen.

#### Scenario: Leeren
- **WHEN** ein gespeicherter Eintrag geleert wird
- **THEN** verhindert ein Hinweis das Speichern ohne Löschung.

### Requirement: F03 F04 Q03 Zeitprüfung
Das System SHALL vollständige HH:MM-Intervalle desselben Tages und nichtnegative ganze Pausen bis zur Bruttodauer verlangen.

#### Scenario: Fehlerhafte Eingabe
- **WHEN** Zeit fehlt, ungültig ist, Ende nicht später liegt oder die Pause außerhalb der Grenzen liegt
- **THEN** erscheint ein Feldfehler und die Zeile zählt nicht zur Vorschau.

### Requirement: F04 Q03 Minutensumme
Das System SHALL Einzelwerte und Tageswert sofort als lokale Uhrzeitdifferenz ohne Zeitumstellungskorrektur anzeigen.

#### Scenario: Zwei Intervalle
- **WHEN** 07:00–16:00 mit 60 Minuten und 09:00–10:00 mit 60 Minuten vorliegen
- **THEN** erscheinen 8:00 und 0:00 sowie insgesamt 8:00.

### Requirement: F05 Q04 Entwurf
Das System SHALL ungespeicherte Eingaben bei Navigation schützen und mit Tastatur sowie schmalem Bildschirm bedienbar bleiben.

#### Scenario: Abbrechen
- **WHEN** ein Datumswechsel mit Änderungen abgebrochen wird
- **THEN** bleiben Eingaben, Tag und Änderungshinweis sichtbar.

### Requirement: F06 Historie
Das System SHALL bestehende Einträge auch nach Archivierung korrigierbar halten.

#### Scenario: Vergangener Tag
- **WHEN** ein historisches Ende geändert, gespeichert und erneut geladen wird
- **THEN** erscheint genau ein korrigierter Eintrag mit aktualisierter Summe.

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
