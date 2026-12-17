# Wie konnte Codex in meiner Windows-VM klicken?

Du hast gesehen, wie im Windows-Fenster der Installer startet, wie sich Eingabefelder füllen und wie Dialoge aufgehen. **QEMU hat die Eingaben direkt an den virtuellen Windows-Rechner weitergegeben.** Das sichtbare Fenster und die Teststeuerung waren mit demselben virtuellen Rechner verbunden.

## 1. Vom Chat zur virtuellen Tastatur

Bei der Einrichtung haben wir die [Windows-VM](virtualisierung.md) mit einem zusätzlichen Steueranschluss gestartet. QEMU nennt ihn **Monitor**. Das ist eine Befehlsoberfläche. Unser [Startskript](../../scripts/windows-vm.sh) öffnet sie im Installationsmodus nur dann, wenn die Option `STUNDENBUCH_VM_MONITOR=1` gesetzt ist.

```mermaid
flowchart TD
    A["Codex in dieser Sitzung"] --> B["Terminalwerkzeug auf Linux"]
    B --> C["Temporäres Python-Testskript"]
    C --> D["QEMU-Monitor über lokalen Unix-Socket"]
    D --> E["Virtuelle Tastatur und Maus"]
    E --> F["Windows 11 mit Stundenbuch"]
    F --> G["Sichtbares VM-Fenster auf dem Linux-Desktop"]
    F --> H["Einzelbild des Gastbildschirms"]
    H --> A
```

Der **Unix-Socket** ist ein lokaler Kommunikationskanal. Das Skript verbindet sich dafür mit einer Datei namens `monitor.sock` in einem privaten temporären Ordner. Dafür braucht die VM keine Internetverbindung. Während des Tests konnte ich sogar die virtuelle Netzwerkkarte trennen und die App weiterhin bedienen.

## 2. War das wirklich ein Mausklick?

Einige Eingaben waren Mausbefehle. Den größten Teil der Windows-Prüfung habe ich per Tastatur ausgeführt. Beim ersten Versuch mit der Maus landete der Fokus an der falschen Stelle. Auf dem nächsten Bildschirmbild war das Startmenü zu sehen. Daraufhin habe ich die Schaltflächen gezielt per Tabulator angesteuert.

| QEMU-Befehl | Was du im Gast siehst |
|---|---|
| `sendkey meta_l-r` | Windows öffnet „Ausführen“. |
| `sendkey tab` | Der Fokus springt zum nächsten Bedienelement. |
| `sendkey ret` | Die Eingabetaste betätigt den ausgewählten Knopf. |
| `mouse_button 1` und danach `mouse_button 0` | Die linke Maustaste wird gedrückt und wieder losgelassen. |
| `screendump` mit einem Dateinamen | QEMU speichert ein Einzelbild des virtuellen Bildschirms auf Linux. |

So habe ich beispielsweise den Testmitarbeiter angelegt und 07:00 bis 16:00 Uhr mit 60 Minuten Pause eingegeben. Danach konnte ich am Bildschirmbild die acht Nettostunden und die Speichermeldung überprüfen. Nach einem echten Neustart der App habe ich den Wert erneut abgelesen.

## 3. Wie funktioniert das auf den anderen Plattformen?

| Testumgebung | Werkzeug | Was wurde gesteuert? |
|---|---|---|
| Windows 11 | QEMU-Monitor | Virtuelle Tastatur, Maus und Bildschirm des gesamten Gasts, einschließlich Installer und Dateidialogen |
| Android | Android Debug Bridge (ADB) | Das ausgewählte virtuelle Pixel, einschließlich Touch-Eingaben, Bildschirmbildern, App-Start und Dateiauswahl |
| Linux | WebKitWebDriver und ein GTK-Testmodul | Eine eigene Testinstanz der echten App mit temporärer Datenbank und nativen Dateidialogen |
| Browser | Playwright | Die Oberfläche in Chromium mit simulierter Schnittstelle zum Backend |

