# Projektsteckbrief – Stundenbuch

**Version:** 1.0  
**Stand:** 18. Dezember 2026<br>
**Aktueller Meilenstein:** M4 – CSV-Import und Mitarbeiteradresse (abgeschlossen)<br>
**Entwicklungsskill:** `build-local-app`  
**Status:** M1–M4 archiviert. M4 einschließlich Mitarbeiteradresse und erweiterter Vorlage auf Linux, Windows 11 in KVM und Android 16 im x86_64-Emulator geprüft (siehe [Changelog](CHANGELOG.md))

## 1. Projektziel

Entwicklung einer schlanken, vollständig lokalen Anwendung, mit der ein Arbeitgeber die täglichen Arbeitsstunden seiner Mitarbeiter zentral erfassen, speichern und nachträglich korrigieren kann.

Die Anwendung ist ein komfortabler Ersatz für eine Excel-Stundenliste, kein Personalmanagementsystem. Der zentrale Arbeitsablauf soll möglichst wenig Eingaben und Klicks erfordern. Auswertungen und ergänzende Komfortfunktionen werden erst in späteren Phasen umgesetzt.

## 2. Zielgruppe und Bedienablauf

- Ein Arbeitgeber bzw. Administrator erfasst die Arbeitszeiten aller Mitarbeiter.
- Mitarbeiter benötigen keine eigenen Konten, keine PIN und keine Stempeluhr.
- Die Oberfläche ist auf Deutsch und für Maus, Tastatur sowie spätere Touch-Bedienung ausgelegt.

**Primärer Workflow:**

1. Anwendung öffnen und Datum wählen (standardmäßig heute).
2. Arbeitsbeginn, Arbeitsende und Pausendauer für die jeweiligen Mitarbeiter eingeben.
3. Nettoarbeitszeit pro Person und Gesamtsumme des ausgewählten Tages prüfen.
4. Alle geänderten Einträge gemeinsam speichern.
5. Bei Bedarf einen vergangenen Tag öffnen und Einträge korrigieren.

## 3. Rahmenbedingungen und Technologie-Stack

| Bereich | Vorgabe |
| --- | --- |
| Entwicklungsprozess | **Verpflichtend: OpenSpec – Spec-Driven Development** |
| Coding Agent | Agentenagnostisch; z. B. Codex oder Claude Code, unter Verwendung des Skills `build-local-app` |
| Backend | Rust |
| Desktop-/Mobile-Framework | Tauri 2 |
| Frontend | Svelte, TypeScript (Strict Mode), Vite |
| Datenbank | SQLite, lokal pro Installation |
| Datenbankzugriff | SQLx, möglichst mit eingebundener SQLite-Bibliothek |
| Schnittstelle | Typisierte Tauri-IPC-Commands, kein HTTP-Server erforderlich |
| Architektur | Schlanker modularer Monolith |
| Build-Werkzeuge | Cargo und ein einheitlicher JavaScript-Paketmanager |
| Zielplattform | Linux, Windows x64 und Android in M3. iOS ist zurückgestellt |
| Ausgabeformat | Linux-Binary, Windows-EXE und Installer, Android-APK |
| Betrieb | Vollständig offline; keine Cloud, Telemetrie, externe Laufzeit-API oder separat installierter Datenbankdienst |

Der Stack ist die festgelegte Präferenz. Versionskompatibilität und Toolchains sind vor der Umsetzung zu überprüfen. Ein Frameworkwechsel darf nicht stillschweigend erfolgen; begründete technische Anpassungen werden in OpenSpec dokumentiert. OpenSpec ist ausschließlich ein Entwicklungswerkzeug und keine Laufzeitabhängigkeit der Anwendung.

## 4. Architektur

```text
Responsive Svelte-/TypeScript-Oberfläche
                 │
          Tauri 2 / typed IPC
                 │
           Rust-Anwendungslogik
        Validierung und Berechnung
                 │
              SQLite
       Lokale Datenbank pro Gerät
```

