## Context
Eine Person wertet gespeicherte Daten der lokalen Installation aus. Der Wechsel aus der Erfassung nutzt die bestehende Abfrage zu ungespeicherten Eingaben.

## Decisions
Der Monat des gewählten Arbeitstages ist voreingestellt. Ein Bezugsdatum bestimmt den Kalenderausschnitt, bei freier Wahl zwei inklusive Grenzen. Rust prüft ISO-Daten und berechnet Kalenderperioden mit chrono. load_report erhält Zeitraum und optionale ID. Ein sortierter, parametrisierter SQLx-Join liest vorhandene Einträge einschließlich Archiv. Gruppierung nach ID in Rust, Minuten als Ganzzahlen. Die Oberfläche zeigt Gesamtsumme und aufklappbare Personensummen mit Tagesdetails. Nur aktuelle Antworten anzeigen.

export_report erhält die Auswahl, die angezeigten Daten zum Abgleich und ein Format. Rust liest erneut und verweigert den Export bei Abweichung. Nur serverseitig gelesene Daten schreiben. UTF-8-CSV mit BOM, Semikolon, maskierten Feldern und Schutz vor Formeln. XLSX mit numerischen Dauern und [h]:mm. Beide enthalten je eine Zeile pro Buchung mit ID, Datum, Namen, Archivstatus, Zeitwerten und Nettominuten. Keine Summenzeile, damit Weiterverarbeitung nicht doppelt zählt.

## Risks / Trade-offs
Vergleich kostet eine zusätzliche Übertragung, vermeidet aber verdeckt geänderte Exporte. Schreiben im Hintergrund in Downloads/Stundenbuch über temporäre Datei und persist_noclobber. Automatischer eindeutiger Name und Anzeige des Pfads statt beliebigem Dateizugriff. Keine personenbezogenen Dateinamen. Fehler und Wiederholung ohne Datenverlust. Keine externen Dienste.

## Migration Plan
Keine Migration. Rückkehr zum vorherigen Build ohne Datenänderung möglich. Exportierte Kopien verbleiben beim Nutzer.

## Sichtprüfung und Portabilität
Im Browser erschien das Bezugsdatum trotz deutscher Oberfläche im US-Format. Außerhalb der Bearbeitung Datum wie in der Tagesansicht deutsch darstellen. Beim Bearbeiten bleibt der native Kalender erhalten. Fehlt im Betriebssystem eine Zuordnung für Downloads, den Unterordner Exporte des lokalen App-Datenverzeichnisses verwenden und den tatsächlichen Pfad anzeigen. Die Testwoche in ein anderes Jahr als den aktuellen Arbeitsmonat legen.
