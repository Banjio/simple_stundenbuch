# Stundenbuch als Release-Entwurf bauen

Der [Workflow](../../.github/workflows/release.yml) legt einen Entwurf an. Die Veröffentlichung bleibt eine manuelle Entscheidung.

## Vorhandenen Tag bauen

1. Öffne [Actions → Stundenbuch Release](https://github.com/Banjio/simple_stundenbuch/actions/workflows/release.yml).
2. Klicke **Run workflow**, wähle den Branch **main** und trage den vollständigen Tag ein, zum Beispiel `v0.1.0-alpha.1`.
3. Starte den Lauf und prüfe die einzelnen Jobs. Alternativ kannst du im Projektordner mit angemeldeter GitHub CLI starten.

```bash
gh workflow run release.yml --ref main -f tag=v0.1.0-alpha.1
```

Der Workflow auf main muss den Tag kennen. Alle Builds verwenden dessen Commit, auch wenn zwischenzeitlich weitere Änderungen in main gelandet sind.

## Neue Version bauen

Erstelle einen neuen Tag auf einem geprüften Commit aus main, der die Workflow-Datei bereits enthält. Beispiel für eine weitere Alpha, erst nach Freigabe des Versionsstands ausführen

```bash
git tag -a v0.1.0-alpha.2 -m "Stundenbuch 0.1.0-alpha.2"
git push origin refs/tags/v0.1.0-alpha.2
```

Akzeptiert werden `vX.Y.Z` und die Varianten `-alpha.N`, `-beta.N` und `-rc.N`. Der Teil nach dem v wird zur Tauri-Version. Für Android erhöht sich der interne Versionscode mit jedem neuen Lauf dieses Workflows. Einen alten Tag erneut zu bauen kann daher einen höheren Versionscode erzeugen. Einen bereits verteilten Stand besser durch einen neuen Tag ergänzen.

## Downloads testen und freigeben

Öffne angemeldet die [Releases](https://github.com/Banjio/simple_stundenbuch/releases). Der Entwurf ist für Personen mit Schreibrechten sichtbar. Die verschlüsselten Zwischenprodukte unter Actions werden nach drei Tagen entfernt. Die Dateien am Entwurf bleiben davon unberührt.

1. Lade die drei Pakete und `SHA256SUMS.txt` aus dem Entwurf in einen gemeinsamen Ordner. Prüfe unter Linux mit `sha256sum --check SHA256SUMS.txt`, ob die Downloads vollständig und unverändert sind.
2. Linux x64 benötigt das Ausführungsrecht für das AppImage. Windows x64 braucht WebView2. Der Windows-Installer hat keine Authenticode-Signatur. Verwende für die Android-APK ein ARM64-Gerät. Eine vorhandene Debug-Version mit anderer Signatur lässt sich damit nicht direkt aktualisieren. Vor einer Deinstallation den Datenbestand sichern.
3. Prüfe die App anhand der [Plattformtests](plattformtests.md). Kontrolliere insbesondere Start, Datensicherung, CSV-Import, Adressen und den Bestand nach Neustart.
4. Überprüfe Versionshinweise, Downloads und bei Vorabversionen die Markierung **Pre-release**. Erst nach Freigabe auf **Publish release** klicken.

Bei einem Fehler im Build bleibt der Entwurf aus. Scheitert ein Upload während der Erstellung, kann ein unvollständiger Entwurf zurückbleiben. Prüfe ihn vor einem erneuten Lauf. Der Workflow ersetzt keine bestehenden Releases oder Entwürfe. Verschiebe keine veröffentlichten Tags.

## Android-Schlüssel und Zugriffsrechte

Auf dem Entwicklungsrechner liegen die Datei `stundenbuch.p12` und die Datei `password` unter `~/.local/share/stundenbuch/android-signing/`. Bewahre eine zusätzliche verschlüsselte Sicherung an einem getrennten Ort auf. Updates für die direkt verteilte APK benötigen denselben Schlüssel. GitHub zeigt gespeicherte Secrets später nicht mehr im Klartext an.

Die Actions-Secrets `ANDROID_KEYSTORE_BASE64` und `ANDROID_KEYSTORE_PASSWORD` dienen zur Signierung. `RELEASE_TRANSFER_KEY` schützt temporäre Dateien. Nur der letzte Job erhält Schreibrechte für Releases. Gib Schreibrechte am Repository nur vertrauenswürdigen Personen, da sie Workflows ändern können.

[Hintergrund zu GitHub Actions und Tags](../learning/github_releases.md)
