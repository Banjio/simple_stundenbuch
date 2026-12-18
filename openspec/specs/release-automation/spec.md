# release-automation Specification

## Purpose

Geprüfte Plattformpakete eines Versions-Tags als unveröffentlichten GitHub-Release zur manuellen Abnahme bereitstellen.

## Requirements

### Requirement: R01 Versionsstand
Der Workflow SHALL bei Push eines Versions-Tags und manuell von main mit vorhandenem Versions-Tag den zugehörigen Commit aus main prüfen und bauen.
#### Scenario: Bestehende Alpha
- **WHEN** v0.1.0-alpha.1 manuell ausgewählt wird
- **THEN** verwenden alle Builds denselben markierten Commit und der Tag bleibt unverändert.
#### Scenario: Ungültige Eingabe
- **WHEN** der Tag ungültig ist oder nicht existiert
- **THEN** endet der Lauf vor der Paketierung.

### Requirement: R02 Plattformen
Der Workflow SHALL nach erfolgreichen Tests Linux x64 AppImage, Windows x64 NSIS und eine signierte Android ARM64 APK erzeugen.
#### Scenario: Fehlende Signierung
- **WHEN** ein Build scheitert oder der Schlüssel fehlt
- **THEN** wird kein Release angelegt.

### Requirement: R03 Manuelle Freigabe
Der Workflow SHALL ausschließlich einen Entwurf mit allen drei Dateien und SHA256SUMS.txt anlegen.
#### Scenario: Abnahme
- **WHEN** alle Prüfungen erfolgreich waren
- **THEN** bleiben die Downloads bis zur manuellen Veröffentlichung im Entwurf und Vorabversionen sind als solche markiert.
#### Scenario: Bestehender Release
- **WHEN** bereits ein Release für den Tag existiert
- **THEN** wird dieser nicht überschrieben.
