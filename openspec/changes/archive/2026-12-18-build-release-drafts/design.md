## Decisions
Der Workflow wird auf main installiert. Tag-Push für künftige Versionen, workflow_dispatch auf main für frühere Versionen. Strenge Versionsprüfung, Auflösung über lokale Git-Refs, unveränderliche Commit-ID zwischen Jobs und erneuter Abgleich vor dem Entwurf. Die Tauri-Konfiguration erhält die Tag-Version nur beim Build. Android erhält eine mit den Workflow-Läufen steigende Buildnummer.
## Risks
Nur vertrauenswürdige Personen dürfen Tags und Workflows ändern. Actions auf Commit-SHAs festlegen. Build und Signierung auf getrennten Runnern. Signierung ausschließlich über temporäre Schlüsseldatei, kein Schlüssel im Repository. Nur der letzte Job darf Releases schreiben. Fehlgeschlagene Uploads können einen unvollständigen Entwurf hinterlassen, den der Betreiber prüfen muss. Keine automatische Veröffentlichung oder Löschung. Rücknahme durch Deaktivieren des Workflows.
## Verification
Lokale Syntax- und Negativtests sowie Plattformpakete über den manuellen Actions-Lauf. Die bisherigen Gerätetests bleiben für die Freigabe relevant.

Das Repository ist öffentlich. Temporäre Actions-Artefakte werden vor dem Upload mit GnuPG und dem separaten Secret RELEASE_TRANSFER_KEY verschlüsselt, damit die Pakete vor der Freigabe nur im Entwurf lesbar sind.