- Rust ist die maßgebliche Instanz für Geschäftslogik, Eingabevalidierung, Zeitberechnung und persistente Schreiboperationen.
- Das Frontend berechnet eine unmittelbare Vorschau; das Backend prüft vor der Speicherung verbindlich und liefert die kanonischen Ergebnisse zurück.
- SQLite wird im vorgesehenen App-Datenverzeichnis des Betriebssystems gespeichert und beim ersten Start durch versionierte Migrationen eingerichtet.
- Plattformabhängige Dateipfade und Funktionen werden gekapselt. UI und Kernlogik müssen unabhängig voneinander testbar sein.
- Keine automatische geräteübergreifende Synchronisation. PC und Handy besitzen im lokalen Betriebsmodell jeweils eigene Datenbestände.
- Personenbezogene Daten dürfen nicht in unnötige Logs, Telemetrie oder Testfixtures gelangen. Tests verwenden synthetische Daten.

## 5. Aktueller Funktionsumfang – M1

| ID | Funktion | Akzeptanzkriterium | Priorität |
| --- | --- | --- | --- |
| F01 | Mitarbeiter verwalten | Mitarbeiter können mit stabiler ID angelegt, bearbeitet und archiviert werden. Historische Arbeitszeiten bleiben erhalten. | Must |
| F02 | Datum auswählen | Der Arbeitgeber kann einen Tag auswählen und dessen vorhandene Einträge laden; heutiges Datum ist die Voreinstellung. | Must |
| F03 | Arbeitszeiten erfassen | Je Mitarbeiter lassen sich Arbeitsbeginn, Arbeitsende und Pausenminuten eingeben. Nicht ausgefüllte Zeilen erzeugen keine künstlichen Null-Einträge. | Must |
| F04 | Berechnung | Nettoarbeitszeit = Arbeitsende minus Arbeitsbeginn minus Pausendauer; Einzel- und Tagessumme aktualisieren sich bei Eingabe. | Must |
| F05 | Gemeinsam speichern | Alle geänderten gültigen Einträge eines Tages werden atomar gespeichert. Bei einem Fehler bleiben bisherige Daten sowie der Eingabeentwurf erhalten; verständliche Rückmeldung. | Must |
| F06 | Vergangene Tage korrigieren | Gespeicherte Einträge lassen sich wieder aufrufen und ohne Duplikate aktualisieren; auch vorhandene historische Einträge archivierter Mitarbeiter bleiben zugänglich. | Must |
| F07 | Persistenz | Nach Schließen und erneutem Start sind Mitarbeiter und gespeicherte Arbeitszeiten unverändert verfügbar. | Must |

### 5.1 Benutzeroberfläche

**Ansicht: Stundenerfassung (Startansicht)**

- Datumsauswahl und direkt bearbeitbare Mitarbeiterliste.
- Spalten: Mitarbeiter, Beginn, Ende, Pause (Minuten), Netto.
- Gesamte Nettoarbeitszeit des Tages.
- Eine primäre Schaltfläche „Alle Stunden speichern“.
- Klarer Hinweis bei ungespeicherten Änderungen; Speichermeldung erst nach erfolgreicher Datenbanktransaktion.
- Inline-Eingabefehler, leere Liste, Ladezustand, Fehlerzustand und Wiederholungsmöglichkeit.
- Auf schmalen Bildschirmen können Zeilen als Karten dargestellt werden.

**Ansicht: Mitarbeiter**

- Liste aktiver und optional archivierter Mitarbeiter.
- Anlegen, Bearbeiten, Archivieren.
- Keine Löschung, die historische Zeiteinträge unbeabsichtigt entfernt.

Keine zusätzlichen Dashboards und keine eigenständige Statistikseite in M1.

### 5.2 Datenmodell (Startvorschlag)

**employees**

| Feld                   | Typ / Zweck                       |
| ---------------------- | --------------------------------- |
| id                     | Stabile Primärschlüssel-ID        |
| first_name             | TEXT                              |
| last_name              | TEXT                              |
| address                | TEXT, optional (NULL)             |
| active                 | BOOLEAN, intern SQLite-kompatibel |
| created_at, updated_at | Zeitstempel                       |

**M4 – Erweiterung des Mitarbeitermodells**

- [x] [F01 – Mitarbeiter verwalten](specs/employee-management/spec.md) – Eine optionale Adresse ergänzen. Die Datenbank soll eine fehlende Adresse zulassen (`NULL`). Beim Anlegen und Bearbeiten darf das Feld leer bleiben. Eine eingetragene Adresse soll sich wieder entfernen lassen. Bestehende Mitarbeiter bleiben ohne Nachpflege gültig.

