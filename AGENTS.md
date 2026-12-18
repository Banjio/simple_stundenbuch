# Projektregeln für Stundenbuch

## Brainstorming-Entwürfe von der Entwicklung ausschließen

Dateien unter `docs/brainstorming/` sind unverbindliche **DRAFTS**. Ignoriere sie bei der Ermittlung von Anforderungen, der Priorisierung, der Planung, der Umsetzung und der Prüfung. Leite daraus keine Features, Roadmap-Änderungen, OpenSpec-Änderungen, Aufgaben, Akzeptanzkriterien oder Tests ab.

Bearbeite oder bespreche diese Entwürfe nur auf ausdrücklichen Nutzerwunsch. Übertrage einzelne Ideen nur auf ausdrückliche Anweisung des Nutzers in den Projektsteckbrief oder eine verbindliche OpenSpec-Anforderung außerhalb von `docs/brainstorming/`. Erst nach dieser Übernahme darf ausschließlich der dort festgehaltene Umfang in die reguläre Entwicklung einfließen. Ein Link, eine Kopie in weiteren Notizen oder eine Empfehlung im Entwurf genügt dafür nicht. Der ursprüngliche Entwurf bleibt unverbindlich.

## Verständnisfragen als Lerntexte festhalten

Sobald der Nutzer zum ersten Mal fragt, **wie ein wesentlicher Baustein des Projekts funktioniert oder warum wir ihn einsetzen**, beantworte die Frage im Chat und dokumentiere die Erklärung im selben Arbeitsgang unter `docs/learning/`. Eine einzige Nachfrage genügt. Warte dafür auf keinen gesonderten Dokumentationsauftrag.

Das gilt für die Anwendung, ihre Architektur und die Entwicklungs- und Testumgebung. Auch eine konkrete Beobachtung wie „Warum zeigt Windows 96 GB an?“ kann eine solche Verständnisfrage sein.

1. Prüfe, ob es zum Thema bereits einen Lerntext gibt. Ergänze bei Folgefragen den passenden Abschnitt. Lege für ein neues Thema eine eigene Markdown-Datei mit einem kurzen, sprechenden Dateinamen an.
2. Schreibe auf Deutsch und für Einsteiger. Greife die Frage als Überschrift auf, erkläre Fachbegriffe und zeige anhand von Stundenbuch, wie die Teile zusammenarbeiten. Übernimm hilfreiche Diagramme und Beispiele aus der Antwort.
3. Gleiche technische Aussagen mit dem aktuellen Projekt ab. Kennzeichne Beispielwerte und Momentaufnahmen. Verlinke relevante Dateien und vorhandene Schritt-für-Schritt-Anleitungen unter `docs/instructions/`.
4. Verlinke den erstellten oder ergänzten Lerntext in der Antwort. Wenn die Frage bereits vollständig dokumentiert ist, verweise direkt auf die passende Stelle.

## Bisherige Beispiele

- [Wie arbeiten Tauri, Rust und TypeScript zusammen?](docs/learning/aufbau_architektur.md)
- [Wie funktioniert die Virtualisierung und warum sieht Windows 96 GiB?](docs/learning/virtualisierung.md)

## Testverhalten

- Wenn du neue features implementierst, teste sie voerst nur auf linux
- Meilensteine sollen auf allen 3 Plattformen (Linux, Windows, Andoird getestet werden)


## Branching Regeln
- Main branch ist geschützt und es können nur via pull requests änderungen in den main branch gebracht werden
- 