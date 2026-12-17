# DRAFT – Brainstorming zu Stundenbuch vom 17.12.2026

> **NICHT FREIGEGEBEN · KEINE ANFORDERUNGSQUELLE**
>
> Agenten dürfen aus dieser Notiz weder Features noch Prioritäten, Meilensteine, Aufgaben, Spezifikationen, Tests oder Implementierungen ableiten. Erst wenn der Nutzer eine Idee ausdrücklich in den Projektsteckbrief oder eine verbindliche OpenSpec-Anforderung übernehmen lässt, gilt der dort dokumentierte Umfang. Diese Notiz bleibt ein Entwurf.

## Kontext aus dem Gespräch

Stundenbuch ist aktuell für einen **kleinen Familienbetrieb mit fünf Mitarbeitern** gedacht. Eine Person erfasst die Arbeitszeiten zentral. Die Branche und die Verteilung der Arbeitszeiten sind noch offen.

Die folgenden Ideen entstanden vor der Angabe der Betriebsgröße. Sie könnten helfen, die tägliche Eingabe zu verkürzen, fehlende Stunden zu erkennen oder den Monatsabschluss zu erleichtern. Bei fünf Personen lohnt sich besonders die Frage, ob eine Funktion im Alltag mehr Arbeit spart, als ihre Pflege kostet.

## Ideen aus der Sitzung

### 1. Schnellere Stundenerfassung

- **Individuelle Vorlagen** könnten die gemeinsame Standardzeit ergänzen. Eine Person arbeitet beispielsweise von 07:00 bis 16:00 Uhr mit 60 Minuten Pause, eine andere von 08:00 bis 14:00 Uhr mit 30 Minuten Pause. Bei regelmäßig wechselnden Zeiten wären auch Vorlagen je Wochentag denkbar.
- **Kurze Zeiteingaben** könnten sich beim Verlassen des Felds automatisch ergänzen. Aus `7`, `730`, `1430`, `7:5` und `16` würden jeweils `07:00`, `07:30`, `14:30`, `07:05` und `16:00`.
- **Pausen zur Auswahl** mit 0, 15, 30, 45 oder 60 Minuten und einem freien Eingabefeld könnten die Bedienung am Handy erleichtern.
- **Gemeinsame Eingabe** für ausgewählte Personen könnte sich lohnen, wenn etwa drei der fünf Mitarbeiter dieselbe Schicht gearbeitet haben. Bereits ausgefüllte Zeilen sollten dabei geschützt bleiben.

### 2. Monatskalender und Vollständigkeit

Ein Kalender könnte pro Tag anzeigen, ob alle erwarteten Zeiten erfasst sind, einzelne Einträge fehlen oder noch gar keine Buchungen vorliegen. Ein Klick würde den Arbeitstag öffnen. Heute, zukünftige Tage und planmäßig freie Tage könnten eigene Kennzeichnungen erhalten.

Vor dem Export könnte eine Monatsprüfung die Zahl der Mitarbeiter und Buchungen, die Gesamtstunden und mögliche Auffälligkeiten zusammenfassen. Dazu zählen fehlende Einträge, ungewöhnlich lange Arbeitszeiten und nachträgliche Korrekturen. Ein Hinweis könnte zur Prüfung einladen und den Export weiterhin erlauben.

**Offene Frage:** Woher weiß die App, wer an einem bestimmten Tag arbeiten sollte? Ohne diese Information kann sie eine leere Zeile nicht zuverlässig beurteilen.

### 3. Abwesenheiten

Ein Tagesstatus könnte erklären, warum eine Zeile leer ist. Besprochen wurden Arbeit, Urlaub, Krank, Feiertag, Frei und sonstige Abwesenheit. So ließe sich ein bewusst freier Tag von einer vergessenen Eingabe unterscheiden. Urlaubskonten und Vergütungsberechnungen blieben bei dieser Idee außen vor.

### 4. Mitarbeiterverwaltung

Neben der schon separat im Projektsteckbrief vorgemerkten optionalen Adresse kamen Personalnummer, Eintritts- und Austrittsdatum, individuelle Standardzeit, Gruppe und eine Notiz zur Sprache. Eintritt und Austritt könnten verhindern, dass bei der rückwirkenden Erfassung Personen außerhalb ihres Beschäftigungszeitraums erscheinen.

