## ADDED Requirements
### Requirement: F11 Datensicherung
Die App SHALL alle gespeicherten Personen, Zeiten, Korrekturen und die Vorlage konsistent in eine wählbare lokale Datei sichern und erst nach ausdrücklicher Bestätigung atomar wiederherstellen.
#### Scenario: Rückkehr zum gesicherten Stand
- **WHEN** eine gültige Sicherung bestätigt und die App erneut geöffnet wird
- **THEN** entspricht der Bestand der Sicherung und der vorherige Stand ist separat gesichert
#### Scenario: Schutz
- **WHEN** abgebrochen wird, die Prüfsumme oder Struktur ungültig ist oder Schreiben scheitert
- **THEN** bleibt der aktuelle Bestand unverändert und die App meldet keinen Erfolg