**time_entries**

| Feld                   | Typ / Zweck                                  |
| ---------------------- | -------------------------------------------- |
| id                     | Primärschlüssel                              |
| employee_id            | Fremdschlüssel auf employees                 |
| work_date              | Lokales Arbeitsdatum (ISO-Format YYYY-MM-DD) |
| start_time             | Uhrzeit (HH:MM)                              |
| end_time               | Uhrzeit (HH:MM)                              |
| break_minutes          | Nichtnegative Ganzzahl                       |
| created_at, updated_at | Zeitstempel                                  |

Die Spezifikationen konkretisieren das endgültige Schema einschließlich Constraints, Indizes und Migrationsstrategie.

**Invarianten und Annahmen für M1:**

- Standardannahme: ein Arbeitsintervall je Mitarbeiter und Kalendertag, innerhalb desselben Tages; Nachtschichten und geteilte Schichten sind zunächst nicht vorgesehen.
- Unter dieser Annahme wird die Kombination aus Mitarbeiter-ID und Arbeitstag eindeutig gespeichert.
- Arbeitszeiten und Summen werden intern in ganzzahligen Minuten verarbeitet; keine Fließkommaarithmetik für die maßgebliche Berechnung.
- Fehlende Einträge sind von Nullstunden zu unterscheiden. Vollständig leere neue Zeilen werden übersprungen; leere Eingaben dürfen bestehende Datensätze nicht stillschweigend löschen.
- Fehlerhafte Zeitformate, negative Pausen, Ende vor Beginn und Pausen länger als die Bruttoarbeitszeit werden abgewiesen. Die Behandlung von Nullstunden und Zeitumstellungen wird nachvollziehbar spezifiziert.
- Beispiel: 07:00 bis 16:00 Uhr abzüglich 60 Minuten Pause ergibt 480 Minuten bzw. 8:00 Stunden.
- Archivierte Mitarbeiter werden nicht für neue Einträge angeboten, vorhandene historische Datensätze müssen aber sichtbar und korrigierbar bleiben.
- Keine automatische Lohnabrechnung, Sollstunden-, Überstunden- oder gesetzlichen Pausenregeln im MVP.
- Eine formelle Änderungshistorie für Arbeitszeitdatensätze ist M3 vorbehalten; sie ist von der OpenSpec-Änderungshistorie der Software zu unterscheiden.

Diese Annahmen dürfen bei einem nachweisbaren Widerspruch zum Projektziel nicht blind übernommen werden. Der Agent soll sichere in-scope Entscheidungen selbst treffen und sie in OpenSpec festhalten.

## 6. Roadmap

| Phase | Funktionsumfang | Abschlusskriterien |
| --- | --- | --- |
| M1 – Funktionaler Prototyp (abgeschlossen) | Mitarbeiterverwaltung, tägliche Erfassung, Berechnung, Speicherung, Korrekturen, responsive UI | F01–F07 sowie Q01–Q06 erfüllt; realer SQLite-Persistenztest und gerenderte UI-Validierung; OpenSpec-Änderungen verifiziert und archiviert |
| M2 – Auswertungen (abgeschlossen) | Tages-, Wochen-, Monats-, Jahresübersicht und frei wählbare Zeiträume; Filter nach einem oder allen Mitarbeitern; CSV-/Excel-Export | Korrekte Aggregation aus realen Einträgen, inklusive Zeitgrenzen und archivierter Mitarbeiter; Export entspricht ausgewähltem Zeitraum |
| M3 – Komfort, Stabilität und Packaging (abgeschlossen) | Backups/Wiederherstellung, protokollierte Korrekturen, Standardarbeitszeiten/Übernahme des Vortags, Linux, Windows-EXE/Installer und Android-APK | Verifizierte Datensicherung und Wiederherstellung; nachvollziehbare Änderungen; geforderte Build-Artefakte erstellt und auf den jeweiligen Zielplattformen getestet |
| M4 – CSV-Import und Mitarbeiteradresse (abgeschlossen), Sprachfunktionen optional zurückgestellt | Verbindlich F01a – optionale Adresse und F16 – Arbeitszeiten aus einer CSV-Datei importieren, Vorlage in der App herunterladen und Konflikte prüfen. Optional lokale Spracheingabe und Sprachausgabe. | F01a inklusive Speicherung, Entfernen und Wiederherstellung erfüllt. F16 erfüllt einschließlich Überschreiben, Ignorieren und vollständigem Abbruch. Bei Sprachfunktionen erkannte Zeiten vor dem Speichern bestätigen lassen sowie Datenschutz, Offline-Fähigkeit und Ressourcenverbrauch prüfen. |

