# M3 Plattformprüfung am 17.12.2026

**BLOCKED – HUMAN ACTION REQUIRED** für F14/F15, Aufgaben 1.2–1.4. Keine Veröffentlichung. Entwicklungsrechner Linux x86_64.

## Erfolgreich

- 1.1 Windows-spezifische Tauri-Konfiguration, NSIS für aktuellen Benutzer in deutscher Sprache, lokales WebView2 vorausgesetzt. MSVC-Buildanleitung und Abnahme in README.md. Tauri CLI 2.13.1 über npm-Lockfile.
- 1.2 Teilprüfung. npm run build, Rust 1.87 mit rustup target add x86_64-pc-windows-gnu und LLVM-MinGW 20261215 UCRT x64 (Release-Prüfsumme verifiziert). Für die GNU-Linkernamen libgcc.a und libgcc_eh.a temporär compiler-rt builtins und libunwind.a verlinkt. Mit dem Toolchain-bin im PATH und CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc lief cargo build --manifest-path src-tauri/Cargo.toml --release --locked --target x86_64-pc-windows-gnu. NSIS 3.11 unter /tmp, NSISDIR auf usr/share/nsis und usr/bin im PATH. node_modules/.bin/tauri bundle --target x86_64-pc-windows-gnu --ci erfolgreich.
- Ausgabe unter src-tauri/target/x86_64-pc-windows-gnu/release/ mit stundenbuch.exe (PE32+ x64 GUI, benötigt WebView2Loader.dll daneben) und bundle/nsis/Stundenbuch_0.1.0_x64-setup.exe. Unsigniertes Setup SHA-256 a69d07934c940e6a03a0dc5e303188ff032e45174d34b3bcc932468997073861. 7z t erfolgreich. Stille Installation im isolierten Wine-11.23-Profil mit /S erfolgreich. Installierte EXE stimmt mit NSIS-Inhalt überein, gegenüber der einzelnen EXE nur drei Bytes Tauri-Paketkennung geändert. Startversuch nach 12 Sekunden beendet (124), keine Funktionsbestätigung.
- Q01 npm run check, lint, format, npm test, npm run build, npm audit (0), cargo fmt, Clippy mit -D warnings und 7 Rust-Tests erfolgreich. Linux-Integration und Screenshots siehe vorheriger Change protect-and-reuse-hours.

## Offen und Wiedereinstieg

- F14 NOT RUN auf Windows. Linux mit Wine erlaubt keine native Windows-Abnahme. Kein Windows-Host oder Windows-VM mit WebView2 im Arbeitsbereich. Nächster Schritt ist Zugang zu einem Windows-x64-Testsystem mit WebView2 und leerem Testprofil. Vorhandenes Setup dort nach README prüfen oder MSVC-Build erzeugen und prüfen. Installation, Offline-Neustart, Dialoge und Wiederherstellung protokollieren.
- F15 NOT RUN. /opt/android-sdk enthält keine Plattform und kein NDK oder Lizenzverzeichnis. Kein AVD, KVM oder USB-Gerät. avdmanager scheitert unter Java 27 an fehlendem javax.xml.bind. Für iOS fehlen macOS und Xcode. Mobile Implementierung mit Plattformdialogen und Geräteprüfungen bleibt offen. Benötigt eingerichtete Android- und Apple-Entwicklungsziele mit Simulator oder Testgerät.
- Nach Verfügbarkeit mit openspec instructions apply --change package-stundenbuch fortfahren. Prüfungen wiederholen, erst dann synchronisieren und archivieren.
