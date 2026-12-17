## ADDED Requirements
### Requirement: F14 Windows
Die Anwendung SHALL als Windows-x64-EXE und Installer offline nutzbar und nativ getestet sein.
#### Scenario: Installation
- **WHEN** unter Windows mit WebView2 installiert, eine Buchung gespeichert und neu gestartet wird
- **THEN** bleibt die Buchung erhalten und Export und Sicherung funktionieren lokal

### Requirement: F15 Mobil
Die App SHALL nach Verfügbarkeit auf Android und iOS als eigenständige lokale Installation laufen.
#### Scenario: Mobilgerät
- **WHEN** das Zielpaket auf dem Gerät gestartet und offline eine Zeit gespeichert wird
- **THEN** ist sie nach Neustart sichtbar und die Geräteablage ist über den Systemdialog bedienbar
