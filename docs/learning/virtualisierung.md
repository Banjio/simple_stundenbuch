# Wie funktioniert unsere Virtualisierung und warum sieht Windows 96 GiB?

**Windows sieht eine virtuelle Festplatte mit 96 GiB Kapazität.** Auf deinem Linux-Rechner ist diese Festplatte eine Datei, die mit den gespeicherten Daten wächst. Als wir während der Einrichtung nachgemessen haben, belegte sie erst **93,5 MiB**.

## 1. Was läuft eigentlich auf meinem Rechner?

Dein Rechner mit AMD Ryzen 5 3600 und 16 GB Arbeitsspeicher läuft unter Arch Linux. Linux ist der **Host**, also das Betriebssystem, das die echte Hardware verwaltet. Windows läuft als **Gast** in einer virtuellen Maschine, kurz VM. Der Android-Emulator stellt ein eigenes virtuelles Smartphone bereit.

```mermaid
flowchart TB
    CPU["AMD Ryzen 5 3600 mit SVM"] --> Linux["Arch Linux · Host"]
    Linux --> App["Stundenbuch für Linux"]
    Linux --> KVM["KVM · Hardwarebeschleunigung"]
    KVM --> QEMU["QEMU · virtueller PC"]
    KVM --> Emulator["Android-Emulator · virtuelles Pixel 6"]
    QEMU --> Windows["Windows 11"]
    Emulator --> Android["Android · API 36"]
    Windows --> Disk["Virtuelle Festplatte · 96 GiB"]
    Disk --> Datei["windows.qcow2 auf dem Linux-Rechner"]
```

Warum brauchen wir das für Stundenbuch? [Tauri](aufbau_architektur.md) nutzt die WebView des jeweiligen Betriebssystems. Unter Linux ist das WebKitGTK, unter Windows WebView2 und unter Android die Android System WebView. Mit eigenen Testumgebungen können wir beispielsweise prüfen, ob der Speicherdialog auf jedem System funktioniert und ob die Stunden nach einem Neustart noch da sind.

## 2. Wie spielen QEMU, KVM und SVM zusammen?

Stell dir vor, du startest die Windows-VM. **QEMU** stellt dafür den virtuellen PC zusammen. Windows erkennt unter anderem Prozessoren, Arbeitsspeicher, eine Festplatte und ein DVD-Laufwerk.

Damit Windows seine Programme direkt auf dem Ryzen ausführen kann, nutzt QEMU **KVM**. Das ist die Virtualisierungsfunktion des Linux-Kernels. KVM greift auf **SVM** zurück, die Virtualisierungstechnik des AMD-Prozessors. Genau deshalb war die Einstellung im BIOS für beide Testumgebungen wichtig.

| Baustein | Aufgabe in unserer Windows-VM |
|---|---|
| QEMU | Stellt die virtuelle Hardware bereit und verbindet sie mit Linux. |
| KVM | Nutzt die Prozessorfunktionen für die beschleunigte Ausführung des Gasts. |
| SVM / AMD-V | Ermöglicht die Virtualisierung auf dem Ryzen. |
| OVMF | Startet den virtuellen PC als dessen UEFI-Firmware. |
| swtpm | Stellt Windows ein eigenes virtuelles TPM 2.0 für Sicherheitsfunktionen bereit. |
| QCOW2 | Speichert die virtuelle Festplatte in einer dynamisch wachsenden Datei. |

## 3. Woher kommen die 96 GiB?

Die Zahl haben wir im [Startskript der Windows-VM](../../scripts/windows-vm.sh) als Größe für Windows, Updates und Testprogramme gewählt. Beim ersten Start legt das Skript die Festplatte mit diesem Befehl an.

```bash
qemu-img create -f qcow2 windows.qcow2 96G
```

Der Befehl erklärt die Einrichtung. **Führe ihn bei einer vorhandenen VM nicht erneut aus**, da er eine bestehende Festplatte neu anlegen kann.

Wenn Windows Daten schreibt, reserviert QCOW2 dafür schrittweise Platz auf dem Linux-Dateisystem. Die beiden Perspektiven unterscheiden sich deshalb.

| Was wird gemessen? | Wert bei der ersten Messung am 17.12.2026 |
|---|---:|
| Kapazität, die Windows sieht | 96 GiB |
| Tatsächlich belegter Platz der virtuellen Festplatte unter Linux | 93,5 MiB |
| Separates Windows-Installationsmedium | 8,5 GiB |

Windows zeigt die Kapazität oft als „GB“ an. Das Werkzeug QEMU rechnet hier in GiB. Ein GiB entspricht 1.024 MiB.

Wenn Windows später beispielsweise 30 GiB Daten auf bisher unbeschriebene Bereiche schreibt, wächst die Datei ungefähr um diesen Betrag. Windows sieht weiterhin dieselbe Gesamtkapazität. Löschst du Dateien im Gast, kann der belegte Platz unter Linux zunächst gleich bleiben. Behalte deshalb auch den freien Speicher auf dem Host im Blick.

So kannst du die aktuelle Belegung jederzeit prüfen, auch bei laufender VM. Die erste Zeile wechselt in den VM-Ordner, die zweite misst die Dateien und die dritte zeigt den freien Platz auf dem Linux-Dateisystem.

```bash
cd ~/.local/share/stundenbuch/windows
du -h windows.qcow2 Windows11.iso
df -h .
```

## 4. Wo liegt mein Windows?

```text
~/.local/share/stundenbuch/windows/
├── Windows11.iso      Installations-DVD für Windows
├── windows.qcow2      Virtuelle Festplatte mit Windows und seinen Daten
├── vars.fd            Gespeicherte UEFI-Einstellungen der VM
├── tpm/               Zustand des virtuellen Sicherheitschips
└── transfer.iso       Virtuelle CD mit dem Stundenbuch-Installer
```

Wenn du die gesamte VM sichern möchtest, fahre Windows vollständig herunter und kopiere den VM-Ordner als Einheit. So bleiben Festplatte, UEFI-Einstellungen und TPM-Zustand zusammen. Für eine Sicherung allein der Stundenbuch-Daten gibt es in der App die Funktion **Sicherung erstellen**.

## 5. Was bleibt für Linux übrig?

Die Windows-VM hat vier virtuelle CPUs und 5 GiB Arbeitsspeicher. Linux verteilt die Rechenzeit zwischen den virtuellen CPUs und deinen übrigen Anwendungen. Nach dem Herunterfahren der VM steht ihr Arbeitsspeicher wieder zur Verfügung. Die Dateien bleiben auf der Festplatte erhalten.

Auf diesem Rechner starten wir Windows und Android am besten nacheinander. Die [Anleitung für die Plattformtests](../instructions/plattformtests.md) zeigt dir, wie du beide Umgebungen startest und die Hardwarebeschleunigung prüfst.
