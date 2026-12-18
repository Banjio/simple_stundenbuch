# Änderungen

## 2026-12-16 – M1 Stundenbuch

[Archiv](changes/archive/2026-12-16-implement-stundenbuch-m1/) · [Prüfbericht](changes/archive/2026-12-16-implement-stundenbuch-m1/verification.md)

F01–F07 und Q01–Q06 auf Linux geprüft. [Personal](specs/employee-management/spec.md), [Tageserfassung](specs/daily-time-capture/spec.md) und [lokale Speicherung](specs/local-persistence/spec.md). Nach openspec archive implement-stundenbuch-m1 -y die generierten Zweckangaben ergänzt und alle zehn Anforderungen mit dem Archiv abgeglichen. openspec validate --all --strict erfolgreich (3/3).

## 2026-12-16 – F01 Mitarbeiter anlegen

Verwaiste Testfenster verhindern und Speicherprobleme unterscheiden. [Prüfbericht](changes/archive/2026-12-16-fix-employee-creation/verification.md) · [Personal](specs/employee-management/spec.md)

## 2026-12-17 – M2 Auswertungen

F08–F10, Q01–Q06. Kalenderzeiträume und freie Auswahl, Personenfilter einschließlich Archiv, Tagesdetails und lokaler CSV-/XLSX-Export. [Spezifikation](specs/time-reports/spec.md) · [Archiv](changes/archive/2026-12-17-add-time-reports/) · [Prüfbericht](changes/archive/2026-12-17-add-time-reports/verification.md). Nach openspec archive add-time-reports -y alle drei Anforderungen abgeglichen, openspec validate --all --strict erfolgreich (4/4).

## 2026-12-17 – M2 Speicherort wählen

[F10](specs/time-reports/spec.md) · [Archiv und Prüfung](changes/archive/2026-12-17-choose-export-file/verification.md) · CSV und Excel mit nativem Speicherdialog unter Linux verifiziert.

## 2026-12-17 – M3 Desktopfunktionen

[F11 Sicherung](specs/local-persistence/spec.md), [F12–F13 Verlauf und Vorlagen](specs/daily-time-capture/spec.md) · [Archiv und Prüfung](changes/archive/2026-12-17-protect-and-reuse-hours/verification.md) · Linux erfolgreich. Paketierung und Zieltests stehen aus.

## 2026-12-17 – M3 Plattformtests

[F14 und F15](specs/platform-packages/spec.md) · [Archiv](changes/archive/2026-12-17-package-stundenbuch/) · [Nachweise](changes/archive/2026-12-17-package-stundenbuch/verification.md). Windows-11-Installer in KVM und Android-16-Debug-APK im x86_64-Emulator offline geprüft. Linux-Regression und Q01–06 bestanden.

## 2026-12-18 – M4 CSV-Import

[F16a–c](specs/time-import/spec.md), Q01–Q06. Lokale Vorlage, Dateiprüfung, Konfliktvergleich und atomare Übernahme mit Korrekturverlauf. Linux, Windows 11 x64 in KVM und Android 16 im x86_64-Emulator geprüft. Optionale Sprachfunktionen zurückgestellt. [Archiv](changes/archive/2026-12-18-import-working-hours/) · [Prüfbericht](changes/archive/2026-12-18-import-working-hours/verification.md).

## 2026-12-18 – M4 Mitarbeiteradresse und CSV-Vorlage

[F01a](specs/employee-management/spec.md), [F11a](specs/local-persistence/spec.md), [F16a](specs/time-import/spec.md), Q01–Q06. Optionale Adresse, kompatible Wiederherstellung und direkte CSV-Vorlage mit Personenabgleich. [Archiv und Plattformtests](changes/archive/2026-12-18-extend-employee-template/verification.md).

## 2026-12-18 – GitHub-Release-Entwürfe

[R01–R03](specs/release-automation/spec.md). Tests, drei Plattformpakete, isolierte APK-Signierung und Prüfsummen. [Archiv und Prüfung](changes/archive/2026-12-18-build-release-drafts/verification.md). Der erste Alpha-Entwurf wurde per manuellem Workflow-Start erstellt. Die Freigabe bleibt manuell.
