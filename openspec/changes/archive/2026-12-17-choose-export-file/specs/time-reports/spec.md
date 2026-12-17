## MODIFIED Requirements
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
