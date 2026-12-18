# DRAFT – Welche Ideen helfen im Alltag von Stundenbuch?

> Unverbindliche Bewertung vom 19.12.2026 zur [Sitzung vom 17.12.2026](brainstorm_session171226.md). Keine Freigabe für Entwicklung, Meilensteine oder OpenSpec.

## Was wir aus dem Gespräch wissen

Eine Person erfasst am PC die Stunden für den kleinen Familienbetrieb mit fünf Mitarbeitern. Sie geht Tag für Tag vor. Mehrere Personen arbeiten häufig gleichzeitig. Wer tatsächlich gearbeitet hat, ergibt sich erst im Nachhinein, etwa aus den Stundenzetteln. Am Monatsende braucht jede Person ein druckbares Monatsblatt.

Die Bewertung richtet sich danach, wie oft eine Funktion Arbeit spart, welche Fehler sie verhindert und welche zusätzliche Pflege sie verlangt. Ein seltener Vorgang kann sehr relevant sein, wenn er Datenverlust verhindert. „Nicht relevant“ bezieht sich auf den derzeit bekannten Ablauf.

## Sehr relevant

| Idee | Begründung |
|---|---|
| Gemeinsame Eingabe für ausgewählte Personen | Passt zur tageweisen Erfassung. Die bestehende Standardzeit füllt alle leeren Zeilen. Identische und nur teilweise überlappende Zeiten kommen vor. Deshalb nach der gemeinsamen Eingabe einzelne Zeiten anpassen können. |
| Kurze Zeiteingaben | Aus `730` wird sichtbar `07:30`. Das spart bei jedem abweichenden Beginn oder Ende Tipparbeit. Ungültige Angaben wie `760` dürfen dabei nicht unbemerkt korrigiert werden. |
| Tastaturbedienung am PC | Die ganze Tagesliste ohne Maus ausfüllen, prüfen und speichern zu können, hilft bei jedem Zettel. Besonders wichtig sind eine sinnvolle Feldreihenfolge und erkennbarer Fokus. |
| Druckbares PDF-Monatsblatt pro Person | Deckt den bestätigten Bedarf am Monatsende. Alle Kalendertage mit Status anzeigen, auch freie Tage und Urlaub. Für Arbeitstage alle Zeitblöcke, Pausen und Nettozeit ausweisen, dazu Name, Monat und Monatssumme. |
| Mehrere Arbeitsblöcke pro Person und Tag | Geteilte Dienste kommen vor. Alle Blöcke bleiben einzeln sichtbar und zählen zur Tagesarbeitszeit. |
| Arbeit, Urlaub und Frei | Zeiten ergeben „Arbeit“. Urlaub wird ausdrücklich eingetragen. Ohne Zeiten und ohne Urlaub erscheint automatisch „Frei“. Das belegt bei nachträglicher Erfassung keine Vollständigkeit. |
| Gesetzliche Arbeitszeiten, Pausen und Ruhezeiten | Tagesarbeitszeit, Ausgleich, Pausendauer, Arbeit am Stück und Ruhe zwischen Arbeitstagen haben Vorrang. Die Prüfung funktioniert unabhängig vom Einsatzort. Auch auffällige Zeiten bleiben unverändert speicherbar. |
| Sonntagsarbeit | Der Hinweis bleibt wie bisher vorgesehen. Der Wochentag ergibt sich aus dem Datum. |

## Relevant

| Idee | Begründung |
|---|---|
| Automatische lokale Sicherungen | Manuelle Sicherungen existieren. Regelmäßige Kopien reduzieren das Risiko, bei einem Fehler viele Tage erneut erfassen zu müssen. Gegen den Ausfall des Laufwerks hilft eine Kopie auf einem anderen Datenträger. |
| Monatskalender mit direktem Sprung zum Tag | Erleichtert den Abgleich mit den Zetteln. Eine Anzeige wie „4 Buchungen“ ist auch ohne Dienstplan zuverlässig. |
| Monatsprüfung vor Druck oder Export | Buchungszahlen, Summen, auffällige Zeiten und Korrekturen erleichtern die Sichtprüfung. Eine Auffälligkeit kann berechtigt sein. |
| PDF-Sammelexport | Fünf getrennte Monatsblätter in einem Durchgang sparen jeden Monat wiederholte Arbeit. |
| Entwürfe nach einem Absturz wiederherstellen | Schützt die noch nicht gespeicherten Eingaben. Bei täglichem Speichern ist der mögliche Verlust kleiner als bei einem Verlust der Datenbank. |
| Feste oder eigene Reihenfolge der Mitarbeiter | Besonders hilfreich, wenn die Reihenfolge der Zettel regelmäßig von der alphabetischen Sortierung abweicht. |
| Feiertagsprüfung am Einsatzort | Bestätigt, aber nachrangig gegenüber Arbeitszeit, Pausen und Ruhezeit. Wegen wechselnder Einsätze in allen 16 Bundesländern ist der Ort der jeweiligen Arbeit entscheidend. |
| Kurze Bemerkung pro Buchung | Erklärt eine Ausnahme genau dort, wo sie bei der Monatsprüfung auffällt. |

