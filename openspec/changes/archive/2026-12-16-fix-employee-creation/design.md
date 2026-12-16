## Context
Neuanlage aus leerer Liste und Verwaltung müssen konsistent funktionieren. Der gemeldete Wortlaut weicht vom aktuellen ab.

## Decisions
Testdaten mit Umlauten in einem temporären Profil mit Neustart überprüfen. Schreibsperren und ungültige Eingaben vom allgemeinen Speicherfehler unterscheiden. Nur sichere Fehlercodes über IPC, keine Namen oder SQL in der Diagnose.

## Risks
Kein Produktionsprofil verändern. Speicherfehler können umgebungsspezifisch sein.

## Befund
Der einzige laufende Prozess war ein verwaister WebDriver-Lauf mit gelöschter temporärer Datenbank. Treiber und Kindprozesse in eigener Prozessgruppe starten, auch nach Fehlern vor Löschen des Profils beenden. Reguläre Instanzen unangetastet lassen. Testfenster im Titel kennzeichnen.
