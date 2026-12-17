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
export const api = {
  report: (filter: Filter) => invoke<Report>("load_report", { filter }),
  exportReport: (filter: Filter, expected: Report, format: "csv" | "xlsx") =>
    invoke<string>("export_report", { filter, expected, format }),
  day: (date: string) => invoke<Day>("load_day", { date }),
  save: (date: string, changes: Change[]) =>
    invoke<Day>("save_day", { date, changes }),
  people: () => invoke<Employee[]>("list_employees"),
  put: (
    input: Omit<Employee, "id" | "revision"> &
      Partial<Pick<Employee, "id" | "revision">>,
  ) => invoke<Employee>("put_employee", { input }),
};
