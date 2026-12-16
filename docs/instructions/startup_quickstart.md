# Stundenbuch unter Linux starten und Daten auslesen

## App neu starten

Speichere offene Änderungen und schließe das App-Fenster. Starte die bereits gebaute App im Terminal mit diesem Befehl.

```bash
~/ws/stundenbuch_proto/src-tauri/target/debug/stundenbuch
```

Wenn du den Quellcode geändert hast, baue und starte die App stattdessen aus dem Projektordner.

```bash
cd ~/ws/stundenbuch_proto
npm start
```

Beide Varianten verwenden dieselbe lokale Datenbank. Gespeicherte Einträge bleiben beim Neustart erhalten.

## Datenbank öffnen

Die App kann während des Auslesens geöffnet bleiben. Öffne ein zweites Terminal und starte SQLite im Lesemodus.

```bash
sqlite3 -readonly ~/.local/share/de.stundenbuch.desktop/stundenbuch.sqlite3
```

Mit `-readonly` kannst du die gespeicherten Daten ansehen, ohne sie versehentlich zu ändern. Gib die folgenden Befehle in der SQLite-Konsole ein. Sie aktivieren Spaltenüberschriften, richten die Ausgabe aus und listen die Tabellen auf.

```text
.headers on
.mode column
.tables
```

| Tabelle | Inhalt |
| --- | --- |
| `employees` | Aktive und archivierte Mitarbeiter |
| `time_entries` | Gespeicherte Arbeitszeiten |
| `_sqlx_migrations` | Bereits angewendete Änderungen am Datenbankschema |

## Mitarbeiter anzeigen

```sql
SELECT id, first_name, last_name, active
FROM employees;
```

Bei `active` bedeutet `1` aktiv und `0` archiviert. Für alle Spalten einschließlich der Zeitstempel verwende diese Abfrage.

```sql
SELECT * FROM employees;
```

## Arbeitszeiten anzeigen

```sql
SELECT * FROM time_entries;
```

Beginn und Ende sind als Minuten seit Mitternacht gespeichert. Der Wert `420` entspricht also 07:00 Uhr. Die folgende Abfrage zeigt die Namen, formatiert die Uhrzeiten und zieht die Pause von der Arbeitsdauer ab.

```sql
SELECT
    t.work_date AS Datum,
    e.first_name || ' ' || e.last_name AS Name,
    printf('%02d:%02d', t.start_time / 60, t.start_time % 60) AS Beginn,
    printf('%02d:%02d', t.end_time / 60, t.end_time % 60) AS Ende,
    t.break_minutes AS Pause_min,
    printf('%d:%02d',
        (t.end_time - t.start_time - t.break_minutes) / 60,
        (t.end_time - t.start_time - t.break_minutes) % 60
    ) AS Netto
FROM time_entries t
JOIN employees e ON e.id = t.employee_id
ORDER BY t.work_date DESC, e.last_name;
```

Beispiel mit Testdaten

```text
Datum       Name         Beginn  Ende   Pause_min  Netto
----------  -----------  ------  -----  ---------  -----
2026-12-16  Lisa Muster  07:00   16:00  60         8:00
```

Um eine neue Eingabe zu prüfen, klicke in der App auf **Alle Stunden speichern** und führe die Abfrage nach der Speicherbestätigung erneut aus.

## Tabellenstruktur prüfen und SQLite verlassen

SQL-Abfragen enden mit einem Semikolon. Die folgenden SQLite-Befehle mit führendem Punkt gibst du jeweils ohne Semikolon ein.

| Befehl | Funktion |
| --- | --- |
| `.tables` | Alle Tabellen auflisten |
| `.schema employees` | Aufbau der Mitarbeitertabelle anzeigen |
| `.schema time_entries` | Aufbau der Arbeitszeittabelle anzeigen |
| `.schema` | Gesamtes Datenbankschema anzeigen |
| `.quit` | SQLite verlassen und zum Terminal zurückkehren |
