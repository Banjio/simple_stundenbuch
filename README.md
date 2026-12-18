# Stundenbuch

Lokale Einzelplatz-App für die tägliche Erfassung. Unter Linux x86_64 geprüft mit Node 26.15, npm, Rust/Cargo 1.94, C-Toolchain, pkg-config, GTK 3 und WebKitGTK 4.1 (2.54.5). Tauri 2 nutzt die System-WebView. Die Datenbankbibliothek wird mit SQLx eingebunden.

## Start

Im Projektverzeichnis bei der ersten Einrichtung mit Zugriff auf npm und crates.io ausführen.

```sh
npm ci
npm start
```

npm start baut das Frontend und startet die Tauri-App über Cargo. Nach dem Build kann die Linux-App direkt offline gestartet werden.

```sh
./src-tauri/target/debug/stundenbuch
```

Beim ersten Start eine Person anlegen, am gewählten Datum Beginn und Ende als HH:MM eintragen, optional Pausenminuten ergänzen und „Alle Stunden speichern“ wählen. Zum Korrigieren den Tag erneut öffnen. Archivierte Personen bleiben an Tagen mit gespeicherten Zeiten sichtbar.

Die Datei stundenbuch.sqlite3 liegt im Tauri-App-Datenverzeichnis de.stundenbuch.desktop, unter Linux standardmäßig in ~/.local/share/de.stundenbuch.desktop/. Pro Benutzerprofil eigener Bestand. Keine Synchronisation. Ungespeicherte Eingaben überleben keinen Prozessabbruch. Für eine manuelle Dateisicherung alle App-Instanzen schließen und das vollständige Datenverzeichnis kopieren. Vor Rückspielen den aktuellen Ordner separat sichern.

## Auswertungen und Export

Nach dem Start **Auswertungen** öffnen. Voreingestellt ist der Monat des zuletzt gewählten Arbeitstags. Das Bezugsdatum bestimmt den Tag, die Woche von Montag bis Sonntag, den Kalendermonat oder das Kalenderjahr. Bei „Freier Zeitraum“ zählen beide Grenztage mit. Die Auswahl umfasst gespeicherte Zeiten, auch von archivierten Personen. Eine Person anklicken oder mit Enter öffnen, um die einzelnen Tage zu sehen.

**CSV exportieren** und **Excel exportieren** schreiben jeweils alle Buchungen der Auswahl, auch bei eingeklappten Details. Jede Zeile enthält einen Arbeitstag einer Person. Die Spalte „Netto (Min.)“ eignet sich zum Summieren. CSV verwendet UTF-8 mit BOM und Semikolon. Namen mit möglichem Formelanfang erhalten in CSV ein schützendes Apostroph. XLSX enthält zusätzlich die numerische Zeitdauer im Format [h]:mm.

Im Dialog „Speichern unter“ kannst du Ordner und Dateinamen wählen. Bestehende Dateien bleiben geschützt. Bei Abbruch entsteht keine Datei. Hat sich die Auswahl geändert, lade die Auswertung vor dem Export neu.

## Prüfen

```sh
npm run format
npm run lint
npm run check
npm test
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path src-tauri/Cargo.toml
cargo build --locked --manifest-path src-tauri/Cargo.toml
npm run ui
python3 tests/native.py
OPENSPEC_TELEMETRY=0 openspec validate --all --strict
```

Der Browserlauf benötigt Chromium (Pfad über CHROMIUM einstellbar) und simuliert IPC. Der native Test benötigt Linux mit grafischer Sitzung, Python 3 und WebKitWebDriver. Er benötigt außerdem einen C-Compiler, pkg-config und GTK-3-Header für die Dialogsteuerung und öffnet vier Instanzen nacheinander mit temporärem Datenordner. Nur der lokale Treiber benötigt eine Loopback-Verbindung. OpenSpec 2.4.1 dient der Entwicklung.

[Steckbrief](openspec/projektsteckbrief-stundenbuch.md) · [Änderungen](openspec/CHANGELOG.md) · [Screenshots](docs/evidence/)

## Zeiten übernehmen und korrigieren

**Standardzeit** speichert eine gemeinsame Vorlage und trägt sie in leere Zeilen ein. **Vortag übernehmen** nutzt die gespeicherten Stunden des vorherigen Kalendertags je Mitarbeiter. Bereits ausgefüllte Zeilen bleiben in beiden Fällen erhalten. Prüfe den Entwurf und wähle **Alle Stunden speichern**.

**Korrekturen** zeigt für den ausgewählten Arbeitstag die alten und neuen Zeiten mit lokalem Änderungszeitpunkt. Die Aufzeichnung beginnt mit dem ersten Start der M3-Version. Ersteinträge und unveränderte Zeiten erscheinen hier nicht.

## Sichern und wiederherstellen

1. Schließe weitere Instanzen. Wähle **Sicherung → Sicherung erstellen** und einen freien Dateinamen auf einem geschützten Datenträger. Die Datei enthält alle Mitarbeiter, Buchungen, Korrekturen und die Vorlage. Sie ist unverschlüsselt und auf 128 MiB begrenzt.
2. Wähle **Sicherung → Sicherung öffnen** und eine eigene vertrauenswürdige Datei mit der Endung `.stundenbuch`. Prüfe den angezeigten Pfad. **Abbrechen** lässt den Datenbestand unverändert.
3. **Daten ersetzen** ersetzt den gesamten Bestand. Die App prüft die Datei und erstellt vor dem Ersetzen eine Kopie des aktuellen Stands im Unterordner `Sicherungen` des App-Datenverzeichnisses. Die Meldung zeigt den Pfad. Diese Kopie lässt sich auf demselben Weg öffnen. Bei einem Fehler bleibt die Datenbank unverändert.

