import test from "node:test";
import assert from "node:assert/strict";
import { preview, duration, localDate } from "../src/book.ts";
test("Leere Zeilen, Pausen und Tagesgrenzen", () => {
  const empty = { start: "", end: "", pause: "" };
  assert.equal(preview(empty).net, null);
  assert.equal(preview(empty).field, "");
  assert.ok(preview(empty, true).error);
  const base = { start: "07:00", end: "16:00", pause: "60" };
  assert.equal(preview(base).net, 480);
  assert.equal(preview({ ...base, pause: "540" }).net, 0);
  assert.equal(preview({ ...base, pause: "" }).net, 540);
  for (const patch of [
    { start: "" },
    { end: "24:00" },
    { start: "16:00" },
    { end: "06:00" },
    { pause: "541" },
    { pause: "-1" },
    { pause: "1.2" },
  ])
    assert.ok(preview({ ...base, ...patch }).error);
  assert.equal(duration(1501), "25:01");
  assert.equal(localDate(new Date(2024, 1, 29, 23, 59)), "2024-02-29");
});
