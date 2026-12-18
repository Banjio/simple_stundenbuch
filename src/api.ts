import { invoke } from "@tauri-apps/api/core";
import type { Day, Employee } from "./book";
export type Filter = {
  period: "day" | "week" | "month" | "year" | "custom";
  anchor: string;
  end: string;
  employeeId: string | null;
};
type Booking = {
  date: string;
  start: string;
  end: string;
  pause: number;
  net: number;
};
export type Report = {
  start: string;
  end: string;
  total: number;
  groups: {
    id: string;
    name: string;
    archived: boolean;
    total: number;
    entries: Booking[];
  }[];
};
type Change = {
  employeeId: string;
  start: string;
  end: string;
  breakMinutes: number;
  expectedRevision: number | null;
};
export type Hours = { start: string; end: string; breakMinutes: number };
export type Correction = {
  person: string;
  at: string;
  before: Hours;
  after: Hours;
};
export type CsvPreview = {
  token: number;
  added: number;
  identical: number;
  conflicts: (Omit<Correction, "at"> & { line: number; date: string })[];
};
export type Decision = "cancel" | "ignore" | "overwrite" | "add";
export const api = {
  template: () => invoke<string | null>("save_template"),
  csv: () => invoke<CsvPreview | null>("choose_csv"),
  finishCsv: (token: number, decision: Decision) =>
    invoke<CsvPreview | null>("finish_csv", { token, decision }),
  standard: () => invoke<Hours | null>("load_standard"),
  setStandard: (hours: Hours) => invoke<Hours>("save_standard", { hours }),
  history: (date: string) => invoke<Correction[]>("load_history", { date }),
  backup: () => invoke<string | null>("save_backup"),
  choose: (previous: boolean) =>
    invoke<string | null>("choose_backup", { previous }),
  finish: (confirm: boolean) =>
    invoke<string | null>("finish_restore", { confirm }),
  report: (filter: Filter) => invoke<Report>("load_report", { filter }),
  exportReport: (filter: Filter, expected: Report, format: "csv" | "xlsx") =>
    invoke<string | null>("export_report", { filter, expected, format }),
  day: (date: string) => invoke<Day>("load_day", { date }),
  save: (date: string, changes: Change[]) =>
    invoke<Day>("save_day", { date, changes }),
  people: () => invoke<Employee[]>("list_employees"),
  put: (
    input: Omit<Employee, "id" | "revision"> &
      Partial<Pick<Employee, "id" | "revision">>,
  ) => invoke<Employee>("put_employee", { input }),
};
