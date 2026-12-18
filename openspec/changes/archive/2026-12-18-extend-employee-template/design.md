## Decisions
Der Download bleibt auch ohne Personen möglich und enthält nur die Kopfzeile, um keine Adressen zu verbreiten. Semikolon, UTF-8 und bisherige Grenzen bleiben. CSV-Quoting für Semikolon und Anführungszeichen. Neue Spalten sind eine Zuordnungshilfe, keine Stammdatenpflege. ID bleibt wegen Namensgleichheit am Ende. Download darf Arbeitsentwürfe nicht verwerfen.
## Migration und Risiken
Migration 0003 ergänzt nullable TEXT, maximal 250 Zeichen, keine Steuerzeichen. Sicherung v2 speichert Adressen nach ID, v1 wird mit leeren Adressen eingelesen. Für Rückkehr zur vorherigen Version vorher Sicherung mit alter App anlegen. Keine Adressen in Auswertungen. Lokale Sicherungen sind unverschlüsselt.
