Sehr gerne! Ich finde, gerade an unserem Stundenbuch lässt sich das Zusammenspiel ziemlich gut erklären. Wir haben hier nämlich zwei unterschiedliche Welten miteinander verbunden: die Webentwicklung und die native Anwendungsentwicklung.

## 1. Wie ist unsere App aufgebaut?

```mermaid
flowchart TB
    A["🖥️ Stundenbuch – Desktop-Anwendung"]
    A --> B["Tauri 2"]
    B --> C["Frontend – Svelte & TypeScript"]
    B --> D["Backend – Rust"]
    C <-->|"IPC – Kommunikation"| D
    D --> E["SQLite-Datenbank"]

    style A fill:#18343d,color:#fff
    style B fill:#16796b,color:#fff
    style C fill:#3178c6,color:#fff
    style D fill:#b75328,color:#fff
    style E fill:#526477,color:#fff
```

Jede Technologie hat eine klar definierte Aufgabe.

| Technologie | Aufgabe | Vergleich |
|---|---|---|
| HTML | Struktur der Oberfläche | Grundgerüst |
| CSS | Farben, Abstände, Gestaltung | Einrichtung |
| TypeScript | Interaktionen und Oberflächenlogik | Bedienelemente |
| Svelte | Aufbau und Aktualisierung der Oberfläche | Organisation der Anzeige |
| Vite | Übersetzen und Zusammenstellen des Frontends | Bauwerkzeug |
| Tauri | Anwendungsfenster und Verbindung zwischen Frontend und Backend | Vermittler |
| Rust | Geschäftslogik, Validierung und Datenzugriff | Motor |
| SQLx | Kommunikation mit der Datenbank | Datenbanktreiber |
| SQLite | Dauerhafte Speicherung | Archiv |

## 2. Was genau ist Tauri?

Tauri ist ein Framework, mit dem man Desktop- und mobile Anwendungen entwickeln kann, deren Benutzeroberfläche auf Webtechnologien basiert.

Der entscheidende Punkt ist, dass moderne Betriebssysteme bereits eine Komponente besitzen, mit der sie Webseiten darstellen können. Diese nennt man **WebView**.

| Betriebssystem | Verwendete WebView |
|---|---|
| Linux | WebKitGTK |
| Windows | Microsoft Edge WebView2 |
| macOS | WKWebView |
| Android | Android System WebView |
| iOS | WKWebView |

Eine WebView kannst du dir wie einen eingebetteten Browser vorstellen, bei dem Adressleiste, Tabs, Lesezeichen und andere typische Browserfunktionen fehlen.

Tauri erstellt ein natives Betriebssystemfenster und bettet darin diese WebView ein.

```text
┌──────────────────────────────────────────────┐
│ Stundenbuch                         ─  □  × │
├──────────────────────────────────────────────┤
│                                              │
│   WebView                                    │
│   ┌──────────────────────────────────────┐   │
│   │                                      │   │
│   │  Stundenbuch                         │   │
│   │                                      │   │
│   │  Mitarbeiter    Beginn   Ende        │   │
│   │  Max Muster     07:00    16:00       │   │
│   │                                      │   │
│   │        [Alle Stunden speichern]      │   │
│   │                                      │   │
│   └──────────────────────────────────────┘   │
│                     ↕ IPC                    │
│   ┌──────────────────────────────────────┐   │
│   │          Rust-Anwendung              │   │
│   └──────────────────────────────────────┘   │
│                     ↕                        │
│                SQLite                        │
└──────────────────────────────────────────────┘
```

Du bekommst dadurch die Gestaltungsmöglichkeiten moderner Webentwicklung und gleichzeitig die Möglichkeiten einer nativen Anwendung.

## 3. Warum läuft die App nativ, obwohl TypeScript verwendet wird?

Hier muss man zwischen dem Entwicklungsprozess und der tatsächlichen Laufzeit unterscheiden.

Wenn du aktuell folgenden Befehl ausführst,

```bash
npm start
```

passiert im Hintergrund gemäß unserer [package.json](../../package.json) Folgendes.

```bash
npm run build
cargo run --locked --manifest-path src-tauri/Cargo.toml
```

Das sind zwei unterschiedliche Build-Prozesse.

### Schritt 1 – Das Frontend wird gebaut