## Bedingt relevant

| Idee | Wann sie sich lohnt |
|---|---|
| Individuelle Standardzeiten und Wochentagsvorlagen | Wenn dieselben Personen regelmäßig vom gemeinsamen Zeitmuster abweichen. Für wechselnde Gruppen ist die direkte Auswahl flexibler. |
| Pausen per Auswahl | Wenn häufig dieselben Pausen wiederkehren und die Auswahl schneller ist als zwei Ziffern am PC. |
| Automatische Vollständigkeitsprüfung | Erst bei verlässlicher Information darüber, wer an einem Tag erwartet wird. Auch ein Eintrittsdatum allein liefert diese Information nicht. |
| Eintritts- und Austrittsdatum | Bei Personalwechseln und häufiger rückwirkender Erfassung. |
| Personalnummer | Wenn eine bestehende Nummer auf Zetteln, Nachweisen oder in einem weiteren Programm gebraucht wird. Die interne ID gibt es bereits. |
| Tagesnotiz | Wenn mehrere Personen regelmäßig dasselbe Ereignis vermerken müssen. |
| Unterschriftsfelder, Firmendaten, Logo und Ansprechpartner im PDF | Je nach Empfänger. Ein druckbares Blatt wurde bestätigt, eine Unterschrift oder ein bestimmtes Layout bisher nicht. |
| Rückgängig nach dem Speichern | Besonders bei häufigen Sammelkorrekturen. Einzelne Zeiten lassen sich bereits mit Korrekturverlauf ändern. |
| Verschlüsselte Sicherungen | Besonders wichtig bei mobilen oder gemeinsam genutzten Datenträgern. Die Sicherung enthält auch Adressen. Ein verlorenes Passwort erschwert die Wiederherstellung. |
| Excel-Direktimport | Wenn regelmäßig fremde Excel-Listen eintreffen. Für gelegentliche Übernahmen gibt es den CSV-Import. |
| Eigene Kalenderansicht für Feiertage | Die Feiertagsprüfung ist bestätigt. Eine zusätzliche Ansicht lohnt sich erst, wenn Feiertage auch unabhängig von Buchungen nachgeschlagen werden. |
| Projekte, Kunden, Einsatzorte und Auswertung je Projekt | Wenn Arbeitszeiten für Abrechnung oder Nachkalkulation nach Einsatz getrennt werden müssen. |

## Wenig relevant

| Idee | Begründung |
|---|---|
| Direkt bearbeitbare Wochenansicht | Der bestätigte Ablauf geht tageweise über mehrere Personen. Eine zweite Bearbeitungsansicht bringt dabei wenig zusätzlichen Nutzen. |
| Feste Mitarbeitergruppen | Bei fünf Personen ist spontane Mehrfachauswahl meist einfacher. Wiederkehrende feste Teams könnten das ändern. |
| Allgemeine Mitarbeiternotiz | Bisher gibt es keinen konkreten Anlass. Bei abweichenden Zeiten ist die einzelne Buchung der passendere Ort. |
| Dunkelmodus und Vollbild | Möglicher Bedienkomfort, aber kein bestätigtes Hindernis beim Erfassen oder Drucken. |
| Einzelne Arbeitstage per Datei zwischen Android und PC übertragen | Erst bei regelmäßigem Gerätewechsel interessant. Die vollständige Wiederherstellung ersetzt den gesamten Bestand und ist kein Zusammenführen. |
| Lokale Sprachsteuerung | Bei der Eingabe am PC sind kurze Zeiteingaben und Tastaturbedienung naheliegender. Die Sprachfunktionen sind im bisherigen Projekt bereits als optional zurückgestellt. |

## Derzeit nicht relevant

| Idee | Begründung |
|---|---|
| Nachtschichten | Kommen im Betrieb nicht vor. |
| Mitarbeitersuche | Fünf Personen lassen sich in einer Liste direkt überblicken. |
| WLAN-Übertragung per QR-Kopplung und automatischer Geräteabgleich | Kein regelmäßiger Gerätewechsel bestätigt. Kopplung und Konfliktbehandlung würden zusätzliche Pflege verursachen. |
| Kioskmodus | Die zentrale Erfassung durch eine Person benötigt kein gemeinsames Stempelterminal. |

## Zwei Beispiele für die Diskussion

**Dienstag.** Drei Personen haben von 07:00 bis 16:00 Uhr mit 60 Minuten Pause gearbeitet. Eine vierte Person hat eine kürzere Schicht, zur fünften fehlt die Information. Die gemeinsame Eingabe spart nur dann Arbeit, wenn Beginn, Ende und Pause tatsächlich übereinstimmen. Bei bloßer zeitlicher Überschneidung sind kurze Einzeleingaben hilfreicher. Vier Buchungen allein belegen keinen Fehler.

