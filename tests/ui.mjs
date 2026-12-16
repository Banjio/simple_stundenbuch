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
      invoke: async (cmd, { input, date, changes }) => {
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
  await shot("personen", 768);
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
  assert.deepEqual(errors, []);
  console.log("UI PASS");
} finally {
  await browser.close();
}
