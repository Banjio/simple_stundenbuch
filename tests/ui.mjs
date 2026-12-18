import { chromium } from "playwright-core";
import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
const browser = await chromium.launch({
  executablePath: process.env.CHROMIUM || "/usr/bin/chromium",
});
try {
  const page = await browser.newPage({ locale: "de-DE" });
  page.setDefaultTimeout(3000);
  const errors = [];
  page.on("pageerror", (e) => errors.push(String(e)));
  page.on("console", (m) => {
    if (m.type() === "error") errors.push(m.text());
  });
  await page.route("**/*", async (r) => {
    const url = new URL(r.request().url());
    if (url.host !== "stunden.test") {
      errors.push(url.href);
      return r.abort();
    }
    if (url.pathname === "/favicon.ico") return r.fulfill({ status: 204 });
    await r.fulfill({
      path: "dist" + (url.pathname === "/" ? "/index.html" : url.pathname),
    });
  });
  await page.addInitScript(() => {
    let fail = true,
      writeFail = true;
    const people = [],
      days = {};
    window.__TAURI_INTERNALS__ = {
      invoke: async (
        cmd,
        { input, date, changes, filter, format, hours } = {},
      ) => {
        if (cmd === "save_template") return "/Downloads/Vorlage.csv";
        if (cmd === "choose_csv") {
          if (!window.csvAttempt) {
            window.csvAttempt = true;
            throw { message: "Zeile 2 – Arbeitsdatum prüfen." };
          }
          return {
            token: 1,
            added: 1,
            identical: 1,
            conflicts: [
              {
                line: 4,
                date: "2026-03-16",
                person: "Test Muster · ID 1",
                before: { start: "07:00", end: "16:00", breakMinutes: 60 },
                after: { start: "07:00", end: "15:00", breakMinutes: 30 },
              },
            ],
          };
        }
        if (cmd === "finish_csv") return null;
        if (cmd === "load_standard") return null;
        if (cmd === "save_standard") return hours;
        if (cmd === "load_history")
          return [
            {
              person: "Test Muster · 1",
              at: "2026-03-01T10:00:00Z",
              before: { start: "07:00", end: "16:00", breakMinutes: 60 },
              after: { start: "07:00", end: "15:00", breakMinutes: 60 },
            },
          ];
        if (cmd === "choose_backup") return "/Test/Archiv.stundenbuch";
        if (cmd === "finish_restore") return null;
        if (cmd === "load_report") {
          if (window.failReport) {
            window.failReport = false;
            throw "storage";
          }
          const groups = people.flatMap((p) => {
            if (filter.employeeId && filter.employeeId !== p.id) return [];
            const entries = Object.entries(days).flatMap(([date, records]) => {
              const e = records[p.id];
              return e
                ? [
                    {
                      date,
                      start: e.start,
                      end: e.end,
                      pause: e.breakMinutes,
                      net: e.net,
                    },
                  ]
                : [];
            });
            return entries.length
              ? [
                  {
                    id: p.id,
                    name: p.firstName + " " + p.lastName,
                    archived: !p.active,
                    entries,
                    total: entries[0].net,
                  },
                ]
              : [];
          });
          if (window.delayReport) {
            window.delayReport = false;
            await new Promise((resolve) => (window.reportReady = resolve));
          }
          return {
            start: filter.anchor,
            end: filter.end,
            groups,
            total: groups.reduce((s, g) => s + g.total, 0),
          };
        }
        if (cmd === "export_report") {
          if (window.exportFailure) {
            const err = window.exportFailure;
            window.exportFailure = null;
            throw err;
          }
          return "/Downloads/Stundenbuch/Test." + format;
        }
        if (cmd === "list_employees") return structuredClone(people);
        if (cmd === "put_employee") {
          const p = { id: String(people.length + 1), revision: 1, ...input };
          if (input.id) people[Number(input.id) - 1] = p;
          else people.push(p);
          return p;
        }
        if (fail) {
          fail = false;
          throw "storage";
        }
        if (cmd === "save_day") {
          window.saves = (window.saves ?? 0) + 1;
          if (writeFail) {
            writeFail = false;
            throw "storage";
          }
          for (const c of changes) {
            const n = (v) => +v.slice(0, 2) * 60 + Number(v.slice(3));
            (days[date] ??= {})[c.employeeId] = {
              ...c,
              revision: 1,
              net: n(c.end) - n(c.start) - c.breakMinutes,
            };
          }
        }
        const rows = people
          .filter((p) => p.active || days[date]?.[p.id])
          .map((employee) => ({
            employee,
            entry: days[date]?.[employee.id] ?? null,
          }));
        const value = {
          date,
          rows,
          total: rows.reduce((s, r) => s + (r.entry?.net ?? 0), 0),
        };
        if (window.hold) {
          window.hold = false;
          await new Promise((resolve) => (window.release = resolve));
        }
        return structuredClone(value);
      },
    };
  });
  const btn = (name) => page.getByRole("button", { name, exact: true });
  const click = (name) => btn(name).click();
  const shot = async (name, width) => {
    await page.setViewportSize({ width, height: 800 });
    assert.ok(
      await page.evaluate(
        () => document.documentElement.scrollWidth <= innerWidth,
      ),
      name,
    );
    await page.screenshot({
      path: "docs/evidence/" + name + ".png",
      fullPage: true,
    });
  };
  await mkdir("docs/evidence", { recursive: true });
  await page.goto("http://stunden.test/");
  await click("Erneut versuchen");
  await click("CSV-Vorlage herunterladen");
  await page.getByText(/Vorlage gespeichert/).waitFor();
  await click("Ersten Mitarbeiter anlegen");
  await click("Speichern");
  await page.getByRole("alert").waitFor();
  await shot("formular", 360);
  async function add(a, b) {
    await page.getByLabel("Vorname").fill(a);
    await page.getByLabel("Nachname").fill(b);
    await click("Speichern");
    await page.locator("dialog").waitFor({ state: "hidden" });
  }
  await page.getByLabel("Adresse").fill("Testweg 1, 12345 Teststadt");
  await add("Lena", "Berg");
  await click("Mitarbeiter");
  for (const [a, b] of [
    ["Nils", "Sommer"],
    ["Mika", "Kern"],
    ["Jana", "Winter"],
  ]) {
    await click("＋ Mitarbeiter anlegen");
    await add(a, b);
  }
  await page.getByText("Jana Winter").waitFor();
  await page.getByText("Bearbeiten").last().click();
  await add("Jana", "Winterfeld");
  await page.getByText("Jana Winterfeld").waitFor();
  await page.getByText("Testweg 1, 12345 Teststadt").waitFor();
  await shot("personen", 768);
  await page.getByText("Bearbeiten").first().click();
  assert.equal(
    await page.getByLabel("Adresse").inputValue(),
    "Testweg 1, 12345 Teststadt",
  );
  await page.getByLabel("Adresse").fill("");
  await click("Speichern");
  await page
    .getByText("Testweg 1, 12345 Teststadt")
    .waitFor({ state: "hidden" });
  await click("Stundenerfassung");
  const inputs = page.locator(".row input");
  assert.equal(await page.locator("[aria-invalid=true]").count(), 0);
  await inputs.first().fill("07:00");
  await page.keyboard.press("Tab");
  assert.ok(await inputs.nth(1).evaluate((e) => e === document.activeElement));
  await inputs.nth(1).fill("06:00");
  assert.ok(await btn("Alle Stunden speichern").isDisabled());
  await shot("fehler", 360);
  for (const [i, v] of [
    "07:00",
    "16:00",
    "60",
    "08:30",
    "15:00",
    "30",
    "09:00",
    "13:00",
    "0",
  ].entries())
    await inputs.nth(i).fill(v);
  await page.getByText("18:00 Std.").waitFor();
  await click("Vortag");
  await click("Abbrechen");
  for (const width of [360, 768, 1280]) await shot("tag-" + width, width);
  await click("Alle Stunden speichern");
  await page.getByText(/Speichern fehlgeschlagen/).waitFor();
  assert.equal(await inputs.first().inputValue(), "07:00");
  await btn("Erneut versuchen").evaluate((button) => {
    button.click();
    button.click();
  });
  await page.getByText("Alle Stunden gespeichert.").waitFor();
  assert.equal(await page.evaluate(() => window.saves), 2);
  await page.evaluate(() => (window.hold = true));
  await click("Vortag");
  await click("Heute");
  await page.evaluate(() => window.release());
  await page.getByText("18:00 Std.").waitFor();
  await click("Mitarbeiter");
  await page.getByText("Archivieren").first().click();
  await page.locator("dialog button.primary").click();
  await click("Stundenerfassung");
  await page.getByText("Archiviert", { exact: true }).waitFor();
  await inputs.nth(1).fill("15:00");
  await click("Alle Stunden speichern");
  await click("Vortag");
  await page.getByText("0:00 Std.").waitFor();
  assert.equal(await inputs.count(), 9);
  await click("Heute");
  await page.getByText("17:00 Std.").waitFor();
  await inputs.first().fill("06:00");
  await click("Auswertungen");
  await click("Abbrechen");
  assert.equal(await inputs.first().inputValue(), "06:00");
  await page.evaluate(() => (window.failReport = true));
  await click("Auswertungen");
  await click("Verwerfen");
  await click("Erneut versuchen");
  const period = page.getByRole("combobox", { name: "Zeitraum" });
  const person = page.locator("fieldset select").last();
  assert.equal(await period.inputValue(), "month");
  await period.selectOption("day");
  await page.locator(".summary strong").getByText("17:00 Std.").waitFor();
  await page.locator("summary").first().focus();
  await page.keyboard.press("Enter");
  await page.locator("tbody").first().waitFor();
  for (const width of [1280, 768, 360])
    await shot("auswertung-" + width, width);
  await page.evaluate(() => (window.delayReport = true));
  await person.selectOption("4");
  await page.waitForFunction(() => !!window.reportReady);
  await person.selectOption("1");
  await page.evaluate(() => window.reportReady());
  await page.locator(".summary strong").getByText("7:00 Std.").waitFor();
  await page.locator("summary").getByText("Archiviert").waitFor();
  await page.evaluate(() => (window.exportFailure = "storage"));
  await click("CSV exportieren");
  await page.getByText(/Export fehlgeschlagen/).waitFor();
  await click("CSV exportieren");
  await page.getByText(/Test.csv/).waitFor();
  await page.evaluate(() => (window.exportFailure = "conflict"));
  await click("Excel exportieren");
  await click("Neu laden");
  await click("Excel exportieren");
  await page.getByText(/Test.xlsx/).waitFor();
  await person.selectOption("4");
  await page.getByText(/Keine gespeicherten Arbeitszeiten/).waitFor();
  assert.ok(await btn("CSV exportieren").isDisabled());
  await period.selectOption("year");
  await period.selectOption("custom");
  await page.getByLabel(/^Von/).fill("2025-03-01");
  await page.getByLabel(/^Bis/).fill("2025-02-28");
  await page.getByRole("alert").waitFor();
  await shot("zeitraum-fehler", 360);
  await page.getByLabel(/^Bis/).fill("2025-03-01");
  await page.getByText(/Keine gespeicherten Arbeitszeiten/).waitFor();
  await click("Stundenerfassung");
  await page.getByText("17:00 Std.").waitFor();
  await click("Korrekturen");
  await page.getByText(/Vorher 07:00/).waitFor();
  await shot("korrekturen", 360);
  await page.keyboard.press("Escape");
  await click("Sicherung");
  await click("Sicherung öffnen");
  await shot("wiederherstellen", 768);
  await page.keyboard.press("Escape");
  await click("Schließen");
  await click("Folgetag");
  await page.getByText("0:00 Std.").waitFor();
  await inputs.first().fill("06:30");
  await click("Vortag übernehmen");
  await page.getByText(/übernommen/).waitFor();
  assert.equal(await inputs.first().inputValue(), "06:30");
  assert.equal(await inputs.nth(3).inputValue(), "09:00");
  await click("Standardzeit");
  await click("Vorlage speichern und anwenden");
  await page.locator("dialog [role=alert]").waitFor();
  await shot("standardzeit", 360);
  for (const [i, v] of ["07:30", "16:00", "30"].entries())
    await page.locator("dialog input").nth(i).fill(v);
  await click("Vorlage speichern und anwenden");
  assert.equal(await inputs.nth(6).inputValue(), "07:30");
  assert.equal(await inputs.first().inputValue(), "06:30");
  await click("CSV importieren");
  await click("Abbrechen");
  assert.equal(await inputs.first().inputValue(), "06:30");
  await click("CSV importieren");
  await click("Verwerfen");
  await click("CSV auswählen");
  await page
    .getByRole("alert")
    .filter({ hasText: /Zeile 2/ })
    .waitFor();
  await shot("csv-fehler", 360);
  await click("CSV auswählen");
  await page.getByText(/Zeile 4/).waitFor();
  for (const width of [360, 768, 1280]) {
    await shot("csv-" + width, width);
    assert.ok(
      await page
        .locator("dialog")
        .evaluate((d) => d.scrollWidth <= d.clientWidth),
    );
  }
  await page.keyboard.press("Escape");
  await page.locator("dialog").waitFor({ state: "hidden" });
  assert.ok(
    await btn("CSV importieren").evaluate((b) => document.activeElement === b),
  );
  assert.deepEqual(errors, []);
  console.log("UI PASS");
} finally {
  await browser.close();
}