**Monatsende.** Die erfassende Person gleicht die Tage mit den Zetteln ab und druckt anschließend für jede Person ein Blatt aus. Das Blatt enthält alle Kalendertage. Bei einem fehlenden Zettel kann „Frei“ erscheinen, obwohl die Person gearbeitet hat.

Die optionale Mitarbeiteradresse ist seit M4 vorhanden. Die gemeinsame Standardzeit, Übernahme des Vortags, Korrekturverlauf, manuelle Sicherung sowie CSV-Import und CSV-/Excel-Export sind bei der Bewertung als Bestand berücksichtigt.

## Arbeitszeitgesetz – bestätigter Prüfumfang

Alle Beschäftigten sind volljährig und arbeiten regelmäßig in unterschiedlichen Bundesländern. Nach Auskunft des Betriebs treffen die Besonderheiten für Energieversorgungsbetriebe auf seine Dienstleistungen nicht zu. Die Bewertung geht von den allgemeinen Regeln des Arbeitszeitgesetzes aus.

**Vorrang haben Arbeitszeit, Pausen und Ruhezeit.** Diese Prüfungen und der Hinweis auf Sonntagsarbeit benötigen keine Ortsangabe. Die Feiertagsprüfung hat geringere Priorität.

**Vorschlag für die Feiertagsprüfung.** Das Bundesland je Person und Arbeitsblock angeben und bei gemeinsamen Einsätzen für mehrere Personen übernehmen. Bei lokalen Feiertagen zusätzlich die Gemeinde berücksichtigen. So gilt etwa das [Friedensfest am 8. August](https://www.gesetze-bayern.de/Content/Document/BayFTG-1) nur in der Stadt Augsburg. Fehlt die nötige Ortsangabe, bleibt nur die ortsabhängige Prüfung offen. Die private Mitarbeiteradresse ist dafür ungeeignet.

| Prüfung | Vorgeschlagene Anzeige |
|---|---|
| [Arbeitszeit je Person (§§ 2 und 3)](https://www.gesetze-im-internet.de/arbzg/__3.html) | Alle Arbeitsblöcke zusammenrechnen, Ruhepausen nur einmal abziehen. Über 8 bis einschließlich 10 Stunden auf den nötigen Ausgleich hinweisen. Im Durchschnitt höchstens 8 Stunden werktäglich über 6 Kalendermonate oder 24 Wochen. Über 10 Stunden vor Überschreitung der Regelgrenze warnen. |
| [Ruhepausen (§ 4)](https://www.gesetze-im-internet.de/arbzg/__4.html) | Bei mehr als 6 bis einschließlich 9 Stunden mindestens 30 Minuten, darüber 45 Minuten. Pausen müssen vorab feststehen und jeweils mindestens 15 Minuten dauern. Höchstens 6 Stunden am Stück arbeiten. Lücken zwischen Blöcken nur berücksichtigen, wenn sie tatsächlich Ruhepausen sind. |
| [Ruhezeit (§ 5)](https://www.gesetze-im-internet.de/arbzg/__5.html) | Unter 11 Stunden ununterbrochener Ruhe zwischen dem letzten Arbeitsende und dem nächsten Arbeitstag warnen. Bei rückwirkender Eingabe auch den Folgetag prüfen. |
| [Sonn- und Feiertage (§§ 9 bis 11)](https://www.gesetze-im-internet.de/arbzg/BJNR117100994.html) | Bei Arbeit an Sonntagen oder gesetzlichen Feiertagen am Arbeitsort auf das grundsätzliche Beschäftigungsverbot hinweisen. Ausnahme und Ersatzruhetag prüfen. Der gesetzliche Regelzeitraum einschließlich Arbeitstag beträgt bei Sonntagen 2 Wochen, bei Feiertagen an Werktagen 8 Wochen. |

**Darstellung.** In der Tagesliste und Monatsprüfung den Grund in Worten zusammen mit den tatsächlichen Werten anzeigen. Gelb bedeutet „Ausgleich oder Ausnahme prüfen“, Rot „Regelgrenze überschritten“. Speichern bleibt möglich. Keine automatische Zeitkürzung oder Ergänzung von Pausen.

**Beispiel.** 07:00–12:00 und 15:00–19:00 ergeben bei freier Unterbrechung 9 Stunden Arbeit. Der Hinweis lautet „Ausgleich prüfen“. Bei erneutem Beginn um 05:30 Uhr erscheint zusätzlich „Ruhezeit 10 Std. 30 Min. – 30 Min. fehlen zur Regelruhezeit“.

**Grenzen der Prüfung.** Bei einer bloßen Pausensumme ist die Lage der Pausen unbekannt. Wenn Angaben fehlen, „nicht vollständig prüfbar“ anzeigen. Das gilt auch für unvollständige Ausgleichszeiträume. [Zeiten bei weiteren Arbeitgebern](https://www.gesetze-im-internet.de/arbzg/__2.html) zählen rechtlich mit und sind für die App nur sichtbar, wenn sie erfasst wurden. [Tarifliche Abweichungen](https://www.gesetze-im-internet.de/arbzg/__7.html) können die Bewertung ändern.
