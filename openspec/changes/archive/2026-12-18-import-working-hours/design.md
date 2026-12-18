## Context
Eine lokale Verwaltung pro Gerät. F16 ergänzt die Tagesansicht und übernimmt deren Entwurfsschutz. Die Mitarbeiterverwaltung zeigt jede ID.

## Decisions
- Vorlage als UTF-8 mit BOM, Semikolon und fester Kopfzeile. Eine physische Zeile je Buchung, einfache Anführungszeichenpaare aus doppelten Anführungszeichen um Felder erlaubt. Keine Freitextfelder. Leerzeilen zählen für die Nummerierung. Grenzen 4 MiB und 10 000 Buchungen für berechenbaren Aufwand. Fehler mit Zeile, Abbruch beim ersten Fehler.
- Rust hält genau eine validierte Auswahl im Arbeitsspeicher mit fortlaufender Kennung. IPC übermittelt zur Bestätigung nur Kennung und Entscheidung. Keine erneute Dateiauswertung nach der Vorschau und keine frei eingegebenen Dateipfade. Abbruch verwirft Auswahl.
- Abgleich in Lesetransaktion, bei Bestätigung erneut unter SQLite-Schreibsperre. Vergleich von Person, Status, Zeiten und Revision. Bei Änderung erneute Vorschau, bei Fehler Rollback. Gemeinsame Schreiblogik mit Tageserfassung und bestehendem Korrekturtrigger.
- Native Dateiauswahl wie bei Sicherungen. Neue Vorlage ohne Überschreiben. Fokus auf Vorschau und Fehler, Abbruch auch per Escape. Nach Erfolg Tag neu laden.
## Risks / Migration
IDs gelten lokal. Vor Import aus fremden Listen Zuordnung prüfen. Keine Migration, Rückkehr zur vorherigen Version möglich. Für Rücknahme bestätigter Änderungen vorher Sicherung erstellen. Zuerst Linux, anschließend Meilensteintests auf Windows und Android laut AGENTS.md.

Fokus nach Abbruch explizit auf die Import-Schaltfläche zurücksetzen. Der Browser verliert ihn nach der Entwurfsabfrage (Playwright).