```mermaid
flowchart LR
    A["TypeScript"] --> D["Vite + Svelte Compiler"]
    B["Svelte"] --> D
    C["CSS"] --> D
    D --> E["HTML"]
    D --> F["JavaScript"]
    D --> G["CSS"]
```

TypeScript wird in JavaScript übersetzt. Svelte erzeugt ebenfalls JavaScript, das die Benutzeroberfläche aufbaut und aktualisiert.

Die fertigen Dateien landen bei uns im Verzeichnis:

```text
dist/
├── index.html
└── assets/
    ├── index-....js
    └── index-....css
```

### Schritt 2 – Das Backend wird kompiliert

Anschließend übernimmt Cargo, das Build-Werkzeug von Rust.

```mermaid
flowchart LR
    A["Rust-Quellcode"] --> E["Rust Compiler"]
    B["Tauri"] --> E
    C["SQLite / SQLx"] --> E
    D["Gebautes Frontend"] --> E
    E --> F["Native ausführbare Datei"]
```

Rust wird in Maschinencode übersetzt, den dein Prozessor direkt ausführen kann. Tauri bindet bei unserer Konfiguration die fertig gebauten Frontend-Dateien in die Anwendung ein.

Das Ergebnis liegt bei uns unter:

```text
src-tauri/target/debug/stundenbuch
```

Deshalb kannst du die App auch einfach so starten:

```bash
./src-tauri/target/debug/stundenbuch
```

Du benötigst dafür zur Laufzeit weder npm noch einen TypeScript-Compiler noch einen separat gestarteten Webserver.

**Die Anwendung ist nativ kompiliert, während die Benutzeroberfläche innerhalb der WebView als JavaScript ausgeführt wird.** Man spricht auch von einer hybriden Anwendungsarchitektur.

## 4. Wie kommunizieren TypeScript und Rust miteinander?

Das ist vermutlich der spannendste Teil.

Schauen wir uns konkret an, was passiert, wenn du in unserer App einen Mitarbeiter anlegst.

Angenommen, du gibst folgende Daten ein.

| Feld | Eingabe |
|---|---|
| Vorname | Max |
| Nachname | Mustermann |

Anschließend klickst du auf „Speichern“.

### Schritt 1 – Svelte nimmt deine Eingabe entgegen

In unserer Datei [App.svelte](../../src/App.svelte) befinden sich die Eingabefelder. Vereinfacht dargestellt:

```svelte
<script lang="ts">
    let first = $state("");
    let last = $state("");
</script>

<input bind:value={first} />
<input bind:value={last} />
```

Durch `bind:value` wird deine Eingabe automatisch mit der betreffenden TypeScript-Variable verbunden.

Nach deiner Eingabe enthalten die Variablen also folgende Werte.

```typescript
first = "Max";
last = "Mustermann";
```

### Schritt 2 – TypeScript ruft eine Funktion auf

Beim Klick auf Speichern führt das Frontend sinngemäß diesen Code aus:

```typescript
await api.put({
    firstName: first.trim(),
    lastName: last.trim(),
    active: true
});
```

Diese Funktion befindet sich in unserer [api.ts](../../src/api.ts).

Dort kommt die entscheidende Tauri-Funktion ins Spiel.

```typescript
import { invoke } from "@tauri-apps/api/core";

invoke<Employee>("put_employee", {
    input: {
        firstName: "Max",
        lastName: "Mustermann",
        active: true
    }
});
```

`invoke` bedeutet hier, dass eine registrierte Rust-Funktion aufgerufen werden soll.

### Schritt 3 – Tauri vermittelt den Aufruf

Tauri verwendet dafür **IPC (Inter-Process Communication)**.

Die Daten werden serialisiert und über die interne Kommunikationsschnittstelle an Rust übergeben.

Es ist vergleichbar mit dem Aufruf einer REST-API, allerdings benötigen wir dafür keinen eigenen HTTP-Server, keine IP-Adresse und keinen geöffneten Server-Port.

### Schritt 4 – Rust empfängt die Daten

In unserer [main.rs](../../src-tauri/src/main.rs) befindet sich tatsächlich diese Funktion:

```rust
#[tauri::command]
async fn put_employee(
    app: tauri::AppHandle,
    book: State<'_, Book>,
    input: Input,
) -> Result<Employee> {
    storage::put(book.db(&app).await?, input).await
}
```

Besonders interessant ist diese Zeile:

```rust
#[tauri::command]
```

