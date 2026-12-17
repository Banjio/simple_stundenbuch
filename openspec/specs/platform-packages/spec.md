# platform-packages Specification

## Purpose

Stundenbuch auf Windows und Android lokal installieren und Arbeitszeiten sowie Dateien nach einem Offline-Neustart weiterverwenden.

## Requirements

### Requirement: F14 Windows
Die Anwendung SHALL als Windows-x64-EXE und Installer offline nutzbar und nativ getestet sein.
#### Scenario: Installation
- **WHEN** unter Windows mit WebView2 installiert, eine Buchung gespeichert und neu gestartet wird
- **THEN** bleibt die Buchung erhalten und Export und Sicherung funktionieren lokal

### Requirement: F15 Android
Die App SHALL auf Android als eigenständige lokale Installation laufen.
#### Scenario: Mobilgerät
- **WHEN** das Zielpaket auf dem Gerät gestartet und offline eine Zeit gespeichert wird
- **THEN** ist sie nach Neustart sichtbar und die Geräteablage ist über den Systemdialog bedienbar

#### Scenario: Rückkehr aus dem Dateidialog
- **WHEN** der Nutzer den Android-Systemdialog abbricht
- **THEN** bleibt die Bedienung frei und der Export kann ohne Neustart wiederholt werden

#### Scenario: Vorheriger Stand
- **WHEN** eine Wiederherstellung auf Android eine private Sicherheitskopie hinterlassen hat
- **THEN** lässt sich der letzte vorherige Stand nach Bestätigung aus der App heraus öffnen
