export type Employee = {
  id: string;
  firstName: string;
  lastName: string;
  address: string | null;
  active: boolean;
  revision: number;
};
export type Entry = {
  start: string;
  end: string;
  breakMinutes: number;
  revision: number;
  net: number;
};
export type Day = {
  date: string;
  rows: { employee: Employee; entry: Entry | null }[];
  total: number;
};
export const draft = (e: Entry | null) => ({
  start: e?.start ?? "",
  end: e?.end ?? "",
  pause: e ? String(e.breakMinutes) : "",
});
export type Draft = ReturnType<typeof draft>;
export function preview(d: Draft, existing = false) {
  const time = (v: string) =>
    /^([01]\d|2[0-3]):[0-5]\d$/.test(v)
      ? Number(v.slice(0, 2)) * 60 + Number(v.slice(3))
      : NaN;
  const a = time(d.start),
    b = time(d.end),
    p = Number(d.pause);
  if (!d.start && !d.end && !d.pause)
    return {
      net: null,
      error: existing ? "Gespeicherte Zeit bitte wieder eintragen." : "",
      field: existing ? "start" : "",
    };
  if (isNaN(a) || isNaN(b))
    return {
      net: null,
      error: "Beginn und Ende als HH:MM eingeben.",
      field: isNaN(a) ? "start" : "end",
    };
  if (b <= a)
    return { net: null, error: "Ende muss nach Beginn liegen.", field: "end" };
  if (!/^\d*$/.test(d.pause) || p > b - a)
    return {
      net: null,
      error: "Pause zwischen 0 und " + (b - a) + " Minuten eingeben.",
      field: "pause",
    };
  return { net: b - a - p, error: "", field: "" };
}
export const duration = (n: number) =>
  Math.floor(n / 60) + ":" + String(n % 60).padStart(2, "0");
export function localDate(d = new Date()) {
  return [
    String(d.getFullYear()).padStart(4, "0"),
    String(d.getMonth() + 1).padStart(2, "0"),
    String(d.getDate()).padStart(2, "0"),
  ].join("-");
}