Auf Android erzeugt zum Beispiel `adb -s emulator-5570 shell input tap 540 1200` eine Berührung an einer bestimmten Bildschirmposition. Die Gerätenummer bezeichnet den Emulator aus unserer Testsitzung. Sie kann sich ändern. Die Linux- und Browsertests findest du in [native.py](../../tests/native.py) und [ui.mjs](../../tests/ui.mjs).

## 4. Was konnte Codex sehen und steuern?

Für diese Windows-Prüfung habe ich einzelne Bilder der VM abgerufen. Sie zeigen den gesamten virtuellen Bildschirm und damit auch andere dort sichtbare Fenster. Der Linux-Desktop außerhalb der VM war in diesen Bildern nicht enthalten. Die Eingaben gingen direkt in den Gast. Wenn du gleichzeitig darin arbeitest, können sich unsere Eingaben gegenseitig beeinflussen.

Der QEMU-Monitor hat weitreichenden Zugriff auf die VM. Deshalb liegt sein Anschluss in einem privaten Ordner. Für die Tests wurden lokale Werkzeuge mit den entsprechenden Ausführungsberechtigungen verwendet. Beim normalen Start über `./scripts/windows-vm.sh start` wird dieser zusätzliche Anschluss nicht eingerichtet.

## 5. Warum ging das jetzt?

In dieser Sitzung kamen Terminalzugriff, die dafür freigegebenen lokalen Werkzeuge und eine eigens eingerichtete VM zusammen. SVM und KVM beschleunigen den virtuellen Rechner. Die Eingaben laufen über den QEMU-Monitor. Aus diesem Test lässt sich nicht ableiten, welche Funktionen oder Berechtigungen eine frühere Codex-Version auf deinem Rechner hatte.

## 6. Braucht Stundenbuch unter Linux eine virtuelle Tastatur?

Linux kann mit dem [Kernelmodul uinput](https://docs.kernel.org/input/uinput.html) virtuelle Eingabegeräte bereitstellen. Beim Linux-Test von Stundenbuch haben wir keine solche Tastatur verwendet. Der Test konnte die Bedienelemente direkt über die WebView ansprechen.

Das [Python-Testskript](../../tests/native.py) startet WebKitWebDriver. Dieses Programm öffnet eine eigene Instanz von Stundenbuch mit eingeschalteter Teststeuerung und einem temporären Datenordner. Über eine lokale Verbindung kann das Skript JavaScript in der WebView dieses Fensters ausführen.

```text
Du klickst mit der Maus ──→ WebView erkennt den getroffenen Knopf ──┐
                                                                   ├─→ Speicherfunktion → Rust → SQLite
Testskript → WebKitWebDriver → Knopf anhand der Beschriftung finden ┘
                               und .click() aufrufen
```

Beim Ausfüllen setzt das Skript den Feldwert direkt und sendet ein Ereignis namens `input`. So erfährt Svelte von der Änderung. Du siehst die Uhrzeit im Feld und die neu berechnete Summe, obwohl keine einzelnen Tasten gedrückt wurden. Der Test prüft damit die Reaktion der App auf die Eingabe. Ob die Tabulatortaste wirklich zum nächsten Feld führt, prüft zusätzlich der [Browsertest](../../tests/ui.mjs) mit Playwright in Chromium.

Das Fenster „Speichern unter“ gehört zum Linux-Oberflächenwerkzeug GTK und liegt außerhalb der WebView. Ein [nur beim Test geladenes GTK-Modul](../../tests/dialogs.c) wählt im echten Dialog den Testordner und Dateinamen aus und löst „Speichern“ oder „Abbrechen“ aus.

Die Verbindung zum Testfenster steuert weder deine schon geöffnete Stundenbuch-Instanz noch beliebige andere Linux-Programme. Ob eine andere Anwendung automatisierbar ist, hängt von ihren Schnittstellen, den verfügbaren Werkzeugen und den Berechtigungen ab.