Sie kennzeichnet die Rust-Funktion als einen Befehl, der über Tauri aufgerufen werden kann.

Zusätzlich registrieren wir unsere verfügbaren Befehle beim Start der Anwendung.

```rust
.invoke_handler(tauri::generate_handler![
    list_employees,
    put_employee,
    load_day,
    save_day
])
```

Das sind aktuell die vier fachlichen Schnittstellen unserer Anwendung.

| Rust-Funktion | Aufgabe |
|---|---|
| `list_employees` | Mitarbeiter abrufen |
| `put_employee` | Mitarbeiter anlegen, bearbeiten oder archivieren |
| `load_day` | Arbeitszeiten eines Tages laden |
| `save_day` | Arbeitszeiten eines Tages speichern |

### Schritt 5 – Rust schreibt in die Datenbank

In unserer [storage.rs](../../src-tauri/src/storage.rs) überprüft Rust die Eingaben und führt anschließend über SQLx eine SQL-Anweisung aus.

Vereinfacht:

```rust
sqlx::query(
    "INSERT INTO employees
     (first_name, last_name)
     VALUES (?, ?)"
)
.bind(first_name)
.bind(last_name)
.execute(db)
.await?;
```

Die Daten landen damit dauerhaft in deiner SQLite-Datenbank.

### Schritt 6 – Das Ergebnis kommt zurück

Rust liefert den gespeicherten Mitarbeiter an TypeScript zurück. Die übermittelten Daten sehen beispielsweise so aus:

```json
{
    "id": "1",
    "firstName": "Max",
    "lastName": "Mustermann",
    "active": true,
    "revision": 1
}
```

Anschließend lädt das Frontend die aktuelle Liste neu und Svelte aktualisiert die Darstellung.

Der gesamte Ablauf sieht so aus:

```mermaid
sequenceDiagram
    actor U as Benutzer
    participant S as Svelte / TypeScript
    participant T as Tauri
    participant R as Rust
    participant D as SQLite

    U->>S: Mitarbeiter eingeben und speichern
    S->>T: invoke("put_employee")
    T->>R: Daten übergeben
    R->>R: Eingaben validieren
    R->>D: INSERT INTO employees
    D-->>R: Gespeicherter Datensatz
    R-->>T: Ergebnis
    T-->>S: Mitarbeiterobjekt
    S->>T: Liste erneut abrufen
    T->>R: Lade aktuelle Daten
    R->>D: SELECT
    D-->>R: Datensätze
    R-->>S: Aktualisierte Daten über Tauri
    S-->>U: Mitarbeiter erscheint
```

Das alles passiert normalerweise innerhalb weniger Millisekunden.

## 5. Was macht Svelte eigentlich?

TypeScript allein kümmert sich noch nicht automatisch darum, dass sich deine Benutzeroberfläche aktualisiert.

Genau dabei hilft uns Svelte.

Ein kleines Beispiel mit unserer Stundenberechnung:

```svelte
<script lang="ts">
    let beginn = $state(420);
    let ende = $state(960);
    let pause = $state(60);

    let netto = $derived(
        ende - beginn - pause
    );
</script>

<input type="number" bind:value={pause} />

<p>Nettoarbeitszeit: {netto} Minuten</p>
```

Wenn du die Pause von 60 auf 30 Minuten änderst, aktualisiert Svelte automatisch die Ausgabe.

| Beginn | Ende | Pause | Netto |
|---|---|---|---|
| 07:00 | 16:00 | 60 Minuten | 8:00 Stunden |
| 07:00 | 16:00 | 30 Minuten | 8:30 Stunden |

Du musst keinen zusätzlichen Code schreiben, der das Textfeld sucht und dessen Inhalt manuell aktualisiert.

Dieses Prinzip nennt sich **Reaktivität**.

In unserer App verwenden wir das unter anderem für die Nettoarbeitszeit, die Tagessumme, Fehlermeldungen und den Speicherstatus.

## 6. Warum berechnen wir manche Dinge sowohl in Rust als auch in TypeScript?

Das ist eine bewusste Architekturentscheidung.

In unserem Projekt findest du beispielsweise die Zeitberechnung an zwei Stellen.

- [book.ts](../../src/book.ts) – unmittelbare Vorschau im Frontend
- [domain.rs](../../src-tauri/src/domain.rs) – verbindliche Berechnung im Backend

TypeScript soll dir beim Tippen sofort eine Rückmeldung geben können. Dafür muss es nicht bei jedem Tastendruck Rust aufrufen.

