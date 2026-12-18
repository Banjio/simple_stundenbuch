# Kann GitHub Stundenbuch bei einem neuen Tag bauen und als Download anbieten?

Ja. **GitHub Actions** kann beim Hochladen eines Tags die App kompilieren, Tests ausführen und die fertigen Dateien einem GitHub-Release hinzufügen. Dafür braucht Stundenbuch keinen GitHub-MCP-Server.

## Wo landen die Downloads?

Ein **Tag** wie `v0.1.0-alpha.1` markiert einen bestimmten Stand des Quellcodes. Ein **Release** ist die zugehörige Seite auf GitHub mit Versionshinweisen und Downloads. Die angehängten Dateien heißen *Release Assets*. Wer die App installieren will, wählt dort zum Beispiel den Windows-Installer statt des Quellcode-Archivs.

## Wie läuft das bei Stundenbuch ab?

Der [Release-Workflow](../../.github/workflows/release.yml) führt diese Schritte aus.

```text
Git-Tag auf GitHub hochladen
          ↓
GitHub Actions lädt den markierten Code
          ↓
Tests für Oberfläche, Rust und SQLite
          ↓
Linux-Build    Windows-Build    Android-Build
          ↓
Android-Signatur und Prüfsummen
          ↓
Release-Entwurf mit Downloads
          ↓
Du testest die Dateien und gibst die Veröffentlichung frei
```

Ein **Workflow** ist eine Textdatei unter `.github/workflows/`, die die Schritte festlegt. Ein **Runner** ist der Rechner, auf dem GitHub die Schritte ausführt. Dein PC kann dabei ausgeschaltet bleiben.

| Ziel | Möglicher Download | Stand bei der ersten Alpha |
|---|---|---|
| Linux x64 | AppImage | Die [Tauri-Konfiguration](../../src-tauri/tauri.conf.json) deaktiviert standardmäßig die Paketierung. Der Workflow aktiviert AppImage gezielt für den Linux-Build. |
| Windows x64 | Setup-EXE | Das [Build-Skript](../../package.json) und die [Windows-Konfiguration](../../src-tauri/tauri.windows.conf.json) sehen einen NSIS-Installer vor. WebView2 muss vorhanden sein. |
| Android | Signierte APK für ARM64 | Die APK wird in einem eigenen Job signiert. Für ein ARM64-Handy steht ein Gerätetest separat an. |

Ein erfolgreicher Build zeigt, dass sich die App erstellen lässt. Für die Funktionsprüfung bleiben die [Plattformtests](../instructions/plattformtests.md) wichtig.

## Was passiert mit dem vorhandenen Tag?

Zum Stand vom 18. Dezember 2026 war beim Push von `v0.1.0-alpha.1` kein Workflow eingerichtet. GitHub holt das Ereignis nicht automatisch nach. Für diese Version gibt es den manuellen Start auf `main` (`workflow_dispatch`). Der Workflow löst den Tag in die eindeutige Commit-ID auf und verwendet sie für alle drei Builds. Der bestehende Tag bleibt unverändert.

Für spätere Versionen startet der Workflow beim Push von Tags mit dem Muster `v*`. Die Pakete zwischen den Jobs sind verschlüsselt, weil das Repository öffentlich ist. Im [Leitfaden zur Freigabe](../instructions/release.md) steht, wie du die fertigen Pakete im Entwurf prüfst.

## Wofür wären MCP und Zugangsdaten gut?

MCP ist eine Schnittstelle, über die ein Assistent mit Diensten wie GitHub arbeiten kann. Wir können die Workflow-Datei auch lokal bearbeiten und mit Git hochladen. GitHub Actions führt sie anschließend selbst aus.

GitHub stellt dem Workflow ein zeitlich begrenztes `GITHUB_TOKEN` bereit. Für den Checkout genügt üblicherweise `contents: read`. Nur der Schritt zum Anlegen des Releases braucht einen Job mit `contents: write`. Die Repository-Einstellungen müssen das erlauben. Für Android braucht es zusätzlich einen eigenen Signierschlüssel. Schlüssel und Passwörter gehören in geschützte Secrets, nicht ins Git-Repository.

## Offizielle Dokumentation

- [GitHub – Tags, Releases und Downloads](https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases)
- [GitHub Actions – Auslöser für Workflows](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows)
- [GitHub Actions – Berechtigungen](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#permissions)
- [GitHub CLI – Release als Entwurf anlegen](https://cli.github.com/manual/gh_release_create)
- [Tauri – Android-App signieren](https://v2.tauri.app/distribute/sign/android/)