M3 ist für die genannten Testumgebungen abgeschlossen. Die Mitarbeiteradresse und die um Personenangaben erweiterte Vorlage gehören verbindlich zu M4. Die optionalen Sprachfunktionen bleiben zurückgestellt. Eine Synchronisation zwischen Geräten wird erst bei tatsächlichem Bedarf als eigener Änderungsumfang konzipiert.

### M4 – F16 Arbeitszeiten aus CSV importieren (verbindlich, umgesetzt)

Der Nutzer kann über **„CSV-Vorlage herunterladen“** eine Vorlage lokal speichern, in einem Tabellenprogramm ausfüllen und als CSV-Datei über **„CSV importieren“** auswählen. Die leere Vorlage enthält Tag, Nachname, Vorname, Adresse, Beginn, Ende, Pause in Minuten und Mitarbeiter-ID. Der Download ist direkt in der Stundenerfassung verfügbar. Optionale Personenangaben werden mit dem Bestand abgeglichen. Der Import verändert keine Stammdaten. Die App erklärt die erwarteten Formate und berechnet die Nettozeit nach denselben Regeln wie bei der manuellen Eingabe.

Vor dem ersten Schreibzugriff prüft die App die gesamte Datei. Sie ordnet jede Zeile über Mitarbeiter-ID und Arbeitsdatum zu. Neue gültige Einträge können übernommen werden. Identische Einträge bleiben unverändert. Weichen Beginn, Ende oder Pause von einem bestehenden Eintrag ab, zeigt die App alle betroffenen Zeilen mit CSV-Zeilennummer, Mitarbeiter, Datum sowie den gespeicherten und den eingelesenen Werten nebeneinander an.

**„Wie möchtest du mit den angezeigten Konflikten umgehen?“** Die Entscheidung gilt für alle angezeigten Konfliktzeilen.

| Auswahl | Wirkung auf die Datenbank |
| --- | --- |
| **Überschreiben** | Die angezeigten bestehenden Buchungen mit den CSV-Werten aktualisieren und die Änderungen im Korrekturverlauf festhalten. Neue gültige Buchungen hinzufügen. |
| **Ignorieren** | Nur die widersprüchlichen CSV-Zeilen überspringen. Die bestehenden Buchungen beibehalten und neue gültige Buchungen hinzufügen. |
| **Abbrechen** | Den gesamten Import verwerfen. Auch neue, konfliktfreie Buchungen werden nicht gespeichert. |

Die App übernimmt den bestätigten Import in einer einzigen Transaktion. Bei einem Fehler bleibt die Datenbank unverändert. Haben sich betroffene Buchungen seit der Vorschau geändert, muss die App sie vor dem Speichern erneut prüfen und neue Konflikte zur Entscheidung vorlegen.

**Abnahmebeispiel** – Eine CSV enthält eine neue Buchung, eine identische Buchung und eine Buchung mit abweichender Endzeit. Die Konfliktansicht zeigt nur die dritte Zeile. Bei „Überschreiben“ entsteht eine neue Buchung und eine Korrektur, bei „Ignorieren“ nur die neue Buchung und bei „Abbrechen“ keinerlei Änderung.

### Ergänzung zu M2

