import { invoke } from "@tauri-apps/api/core";
import type { Day, Employee } from "./book";
type Change = {
  employeeId: string;
  start: string;
  end: string;
  breakMinutes: number;
  expectedRevision: number | null;
};
export const api = {
  day: (date: string) => invoke<Day>("load_day", { date }),
  save: (date: string, changes: Change[]) =>
    invoke<Day>("save_day", { date, changes }),
  people: () => invoke<Employee[]>("list_employees"),
  put: (
    input: Omit<Employee, "id" | "revision"> &
      Partial<Pick<Employee, "id" | "revision">>,
  ) => invoke<Employee>("put_employee", { input }),
};