Die Prüfsumme erkennt beschädigte Dateien. Sie schützt nicht vor gezielter Manipulation. CSV und Excel sind reine Auswertungen.

## Windows x64

Zum Bauen unter Windows werden Node und npm, Rust mit dem Ziel `x86_64-pc-windows-msvc`, Visual Studio Build Tools mit C++ und Windows SDK sowie WebView2 benötigt. Im Projektordner ausführen.

```powershell
npm ci
npm run package:windows
```

Der Build erzeugt `src-tauri/target/x86_64-pc-windows-msvc/release/stundenbuch.exe` und das Setup unter `release/bundle/nsis/`. Das Setup installiert für den aktuellen Benutzer und lädt keine WebView nach. Auf dem Zielrechner muss WebView2 bereits installiert sein. Die Daten liegen unter `%APPDATA%\de.stundenbuch.desktop`. Vor dem Wechsel von einer älteren Version bei geschlossener App den Datenordner sichern.

Für die Abnahme ein leeres Windows-Testprofil verwenden. Offline installieren, eine Testperson und einen Arbeitstag anlegen, die App beenden und wieder öffnen. Zeiten korrigieren, Protokoll prüfen, beide Exportdialoge mit Abbruch und eigenem Ziel testen. Sicherung erstellen, Daten ändern und Sicherung zurückspielen. Anschließend erneut starten und Daten vergleichen. Der GNU-Cross-Build wurde in einer Windows-11-VM getestet.

[Lokale Testumgebungen für Linux, Windows und Android](docs/instructions/plattformtests.md)

## Android

Die [Android-Anleitung](docs/instructions/plattformtests.md#android-app-bauen-und-prüfen) beschreibt den x86_64-Testbuild und die Installation auf dem Emulator. Auf Android öffnet **Sicherung → Letzte Sicherheitskopie öffnen** den vor der letzten Wiederherstellung gesicherten Stand zur Bestätigung.

## Mitarbeiteradresse

Unter **Mitarbeiter → Bearbeiten** kannst du eine Adresse in einer Zeile mit bis zu 250 Zeichen speichern. Leere das Feld und speichere erneut, um die Adresse zu entfernen. Die Adresse bleibt beim Archivieren erhalten. Bestehende Mitarbeiter benötigen keine Nachpflege.

Sicherungen enthalten auch die Adressen und sind unverschlüsselt. Ältere Sicherungen lassen sich weiterhin einlesen und ersetzen den Bestand durch Personen ohne Adresse. Für neue Sicherungen benötigst du die aktualisierte App.

## Arbeitszeiten aus CSV importieren

1. Prüfe unter **Mitarbeiter** die IDs dieser Installation. Dieselbe Nummer kann auf einem anderen Gerät zu einer anderen Person gehören. Erstelle vor größeren Änderungen eine Sicherung.
2. Wähle **Stundenerfassung → CSV-Vorlage herunterladen**. Die leere Vorlage enthält nur die Kopfzeile. Sie ist auch vor dem Anlegen der ersten Person verfügbar.
3. Behalte die Kopfzeile bei. Speichere die Datei als UTF-8 mit Semikolon. Formatiere Datum und Zeiten im Tabellenprogramm als Text, damit führende Nullen erhalten bleiben. Beispiel für acht Nettostunden mit einer Stunde Pause

   ```csv
   Tag;Nachname;Vorname;Adresse;Beginn;Ende;Pause (Min.);Mitarbeiter-ID
   2026-03-16;Muster;Test;Testweg 1, 12345 Teststadt;07:00;16:00;60;1
   ```

   Nachname, Vorname und Adresse dürfen leer bleiben. Wenn du sie einträgst, müssen sie mit der jeweiligen ID übereinstimmen. Änderungen an Stammdaten sind nur in der Mitarbeiterverwaltung möglich. Bei einem Semikolon in der Adresse umschließe das ganze Feld mit doppelten Anführungszeichen. Die bisherige fünfspaltige Vorlage funktioniert weiterhin.

4. Wähle **CSV importieren → CSV auswählen**. Bis zu 10 000 Buchungen und 4 MiB pro Datei sind möglich. Jeder Tag darf pro ID nur einmal vorkommen. Für archivierte Personen lassen sich nur bestehende Buchungen korrigieren. Bei einem Fehler die angezeigte Zeile prüfen und die Datei erneut auswählen.
5. Bestätige die Vorschau. **Überschreiben** protokolliert alle angezeigten Änderungen unter **Korrekturen**. **Ignorieren** behält die gespeicherten Werte. Beide Optionen übernehmen neue Buchungen. Identische Einträge bleiben unverändert. **Abbrechen** verwirft die gesamte Auswahl. Bei zwischenzeitlichen Änderungen die aktualisierte Vorschau erneut prüfen.

Die App übernimmt den beim Auswählen gelesenen Stand. Nach einer Änderung in der Tabellenkalkulation die Datei erneut auswählen. Die CSV aus **Auswertungen** hat zusätzliche Spalten und eignet sich nicht als Importvorlage.

## Release-Entwürfe

Ein Versions-Tag startet Tests und Builds für Linux x64, Windows x64 und Android ARM64. Die Veröffentlichung erfolgt nach manueller Prüfung. [Vorhandenen Tag bauen, Downloads testen und freigeben](docs/instructions/release.md).

## Lizenz

Stundenbuch steht unter der [MIT-Lizenz](LICENSE).
