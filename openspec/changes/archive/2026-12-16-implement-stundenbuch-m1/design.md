## Context

M1 ersetzt eine Tagesliste für eine einzelne erfassende Person. [Ansichtsentwurf](ansichten.svg) mit synthetischen Beispielen. Das Layout zeigt zwei getrennte Zustände derselben Anwendung.

## Goals / Non-Goals

Direkte Eingabe ohne Zeilendialog, eine explizite Tagestransaktion, lokale Wiederaufnahme nach Neustart. Keine Hintergrundspeicherung, Synchronisation oder Auswertung über mehrere Tage.

## Decisions

### Bedienung

Start in der Stundenerfassung. Ohne Personal führt „Ersten Mitarbeiter anlegen“ zum Formular. Nach dem Anlegen kehrt die Person zum gewählten Tag zurück. In der Verwaltung bleiben weitere Neuanlagen direkt erreichbar. Vor- und Nachname sind Pflichtfelder, äußere Leerzeichen werden entfernt. Gleiche Namen sind erlaubt und erhalten zur Unterscheidung ihre ID. Archivieren erfordert eine Bestätigung mit Hinweis auf den Erhalt der Stunden.

Datum über Pfeile, Kalender oder „Heute“. Tab folgt Beginn → Ende → Pause → nächste Person. Auf schmalen Geräten stehen Name und Netto über den drei beschrifteten Feldern. Die Fußzeile bleibt erreichbar, reservierter Platz schützt die letzte Zeile. Fokus sichtbar, Fehler mit Feld verknüpft, Status über Live-Region. Beim Wechsel von Datum oder Ansicht und beim Schließen mit Änderungen stehen Speichern, Verwerfen und Abbrechen zur Wahl. Erst nach Commit oder explizitem Verwerfen wechseln.

Laden sperrt die Eingabe, nur die jüngste Anfrage darf Daten einsetzen. Ladefehler zeigen Datum und „Erneut versuchen“. Fehlerhafte Zeilen zeigen einen Strich und einen konkreten Grund. Die Summe heißt dann „Zwischensumme gültiger Zeilen“. Kein Speichern bei Fehlern, ohne Änderungen oder während einer Anfrage. Nach einem Schreibfehler bleibt der Entwurf mit Wiederholungsoption erhalten.

### Vertrag und Speicherung

Svelte mit strengem TypeScript hält geladene Werte und Entwurf getrennt. Vite bündelt lokale Ressourcen. Tauri 2 stellt ausschließlich typisierte Fachbefehle bereit. Keine Shell-, SQL- oder externen Netzwerkrechte. Rust prüft jede Anfrage. Fehlercodes invalid, conflict und storage werden mit optionaler Personen-ID und Feld auf deutsche Hinweise abgebildet. Keine Rohdaten in Logs.

- list_employees() → Employee[] und put_employee({id?, firstName, lastName, active, revision?}) → Employee. Neue Personen starten aktiv. IDs als dezimale Strings über IPC, Revision als Ganzzahl.
- load_day({date}) → Day mit ISO-Datum, aktiven Personen plus historischen Treffern, optionalem Eintrag je Person, Netto und Gesamtsumme in Minuten.
- save_day({date, changes}) → Day. Jede Änderung enthält employeeId, start und end als HH:MM, breakMinutes als Ganzzahl und expectedRevision (null bei Neuanlage). Doppelte IDs ablehnen. Rust liest die kanonische Tagesliste in derselben Transaktion und antwortet erst nach erfolgreichem Commit.

SQLx-Pool mit Fremdschlüsseln je Verbindung, begrenzter Wartezeit und gebundenen Parametern. Migration 0001 in app_data_dir()/stundenbuch.sqlite3. employees und time_entries gemäß Steckbrief §5.2, jeweils INTEGER PRIMARY KEY, zusätzliche revision ab 1, UTC-Zeitstempel. Pflichtfelder NOT NULL, Namen getrimmt nicht leer, active in (0,1). ISO-Datum kalendergültig in Rust, in SQLite Formatprüfung. Uhrzeiten intern als Minuten 0…1439 mit Ende > Beginn, Pause ganzzahlig zwischen 0 und Differenz. UNIQUE(employee_id, work_date), Fremdschlüssel ON DELETE RESTRICT und Index auf work_date. Netto wird abgeleitet.

Insert nur für aktive IDs. Updates mit passender Revision erhöhen diese um eins. Bei Konflikt gesamte Transaktion zurückrollen, Entwurf erhalten und Neuladen nach Bestätigung erlauben. Keine automatische Löschung oder Neuerstellung bei Migrationsfehlern.

## Risks / Trade-offs

Lokale Uhrzeitdifferenz ignoriert Zeitumstellungen bewusst, da keine UTC-Zeitpunkte erfasst werden. Gleiche Uhrzeiten sind mehrdeutig und ungültig. Eine Pause über die volle positive Dauer ergibt explizit null. Eine fehlende Pause bei vollständigem Intervall bedeutet null Minuten. Nur gespeicherte Daten überleben einen Absturz.

## Migration Plan

Erstinstallation in leerer Datenbank. Migration transaktional ausführen, bei Fehler abbrechen und Wiederholung anbieten. Kein Downgrade durch Löschen. Keine Vorgängerversion vorhanden. Sicherung und Wiederherstellung folgen in M3.