Rust überprüft beim Speichern sämtliche Eingaben erneut und entscheidet verbindlich, ob diese gültig sind.

Damit erhalten wir schnelle Bedienung und zuverlässige Datenintegrität.

## 7. Wie unterscheidet sich das von einer klassischen Webanwendung?

Vielleicht kennst du bereits eine klassische Architektur mit einem Webfrontend und einem Backend-Server.

| Eigenschaft | Klassische Webanwendung | Unser Stundenbuch |
|---|---|---|
| Oberfläche | HTML, CSS, JavaScript | HTML, CSS, JavaScript |
| Darstellung | Browser | Eingebettete WebView |
| Backend | Beispielsweise Node.js oder Java | Rust |
| Kommunikation | HTTP / REST | Tauri IPC |
| Datenbank | Beispielsweise PostgreSQL | SQLite |
| Server | Üblicherweise erforderlich | Keiner erforderlich |
| Internet | Je nach Architektur | Nicht erforderlich |
| Start | URL öffnen | Ausführbare Datei starten |
| Installation | Häufig zentral | Lokal auf dem Gerät |

Unsere App enthält im Wesentlichen Frontend und Backend in einer lokal ausführbaren Anwendung.

## 8. Warum haben wir Tauri statt Electron verwendet?

Electron ist ein weiteres bekanntes Framework für Desktop-Anwendungen mit Weboberflächen. Beispielsweise basiert Visual Studio Code auf Electron.

Der wesentliche Unterschied liegt darin, welche Laufzeitumgebung mitgeliefert wird.

| Eigenschaft | Tauri | Electron |
|---|---|---|
| Backend | Rust | Node.js |
| Darstellung | WebView des Betriebssystems | Mitgeliefertes Chromium |
| Paketgröße | Tendenziell kleiner | Tendenziell größer |
| Arbeitsspeicher | Häufig geringer | Häufig höher |
| Einheitliche Browser-Engine | Betriebssystemabhängig | Ja |
| Mobile Unterstützung | Android und iOS | Kein offizielles mobiles Hauptziel |

Für unser Stundenbuch passt Tauri besonders gut, weil wir eine schlanke, lokale Anwendung mit zuverlässiger Datenverarbeitung und späterer mobiler Unterstützung entwickeln möchten.

## 9. Wo findest du das alles in unserem Projekt?

Wenn du den Projektordner öffnest, kannst du die Architektur direkt wiedererkennen.

```text
stundenbuch_proto/
│
├── src/                         ← FRONTEND
│   ├── App.svelte               Oberfläche und Bedienung
│   ├── api.ts                   Verbindung zu Rust
│   ├── book.ts                  Vorschau und Berechnungen
│   ├── main.ts                  Einstieg ins Frontend
│   └── style.css                Gestaltung
│
├── src-tauri/                   ← NATIVER TEIL
│   ├── src/
│   │   ├── main.rs              Programmstart und IPC
│   │   ├── domain.rs            Geschäftslogik
│   │   └── storage.rs           Datenbankzugriffe
│   │
│   ├── migrations/
│   │   └── 0001_book.sql        Datenbankstruktur
│   │
│   ├── Cargo.toml               Rust-Abhängigkeiten
│   └── tauri.conf.json          Tauri-Konfiguration
│
├── package.json                 JavaScript-Abhängigkeiten
├── vite.config.js               Frontend-Build
├── tests/                       Automatisierte Tests
├── docs/                        Dokumentation
└── openspec/                    Anforderungen und Specs
```

Wenn du das Zusammenspiel selbst nachvollziehen möchtest, empfehle ich dir, mit diesen vier Dateien in genau dieser Reihenfolge anzufangen:

1. [App.svelte](../../src/App.svelte) – Was passiert beim Klick auf Speichern?
2. [api.ts](../../src/api.ts) – Wie wird Rust aufgerufen?
3. [main.rs](../../src-tauri/src/main.rs) – Wie empfängt Rust den Aufruf?
4. [storage.rs](../../src-tauri/src/storage.rs) – Wie gelangen die Daten in SQLite?

Damit hast du bereits den vollständigen Weg von deiner Benutzeroberfläche bis zur Festplatte nachvollzogen. Genau dieses Architekturprinzip lässt sich später auch für wesentlich komplexere Anwendungen wiederverwenden.