- [x] [F10 – Lokaler Export](specs/time-reports/spec.md#requirement-f10-lokaler-export) – Bei „CSV exportieren“ und „Excel exportieren“ soll sich ein modaler „Speichern unter“-Dialog des Betriebssystems öffnen. Der Nutzer wählt den lokalen Speicherort und kann den vorgeschlagenen Dateinamen ändern. Die App schreibt die Datei erst nach Bestätigung. Beim Abbrechen entsteht keine Datei.

## 7. Spec-Driven Development mit OpenSpec

### Pflichtablauf pro Änderung

1. Reales OpenSpec prüfen bzw. einrichten und konfigurierte Projektstruktur ermitteln.
2. Bestehende Specs, Projektsteckbrief, Roadmap sowie aktive und archivierte Änderungen analysieren.
3. Eine abgegrenzte Änderung anlegen.
4. Proposal, Design, Delta-Specs und Tasks mit überprüfbaren Anforderungen und Szenarien erstellen.
5. OpenSpec-Validierung in der unterstützten strikten Form ausführen und semantische Widersprüche prüfen.
6. Erst danach anhand der validierten Artefakte implementieren.
7. Zugehörige Tests durchführen, Abweichungen korrigieren und tatsächliche Nachweise dokumentieren. Geänderte Anforderungen zuerst in den aktiven Specs aktualisieren und erneut validieren.
8. Nach erfolgreicher Verifikation die Deltas mit den gültigen Specs synchronisieren, die Änderung archivieren, den Changelog ergänzen und den resultierenden Spec-Stand prüfen.

Die aktuelle Version und die verwendeten OpenSpec-Kommandos sind im Projekt zu dokumentieren. Die vom installierten Framework unterstützte Struktur ist maßgeblich; keine selbstgebaute Ersatzimplementierung.

### Projektartefakte (illustrative Struktur)

```text
openspec/
  config.yaml                  # sofern vom Framework verwendet
  project-brief.md             # dieser Steckbrief bzw. Verweis darauf
  roadmap.md                   # Phasen und Abschlusskriterien
  CHANGELOG.md                 # Index abgeschlossener Änderungen
  specs/
    employee-management/spec.md
    daily-time-capture/spec.md
    local-persistence/spec.md
  changes/
    <change-id>/
      proposal.md
      design.md
      tasks.md
      specs/<capability>/spec.md
      verification.md          # Testnachweise bzw. referenziertes Evidenzartefakt
    archive/<archived-change-id>/
```

- Gültige Specs beschreiben das normative, aktuell implementierte Systemverhalten.
- Archivierte Changes enthalten nachvollziehbar Ziel, Design, Delta-Specs, Tasks und Verifikation.
- Der ergänzende Changelog verweist auf konkrete Archive, Capability-Specs, Akzeptanzkriterien und Testnachweise. Keine erfundene Änderungshistorie.
- Jede Anforderung muss von der Spec über eine Aufgabe und einen Test bis zur archivierten Änderung nachvollziehbar sein.

## 8. Qualitätsanforderungen und Tests

| ID | Muss-Anforderung | Prüfmethode |
| --- | --- | --- |
| Q01 | Codequalität | Rust-Formatierung, Clippy, Rust-Tests; TypeScript Strict Mode, Lint, Formatierung, Type Check und Frontend-Build |
| Q02 | Datenintegrität | Echte temporäre SQLite-Datenbank: Migration, CRUD, Eindeutigkeit, Fremdschlüssel, atomarer Rollback, erneutes Öffnen |
| Q03 | Korrekte Berechnung | Unit- und Grenzwerttests für Zeitformate, Pausendauer, Nettozeit, ungültige Werte und Tagessumme |
| Q04 | Bedienbarkeit | Gerenderte Frontend-Tests (z. B. Playwright): Erfassung, Speichern, Fehler und Korrektur; Tastatur, Fokus, Labels, Desktop- und mobile Viewports; Screenshots prüfen |
| Q05 | Offline-Betrieb | Kernworkflow ohne Internetverbindung; keine externen Laufzeit-Requests; reale persistente Speicherung und Neustart |
| Q06 | Spec- und Build-Konsistenz | Erfolgreiche OpenSpec-Validierung, Akzeptanz-Traceability, vollständig verifizierte und archivierte Änderungen, reproduzierbarer Build/Start auf geeignetem verfügbaren Entwicklungsziel |

Nutze zusätzlich den Testprozess und die Coding-Konventionen aus `build-local-app`. Vorhandene kompatible Toolchains und Testwerkzeuge sind zu bevorzugen.

**Mindestnachweise in M1:** Rust- und Frontend-Checks, Datenbanktests mit realem SQLite, tatsächliche gerenderte UI-Prüfung sowie ein nachvollziehbarer Nachweis des nativen IPC-/Persistenz-Workflows auf einer geeigneten verfügbaren Plattform. Ein Mock-Backend im Browser ersetzt keine native Integration. Windows-Release-Paket und Android-APK sind erst in M3 verbindlich; fehlende Windows-/Mobile-SDKs sind allein kein M1-Blocker.

Testberichte unterscheiden PASS, FAIL, NOT RUN und begründet N/A. Kritische Fehler müssen behoben und betroffene Tests erneut ausgeführt werden. Keine Fertigmeldung bei nicht erfülltem verpflichtendem Quality Gate.

## 9. Autonomer Agentenbetrieb

Der Agent arbeitet ohne routinemäßige Rückfragen, Zwischenfreigaben oder Designabnahmen. Er trifft reversible, sichere Entscheidungen innerhalb des Projektsteckbriefs selbst und dokumentiert sie in OpenSpec. Er untersucht Fehler und versucht angemessene Alternativen, ohne Anforderungen stillschweigend abzuschwächen oder Berechtigungsgrenzen zu umgehen.

Es gibt genau zwei reguläre Endzustände:

### COMPLETED – Meilenstein abgeschlossen

- Sämtliche Anforderungen des aktuellen Meilensteins sind umgesetzt.
- Alle verpflichtenden Quality Gates sind nachweislich bestanden.
- Specs, Implementierung, Tests und Change-Historie sind konsistent.
- Änderungen wurden verifiziert, synchronisiert und archiviert; Changelog und Roadmap sind aktualisiert.
- Der Agent liefert einen Abschlussbericht mit Umfang, Entscheidungen, Testnachweisen, Build-/Startanweisungen und bekannten Grenzen.
- Die Ausführung endet automatisch; der nächste Meilenstein wird nicht begonnen.

### BLOCKED – HUMAN ACTION REQUIRED

Nur bei einem selbst nicht auflösbaren Widerspruch, einer nicht sicher ableitbaren notwendigen Entscheidung oder einer zwingenden, trotz angemessener Versuche nicht verfügbaren technischen Voraussetzung wird der Nutzer einbezogen.

- Gesamte Ausführung stoppen und Arbeitsstand erhalten.
- Offene Changes und Aufgaben nicht fälschlich als erledigt markieren oder archivieren.
- Den konkreten Widerspruch bzw. Blocker, betroffene Specs, geprüfte Lösungswege, Optionen, Empfehlung und erforderliche Nutzerentscheidung melden.
- Einen eindeutigen Wiedereinstiegspunkt angeben.

Normale Implementierungsprobleme, Bibliothekswahl, UI-Details oder fehlende Voraussetzungen für spätere Phasen sind kein Grund für eine Rückfrage.

## 10. Explizit außerhalb des MVP

- Mitarbeiter-Accounts, Rollenverwaltung, Login, Stempelterminal
- Zeiterfassung durch Mitarbeiter selbst
- Live-Tracking, GPS, Geräteüberwachung
- Server, Cloud, Mehrplatzbetrieb, Synchronisation
- Wochen-/Monats-/Jahresstatistiken sowie Export (M2)
- Backups, formeller Änderungsverlauf, Komfortfunktionen, Release-Paket und Android-Build (M3)
- CSV-Import und optionale Sprachfunktionen (M4)
- Lohnabrechnung, Urlaubsverwaltung, Personalmanagement oder Arbeitsrechts-Compliance-Zertifizierung

## 11. Ursprünglicher Implementierungsauftrag für M1

Verwende den Skill `build-local-app` und diesen Projektsteckbrief. Implementiere ausschließlich M1 vollständig. Arbeite autonom mittels OpenSpec Spec-Driven Development und den definierten Coding-Konventionen, Quality Gates und Endzuständen.

Liefere den funktionsfähigen Prototyp mit Quellcode, reproduzierbaren Build-/Startanweisungen, lebenden Spezifikationen, archivierten Änderungen, Changelog und Testbericht. Stoppe erst bei COMPLETED oder BLOCKED – HUMAN ACTION REQUIRED.
