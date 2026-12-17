# time-reports Specification

## Purpose

Gespeicherte Arbeitszeiten für Kalenderperioden und freie Zeiträume je Person und insgesamt prüfen und die ausgewählten Buchungen lokal als CSV oder Excel-Datei ausgeben.

## Requirements

### Requirement: F08 Kalender und freie Auswahl
Die Auswertung SHALL den Tag, Montag bis Sonntag, Kalendermonat, Kalenderjahr oder einen freien Zeitraum inklusive beider Grenzen aus lokalen Arbeitstagen bilden.

#### Scenario: Jahreswechsel
- **WHEN** die Woche des 01.01.2025 gewählt wird
- **THEN** zählen Einträge vom 30.12.2024 bis 05.01.2025 einschließlich, keine Nachbartage

#### Scenario: Freies Intervall
- **WHEN** das Enddatum vor dem Anfang liegt oder ein Datum fehlt
- **THEN** erscheint ein Hinweis und kein veralteter Export ist möglich

### Requirement: F09 Stunden und Personal
Das System SHALL gespeicherte Nettominuten je ID und insgesamt mit Tagesdetails für alle oder eine Person einschließlich archivierter Personen ausgeben.

#### Scenario: Archiv und Namensgleichheit
- **WHEN** gleichnamige Personen mit unterschiedlichen IDs Einträge haben und eine archiviert ist
- **THEN** bleiben beide getrennt auswählbar und die Summe enthält nur die ausgewählten Einträge

#### Scenario: Keine Buchung
- **WHEN** kein Eintrag passt
- **THEN** ist der Leerzustand vom gespeicherten Nullwert unterscheidbar und der Export deaktiviert

### Requirement: F10 Lokaler Export
Das System SHALL CSV und XLSX ausschließlich für die sichtbare Auswahl lokal ohne Überschreiben erzeugen.

#### Scenario: Übereinstimmung
- **WHEN** eine gefilterte Auswahl exportiert wird
- **THEN** entsprechen die Buchungen und Nettominuten der Anzeige und der Speicherort wird angezeigt

#### Scenario: Veraltete oder fehlgeschlagene Ausgabe
- **WHEN** sich Daten geändert haben oder das Schreiben scheitert
- **THEN** erscheint ein Fehler mit Möglichkeit zum Neuladen oder Wiederholen ohne falschen Erfolg

#### Scenario: Zielwahl
- **WHEN** CSV oder Excel angefordert wird
- **THEN** öffnet sich ein modaler nativer Speicherdialog mit änderbarem Dateinamen und Ordner und erst nach Bestätigung wird geschrieben

#### Scenario: Abbruch
- **WHEN** der Dialog abgebrochen wird
- **THEN** entsteht keine Datei und keine Erfolgsmeldung