### 5. Bemerkungen zu Arbeitszeiten

Eine kurze Bemerkung pro Eintrag könnte etwa einen Kundenbesuch, eine Schulung oder eine abweichende Arbeitszeit erklären. Für gemeinsame Ereignisse wäre eine einzige Tagesnotiz denkbar.

### 6. Projekte und Einsatzorte

Falls der Betrieb an wechselnden Orten oder für verschiedene Kunden arbeitet, könnten Buchungen einem Projekt, einer Werkstatt oder einem Büro zugeordnet werden. Eine Auswertung könnte dann Stunden und beteiligte Personen je Projekt zeigen. Ob die fünf Mitarbeiter solche Zuordnungen brauchen, ist offen.

### 7. PDF-Stundennachweise

Ein Monatsblatt pro Person könnte Datum, Beginn, Ende, Pause, Nettozeit, Arbeitstage und Gesamtsumme enthalten. Denkbar wären außerdem Unterschriftsfelder und optionale Angaben wie Firmenname, Anschrift, Logo, Ansprechpartner und Personalnummer. Ein Sammelexport könnte für alle fünf Mitarbeiter jeweils eine eigene PDF-Datei erzeugen.

### 8. Datensicherung und Fehlerkorrektur

- **Automatische lokale Sicherung** mit wählbarem Ziel, Intervall, Aufbewahrung und sichtbarem Ergebnis. Täglich mit 30 aufbewahrten Sicherungen war ein Beispiel. Ein separater Datenträger könnte zusätzlich vor dem Ausfall der internen Festplatte schützen.
- **Entwürfe wiederherstellen** nach einem Absturz oder Stromausfall. Beim nächsten Start könnte die App Datum und Anzahl betroffener Personen anzeigen und Wiederherstellen oder Verwerfen anbieten. Das endgültige Speichern bliebe eine bewusste Entscheidung.
- **Rückgängig** direkt nach dem Speichern. Ein Gegeneintrag im Korrekturverlauf könnte die Änderung nachvollziehbar halten.

### 9. Lokale Übertragung zwischen Android und PC

Falls unterwegs Stunden erfasst und später am PC ausgewertet werden, kamen drei Wege zur Sprache.

| Variante | Vorteil | Offener Punkt |
|---|---|---|
| Einzelne Arbeitstage per Datei übertragen | Offline nutzbar, gezielter als eine vollständige Wiederherstellung | Doppelte und abweichende Buchungen erkennen |
| Ausgewählte Buchungen im lokalen WLAN übertragen | Wenige Handgriffe, etwa nach Kopplung per QR-Code | Geräte sicher verbinden und Auswahl bestätigen |
| Im lokalen Netzwerk automatisch abgleichen | Wenig laufende Bedienung | Gleichzeitige Änderungen zuverlässig auflösen |

### 10. Weitere Ideen

- Dunkelmodus, Tastaturkürzel, Mitarbeitersuche und eigene Sortierung
- Direkt bearbeitbare Wochenansicht und Feiertagskalender
- Import bestehender Excel-Listen
- Mehrere Arbeitsintervalle pro Tag und Nachtschichten
- Verschlüsselte Sicherungen und Vollbild- oder Kioskmodus

## Unverbindliche Einschätzung aus dem Gespräch

Die fünf ursprünglichen Favoriten waren individuelle Vorlagen mit schneller Zeiteingabe, Monatskalender mit Vollständigkeitsprüfung, Abwesenheitsstatus, PDF-Stundennachweise und automatische lokale Sicherungen.

Als Gedankenexperiment kam die Reihenfolge Erfassung und Vollständigkeit → PDF-Nachweise → lokale Datenübertragung → optionale Sprachsteuerung zur Sprache. **Diese Reihenfolge ist nicht beschlossen. Die bestehende Roadmap bleibt unverändert.**

Für ein weiteres Gespräch mit Blick auf den Familienbetrieb wären drei Fragen besonders aufschlussreich.

1. Wie oft arbeiten mehrere der fünf Personen zu denselben Zeiten?
2. Woran erkennt ihr heute, ob eine leere Zeile beabsichtigt ist?
3. Wer braucht am Monatsende welchen Nachweis, und reicht dafür der bestehende Excel-Export?
