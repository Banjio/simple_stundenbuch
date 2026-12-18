# Warum meldet Git beim Push „src refspec … does not match any“?

Bei `git push origin milestione_creation` sucht Git lokal nach einer Quelle für den Push. Hier ist das der Branchname. Im Beispiel aus Stundenbuch heißt der Branch `milestone_creation`. Das zusätzliche `i` in `milestione_creation` verhindert, dass Git ihn findet. Auch in einem neuen Repository ohne ersten Commit kann diese Meldung auftreten.

## Wie pushe ich den aktuellen Branch?

Mit `git branch --show-current` siehst du den lokalen Namen. Mit `git status -sb` prüfst du zusätzlich, welchen Branch auf GitHub Git zum Vergleich verwendet. Dieser zugeordnete Branch heißt **Upstream**.

Wenn du auf dem gewünschten Branch bist, kannst du ihn unter demselben Namen veröffentlichen.

```bash
git push --set-upstream origin HEAD
```

`origin` ist bei Stundenbuch der Name für das GitHub-Repository. `HEAD` verweist hier auf den ausgecheckten Branch. So musst du den Namen nicht abtippen. `--set-upstream` speichert die Zuordnung nach erfolgreichem Push.

Im Beispiel war zuvor noch `origin/mb/add_license` zugeordnet. Nach dem Push zeigt `git status -sb` die passende Zuordnung.

```text
## milestone_creation...origin/milestone_creation
```

Für weitere Commits auf diesem Branch genügt dann normalerweise `git push`. Änderungen ohne Commit bleiben lokal. Wie der Branch anschließend nach `main` gelangt, erklärt der [Lerntext zum Branch-Schutz](branch_protection.md).
