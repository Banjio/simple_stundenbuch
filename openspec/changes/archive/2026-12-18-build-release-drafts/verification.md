# Prüfbericht für Release-Entwürfe vom 18.12.2026

## Lokale Prüfung

- R01. OpenSpec 2.4.1 mit deaktivierter Telemetrie, Basis und Änderung jeweils strikt geprüft. Das Tag-Prüfskript akzeptierte den vorhandenen Tag v0.1.0-alpha.1 und verweigerte einen fehlenden Tag, main, führende Null in der Vorabnummer und einen Wert mit Shell-Metazeichen. Commit d6824719e2e4c73b39d59574217d6adb12d8a2ea per Git und GitHub-API bestätigt.
- R02. Separater Export des Tags. Tauri-Release mit Android SDK 36, NDK 27.3.13750724 und Java 21 für aarch64. zipalign, apksigner verify und aapt erfolgreich. Version 0.1.0-alpha.1, Code 10001, ABI arm64-v8a. APK mit eigenem Schlüssel signiert. SHA-256 des öffentlichen Zertifikats 45b459083bbf98b5037873bb6232a533b8ce388fe5adf8b88eccc0f04c19dc4c. GnuPG-Transport mit temporärem Testpasswort und byteweisem Vergleich erfolgreich. Kein Test auf einem physischen Android-Gerät.
- R03. actionlint 1.7.12 und bash -n für alle Shell-Blöcke erfolgreich. Keine Veröffentlichung durch den Workflow. Getrennte Jobs für Build, Signatur und Entwurf. Nur der letzte Job erhält contents: write. Die Transferdateien sind verschlüsselt, die Downloads im Entwurf sind für berechtigte Nutzer direkt lesbar.

## GitHub

Die drei Actions-Secrets wurden eingerichtet. [Manueller Probelauf](https://github.com/Banjio/simple_stundenbuch/actions/runs/50397420796) auf main mit v0.1.0-alpha.1 als Eingabe. Ein neuer Versions-Tag wurde für den Test nicht erzeugt.

Ergebnis PASS. Alle sechs Jobs erfolgreich. GitHub-API bestätigt draft=true, prerelease=true und genau vier Assets. Die SHA-256-Angaben von GitHub für Linux x64 AppImage, Windows x64 Setup und Android ARM64 APK stimmen mit der heruntergeladenen SHA256SUMS.txt überein. Das prüft die Bereitstellung. Die Funktionsabnahme dieser konkreten Pakete und die Veröffentlichung bleiben manuell.
