# Wie navigiere ich in VS Code und im Terminal?

Spickzettel für Stundenbuch unter Linux mit Zsh. Stand 18. Dezember 2026.

**Wo blinkt der Cursor?** Im Editor bearbeitest du Dateien. Im Terminal gibst du Befehle ein. Dort verarbeitet VS Code einige Tastenkürzel selbst und reicht andere an die Shell weiter. Die Shell ist das Programm, das deine Befehle ausführt. Auf diesem Rechner ist das Zsh.

## Zwischen Terminal und Editor wechseln

| Ziel | Tasten |
|---|---|
| Terminal ein- oder ausblenden | <kbd>Strg</kbd> + <kbd>&#96;</kbd> |
| Neues Terminal öffnen | <kbd>Strg</kbd> + <kbd>Umschalt</kbd> + <kbd>&#96;</kbd> |
| Zur vorherigen oder nächsten Terminalgruppe | `Strg + Bild ↑` / `Strg + Bild ↓` |
| Terminal teilen und zwei Sitzungen nebeneinander anzeigen | `Strg + Umschalt + 5` |
| Zurück zur ersten Editorgruppe | `Strg + 1` |
| Unteren Bereich mit dem Terminal ein- oder ausblenden | `Strg + J` |

Das Zeichen <kbd>&#96;</kbd> heißt Backtick. Die offiziellen Kürzel beziehen sich auf eine US-Tastatur. **Auf einer deutschen Tastatur** findest du die tatsächlich zugewiesenen Tasten mit `Strg + K`, loslassen, dann `Strg + S`. Suche dort nach „Terminal“. Alternativ öffnest du das Menü **Terminal → Neues Terminal**.

## Frühere Befehle und Ausgaben finden

| Ich möchte … | Tasten im Terminal |
|---|---|
| den letzten Befehl bearbeiten | `↑`, mit `↓` wieder vorwärts |
| einen älteren Befehl finden | `Strg + R`, Suchwort tippen, Treffer auswählen |
| Text in der sichtbaren und gespeicherten Ausgabe suchen | `Strg + F`, mit `Esc` schließen |
| zum vorigen oder nächsten Befehlsanfang in der Ausgabe springen | `Strg + ↑` / `Strg + ↓` bei aktiver Shell-Integration |
| eine Seite hoch oder runter scrollen | `Umschalt + Bild ↑` / `Umschalt + Bild ↓` |
| ganz nach oben oder zur neuesten Ausgabe springen | `Umschalt + Pos1` / `Umschalt + Ende` |
| eine Datei aus einer Fehlermeldung öffnen | `Strg` gedrückt halten und auf den erkannten Pfad klicken |

**Du möchtest `npm run check` erneut ausführen?** Drücke `Strg + R` und tippe `check`. Die lokale Zsh nutzt dafür das Suchwerkzeug fzf. Mit Enter übernimmst du den Treffer in die Eingabezeile. Prüfe ihn und drücke erneut Enter zum Ausführen. Suchst du dagegen eine Fehlermeldung im letzten Testlauf, verwende `Strg + F`.

## Lange Befehle in Zsh bearbeiten

Diese Kürzel gelten an der Eingabeaufforderung. Ein laufendes Programm wie SQLite kann eigene Tastenbelegungen haben.

| Tasten | Wirkung |
|---|---|
| `Tab` | Befehl oder Pfad vervollständigen |
| `Strg + A` / `Strg + E` | Zum Anfang oder Ende der Zeile |
| `Alt + B` / `Alt + F` | Ein Wort zurück oder vor, sofern VS Code die Tasten weitergibt |
| `Strg + W` | Wort links vom Cursor entfernen |
| `Strg + K` | Vom Cursor bis zum Zeilenende entfernen, falls VS Code keine Tastenkombination erwartet |
| `Strg + U` | In dieser Zsh die ganze Eingabezeile entfernen |
| `Strg + Y` | Zuletzt mit der Shell entfernten Text wieder einsetzen |
| `Strg + L` | Bildschirm aufräumen. Der Befehlsverlauf bleibt erhalten |
| `Strg + Umschalt + C` / `Strg + Umschalt + V` | Markierten Text kopieren oder aus der Zwischenablage einfügen |
| `Strg + C` | Aktuelle Eingabe verwerfen oder dem laufenden Programm ein Signal zum Abbrechen senden |

Zum Kopieren im Linux-Terminal brauchst du die Umschalttaste. Mit `Strg + C` kannst du sonst einen laufenden Prozess unterbrechen. Durch Ausblenden des Terminals läuft er weiter.

## Mit Befehlen durch die Projektordner navigieren

| Befehl | Wirkung |
|---|---|
| `pwd` | Zeigt den aktuellen Ordner |
| `ls` / `ls -la` | Zeigt den Inhalt, mit `-la` auch versteckte Dateien und Details |
| `cd ~/ws/stundenbuch_proto` | Wechselt von überall in das Projekt. `~` steht für deinen persönlichen Ordner |
| `cd src-tauri` | Wechselt aus dem Projektordner in den Rust-Teil |
| `cd ..` | Geht eine Ordnerebene nach oben |
| `cd -` | Wechselt zum zuletzt besuchten Ordner zurück |
| `cd` | Geht in deinen persönlichen Ordner |
| `code .` | Öffnet den aktuellen Ordner in VS Code |

**Zum Ausprobieren** führe die Zeilen einzeln aus. Tippe bei der dritten Zeile nur `cd src-t` und drücke Tab.

```sh
cd ~/ws/stundenbuch_proto
pwd
cd src-tauri
ls
cd ..
npm run check
```

Jedes Terminal hat seinen eigenen aktuellen Ordner. Wenn im ersten Terminal die App mit `npm start` läuft, kannst du im zweiten mit `pwd` den Ordner prüfen und dort `git status` ausführen. Die App verwendet beim normalen Start deinen lokalen Datenbestand.

## Die wichtigsten Kürzel im Editor

| Tasten | Wirkung |
|---|---|
| `Strg + P` | Datei direkt öffnen, etwa `App.svelte` |
| `Strg + Umschalt + P` oder `F1` | Befehlspalette öffnen und eine Funktion nach Namen suchen |
| `Strg + Umschalt + F` | Im ganzen Projekt suchen |
| `Strg + G` | Zu einer Zeilennummer springen |
| `F12` / `Alt + F12` | Zur Definition springen oder sie direkt einblenden |
| `Strg + S` | Datei speichern |
| `Strg + B` | Seitenleiste ein- oder ausblenden |
| `Strg + Umschalt + V` | Vorschau einer geöffneten Markdown-Datei anzeigen |
| `Strg + Umschalt + Alt + F` | Auf diesem Rechner Prettier-Formatierung erzwingen, sofern die Erweiterung aktiv ist |

## Weiterführende Links

- [Stundenbuch starten und SQLite im zweiten Terminal öffnen](../instructions/startup_quickstart.md)
- [Plattformtests mit mehreren Terminals](../instructions/plattformtests.md)
- [Start- und Prüfbefehle des Projekts](../../package.json)
- [VS Code – integriertes Terminal](https://code.visualstudio.com/docs/terminal/basics)
- [VS Code – Shell-Integration](https://code.visualstudio.com/docs/terminal/shell-integration)
- [Offizielle Tastenkürzel für Linux als PDF](https://code.visualstudio.com/shortcuts/keyboard-shortcuts-linux.pdf)
