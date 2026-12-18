# Wie kann ich alle Pull Requests für main freigeben, auch meine eigenen?

GitHub erlaubt keine formelle Zustimmung zum eigenen Pull Request (PR). Bei Stundenbuch kann Banjio fremde Änderungen mit **Approve** freigeben und eigene PRs über eine auf Pull Requests beschränkte Ausnahme selbst zusammenführen. Das Zusammenführen heißt **Merge**. Bei eigenen PRs dokumentiert der Merge die Entscheidung, eine zusätzliche Freigabe erscheint dabei nicht.

## Wie ist main geschützt?

Stand 19. Dezember 2026. Die klassische Schreibsperre **Lock branch** ist aufgehoben. Zwei aktive GitHub-Regeln schützen `main`.

- [PR und Freigabe](https://github.com/Banjio/simple_stundenbuch/settings/rules/29949588) verlangt einen Pull Request, eine Zustimmung und bei zugeordneten Dateien die Freigabe durch den Code Owner. Neue Änderungen verwerfen bisherige Freigaben. **Restrict updates** beschränkt das Zusammenführen auf Banjio. Auch nach einer Zustimmung können andere den Merge nicht selbst ausführen.
- [Löschung und Force-Push verhindern](https://github.com/Banjio/simple_stundenbuch/settings/rules/29949614) hat keine Ausnahmen. Niemand darf den geschützten Branch löschen oder seinen Verlauf per Force-Push überschreiben.

Die Ausnahme **For pull requests only** wurde über die GitHub-API direkt dem Konto Banjio zugeordnet. Sie gilt für alle PRs. Banjio kann damit auch einen fremden PR ohne formelle Zustimmung zusammenführen. Direkte Pushes auf main bleiben gesperrt.

## Wie funktioniert die erste Freigabe?

[PR #2](https://github.com/Banjio/simple_stundenbuch/pull/2) legt `.github/CODEOWNERS` an. Die Zeile `* @Banjio` ordnet alle Dateien dem Konto Banjio zu, einschließlich der Datei selbst und des [Release-Workflows](../../.github/workflows/release.yml). GitHub liest die Zuständigkeiten aus dem Zielbranch. Die Zuordnung greift daher erst nach dem Merge.

Prüfe als Banjio die Änderungen unter **Files changed**. Bei einem eigenen PR wählst du im Merge-Bereich die Option zum Umgehen der fehlenden Freigabe und bestätigst den Merge. Bei einem fremden PR kannst du zuerst **Review changes → Approve** wählen und danach selbst zusammenführen.

## Quellen

- [GitHub – eigene PRs und Reviews](https://docs.github.com/en/pull-requests/how-tos/review-pull-requests/reviewing-proposed-changes-in-a-pull-request)
- [GitHub – CODEOWNERS](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-code-owners)
- [GitHub – Rulesets und Ausnahmen einrichten](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/creating-rulesets-for-a-repository)
- [GitHub – verfügbare Regeln](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/available-rules-for-rulesets)
