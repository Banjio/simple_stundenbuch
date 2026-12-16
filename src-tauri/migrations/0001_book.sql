CREATE TABLE employees (
 id INTEGER PRIMARY KEY,
 first_name TEXT NOT NULL CHECK(length(trim(first_name)) BETWEEN 1 AND 100),
 last_name TEXT NOT NULL CHECK(length(trim(last_name)) BETWEEN 1 AND 100),
 active INTEGER NOT NULL DEFAULT 1 CHECK(active IN (0,1)),
 revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
 created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
 updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
) STRICT;
CREATE TABLE time_entries (
 id INTEGER PRIMARY KEY,
 employee_id INTEGER NOT NULL REFERENCES employees(id) ON DELETE RESTRICT,
 work_date TEXT NOT NULL CHECK(work_date GLOB '????-??-??' AND date(work_date,'+0 days') IS work_date),
 start_time INTEGER NOT NULL CHECK(start_time BETWEEN 0 AND 1439),
 end_time INTEGER NOT NULL CHECK(end_time BETWEEN start_time+1 AND 1439),
 break_minutes INTEGER NOT NULL CHECK(break_minutes BETWEEN 0 AND end_time-start_time),
 revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
 created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
 updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
 UNIQUE(employee_id,work_date)
) STRICT;
CREATE INDEX work_day ON time_entries(work_date);
