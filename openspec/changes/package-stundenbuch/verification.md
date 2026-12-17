# M3 Plattformprüfung am 17.12.2026

**BLOCKED – HUMAN ACTION REQUIRED** für F14/F15, Aufgaben 1.2–1.4. Keine Veröffentlichung. Entwicklungsrechner Linux x86_64.

## Erfolgreich

- 1.1 Windows-spezifische Tauri-Konfiguration, NSIS für aktuellen Benutzer in deutscher Sprache, lokales WebView2 vorausgesetzt. MSVC-Buildanleitung und Abnahme in README.md. Tauri CLI 2.13.1 über npm-Lockfile.
- 1.2 Teilprüfung. npm run build, Rust 1.87 mit rustup target add x86_64-pc-windows-gnu und LLVM-MinGW 20261215 UCRT x64 (Release-Prüfsumme verifiziert). Für die GNU-Linkernamen libgcc.a und libgcc_eh.a temporär compiler-rt builtins und libunwind.a verlinkt. Mit dem Toolchain-bin im PATH und CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc lief cargo build --manifest-path src-tauri/Cargo.toml --release --locked --target x86_64-pc-windows-gnu. NSIS 3.11 unter /tmp, NSISDIR auf usr/share/nsis und usr/bin im PATH. node_modules/.bin/tauri bundle --target x86_64-pc-windows-gnu --ci erfolgreich.
- Ausgabe unter src-tauri/target/x86_64-pc-windows-gnu/release/ mit stundenbuch.exe (PE32+ x64 GUI, benötigt WebView2Loader.dll daneben) und bundle/nsis/Stundenbuch_0.1.0_x64-setup.exe. Unsigniertes Setup SHA-256 a69d07934c940e6a03a0dc5e303188ff032e45174d34b3bcc932468997073861. 7z t erfolgreich. Stille Installation im isolierten Wine-11.23-Profil mit /S erfolgreich. Installierte EXE stimmt mit NSIS-Inhalt überein, gegenüber der einzelnen EXE nur drei Bytes Tauri-Paketkennung geändert. Startversuch nach 12 Sekunden beendet (124), keine Funktionsbestätigung.
- Q01 npm run check, lint, format, npm test, npm run build, npm audit (0), cargo fmt, Clippy mit -D warnings und 7 Rust-Tests erfolgreich. Linux-Integration und Screenshots siehe vorheriger Change protect-and-reuse-hours.

## Aktualisierte Zielumgebungen am 17.12.2026

M3 umfasst Linux, Windows und Android. iOS ist zurückgestellt. [Anleitung](../../../docs/instructions/plattformtests.md)

- Linux PASS. npm run check, npm test, cargo test --offline --locked (7) und python3 tests/native.py mit drei Starts und beiden Exporten.
- 1.3 PASS. SDK unter ~/Android/Sdk, Command-line Tools 19, Plattform 36, Build-Tools 35 und 36, Emulator 37.3.10, NDK r27d und Temurin 21. Android-SDK-Lizenz ausdrücklich bestätigt. Vier Rust-Android-Ziele installiert. Zwei minimale Rust-Programme für ARM64 und x86_64 mit NDK erfolgreich gelinkt. Keine APK.
- 1.6 Teilprüfung. QEMU 11.1.4, OVMF, swtpm 0.10.2 im Benutzerprofil aus Arch-Paketen mit SHA-256-Abgleich. Deutsches Microsoft-ISO SHA-256 193BBDE65EC84E298A1C798959489C8375ED501CF973C6D37FA52BB22EE8D43B geprüft. QEMU mit temporären Snapshots unter TCG bis zur DVD-Tastenaufforderung gestartet, TPM und beide optischen Laufwerke erkannt. Windows noch nicht installiert. Emulator erkennt Stundenbuch_API_36, meldet Code 8 ohne /dev/kvm. Regulärer Start mit -accel off abgewiesen. adb devices ohne Gerät.

## Nach dem SVM-Neustart am 17.12.2026

- 1.6 PASS für die Testumgebungen. Auf dem Host sind AMD-V, kvm_amd und /dev/kvm verfügbar. emulator -accel-check liefert 0. Das virtuelle Pixel 6 meldete sys.boot_completed=1 und API 36 über ADB. com.android.webview 133.0.6943.137 ist aktiviert. Emulator anschließend beendet.
- QEMU meldete mit info kvm aktive Beschleunigung. Windows 11 vom geprüften ISO bis zur deutschen Sprachauswahl gestartet. Das Fenster wurde für die manuelle Einrichtung offengelassen.
- 1.2 BLOCKED bis zur Windows-Einrichtung und Lizenzentscheidung im Gast. Danach Offlineprüfung gemäß README. Aufgaben 1.5 und 1.4 bleiben offen. Der Emulatorstart belegt keine APK- oder App-Funktion.
