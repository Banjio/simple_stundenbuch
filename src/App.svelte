<script lang="ts">
  import { SvelteDate } from "svelte/reactivity";
  import { onMount, tick } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { isTauri } from "@tauri-apps/api/core";
  import { api } from "./api";
  import Reports from "./Reports.svelte";
  let reporting = $state(false);
  import {
    draft,
    duration,
    localDate,
    preview,
    type Day,
    type Employee,
    type Draft,
  } from "./book";
  let date = $state(localDate()),
    staff = $state(false),
    archive = $state(false);
  let people = $state<Employee[]>([]),
    day = $state<Day>({ date: localDate(), rows: [], total: 0 }),
    forms = $state<Draft[]>([]);
  let loading = $state(true),
    busy = $state(false),
    error = $state(""),
    failed = $state(false),
    status = $state(""),
    conflict = $state(false);
  let dialog: HTMLDialogElement;
  let mode = $state<"edit" | "archive" | "leave">("edit"),
    person = $state<Employee>(),
    first = $state(""),
    last = $state(""),
    problem = $state("");
  let next: () => void = () => {},
    sequence = 0;
  const fields = ["start", "end", "pause"] as const;
  const labels = { start: "Beginn", end: "Ende", pause: "Pause (Min.)" };
  let lines = $derived(
    day.rows.map(({ employee, entry }, i) => {
      const form = forms[i],
        initial = draft(entry);
      return {
        employee,
        entry,
        form,
        ...preview(form, !!entry),
        changed: fields.some((k) => form[k] !== initial[k]),
      };
    }),
  );
  let changed = $derived(lines.filter((l) => l.changed)),
    invalid = $derived(lines.some((l) => l.error));
  let total = $derived(
    changed.length ? lines.reduce((n, l) => n + (l.net ?? 0), 0) : day.total,
  );
  let visible = $derived(people.filter((p) => p.active !== archive));
  function name(p: Employee) {
    const all = staff ? people : day.rows.map((l) => l.employee);
    return (
      p.firstName +
      " " +
      p.lastName +
      (all.some(
        (v) =>
          v.id !== p.id &&
          v.firstName === p.firstName &&
          v.lastName === p.lastName,
      )
        ? " · " + p.id
        : "")
    );
  }
  function accept(d: Day) {
    day = d;
    forms = d.rows.map((r) => draft(r.entry));
    error = "";
    conflict = false;
  }
  async function load(toStaff = staff, target = date) {
    reporting = false;
    const request = ++sequence;
    loading = true;
    failed = false;
    error = "";
    status = "";
    staff = toStaff;
    date = target;
    try {
      if (staff) {
        const result = await api.people();
        if (request === sequence) people = result;
      } else {
        const result = await api.day(target);
        if (request === sequence) accept(result);
      }
    } catch {
      if (request === sequence) {
        failed = true;
        error = "Daten konnten nicht geladen werden.";
      }
    } finally {
      if (request === sequence) loading = false;
    }
  }
  function navigate(action: () => void) {
    if (busy || dialog.open) return;
    if (!staff && changed.length) {
      next = action;
      mode = "leave";
      dialog.showModal();
    } else action();
  }
  function move(n: number) {
    const d = new SvelteDate(date + "T12:00:00");
    d.setDate(d.getDate() + n);
    const v = localDate(d);
    if (v.length === 10 && !v.startsWith("0000"))
      navigate(() => load(false, v));
  }
  onMount(() => {
    load();
    if (isTauri()) {
      const win = getCurrentWindow();
      const off = win.onCloseRequested((e) => {
        e.preventDefault();
        navigate(() => win.destroy());
      });
      return () => {
        void off.then((fn) => fn());
      };
    }
  });
  async function save(leave = false) {
    if (busy || !changed.length) return;
    if (leave) dialog.close();
    if (invalid) {
      document.querySelector<HTMLInputElement>("[aria-invalid=true]")?.focus();
      return;
    }
    busy = true;
    status = "";
    error = "";
    try {
      const result = await api.save(
        date,
        changed.map(({ employee, form, entry }) => ({
          employeeId: employee.id,
          start: form.start,
          end: form.end,
          breakMinutes: Number(form.pause),
          expectedRevision: entry?.revision ?? null,
        })),
      );
      accept(result);
      status = "Alle Stunden gespeichert.";
      if (leave) next();
    } catch (e) {
      conflict = e === "conflict";
      error = conflict
        ? "Daten wurden inzwischen geändert. Zum Neuladen Entwurf verwerfen."
        : "Speichern fehlgeschlagen. Entwurf bleibt erhalten.";
    } finally {
      busy = false;
    }
  }
  async function edit(p?: Employee, remove = false) {
    person = p;
    mode = remove ? "archive" : "edit";
    first = p?.firstName ?? "";
    last = p?.lastName ?? "";
    problem = "";
    await tick();
    dialog.showModal();
  }
  async function submit(e: SubmitEvent) {
    e.preventDefault();
    if (busy) return;
    if (!first.trim() || !last.trim()) {
      problem = "Vor- und Nachname sind erforderlich.";
      document.getElementById(!first.trim() ? "first" : "last")?.focus();
      return;
    }
    busy = true;
    problem = "";
    try {
      await api.put({
        ...person,
        firstName: first.trim(),
        lastName: last.trim(),
        active: mode !== "archive",
      });
      dialog.close();
      archive = false;
      await load();
    } catch (e) {
      switch (e) {
        case "conflict":
          problem =
            "Daten geändert. Bitte abbrechen und Mitarbeiter erneut öffnen.";
          break;
        case "busy":
          problem = "Die Datenbank ist belegt. Bitte gleich erneut speichern.";
          break;
        case "readOnly":
          problem =
            "Die Datenbank ist schreibgeschützt. Bitte Schreibzugriff auf den Datenordner prüfen.";
          break;
        case "invalid":
          problem = "Bitte Vor- und Nachname auf ungültige Zeichen prüfen.";
          break;
        default:
          problem =
            "Speichern fehlgeschlagen. Bitte prüfen, ob der lokale Datenordner verfügbar ist.";
      }
    } finally {
      busy = false;
    }
  }
</script>

<header>
  <nav>
    <strong
      ><svg width="32" height="32" viewBox="0 0 32 32" aria-hidden="true"
        ><rect width="32" height="32" rx="9" fill="#8ce5c5" /><path
          d="M16 6v11l7 4"
          stroke="#142f39"
          stroke-width="3"
          fill="none"
          stroke-linecap="round"
        /></svg
      >Stundenbuch</strong
    >
    <button
      class:selected={!staff && !reporting}
      onclick={() => (staff || reporting) && navigate(() => load(false))}
      >Stundenerfassung</button
    >
    <button class:selected={staff} onclick={() => navigate(() => load(true))}
      >Mitarbeiter</button
    >
    <button
      class:selected={reporting}
      onclick={() =>
        navigate(() => {
          sequence++;
          staff = false;
          reporting = true;
        })}>Auswertungen</button
    >
  </nav>
</header>
<main>
  {#if reporting}
    <Reports initial={date} bind:busy />
  {:else}
    <section class="bar">
      <h1>{staff ? "Mitarbeiter" : "Stundenerfassung"}</h1>
      {#if staff}<button
          class="primary"
          onclick={() => edit()}
          disabled={loading || failed}>＋ Mitarbeiter anlegen</button
        >
      {:else}
        <div class="dates">
          <button aria-label="Vortag" onclick={() => move(-1)}>‹</button>
          <div class="calendar">
            <span aria-hidden="true"
              >{new Intl.DateTimeFormat("de-DE", {
                weekday: "short",
                day: "2-digit",
                month: "2-digit",
                year: "numeric",
              }).format(new SvelteDate(date + "T12:00:00"))}</span
            ><input
              aria-label="Arbeitstag"
              type="date"
              min="0001-01-01"
              max="9999-12-31"
              value={date}
              onchange={(e) => {
                const el = e.currentTarget,
                  v = el.value;
                el.value = date;
                if (v && v !== date && v.length === 10)
                  navigate(() => load(false, v));
              }}
            />
          </div>
          <button aria-label="Folgetag" onclick={() => move(1)}>›</button>
          <button
            onclick={() =>
              date !== localDate() && navigate(() => load(false, localDate()))}
            >Heute</button
          >
        </div>
      {/if}
    </section>
    {#if loading}<p role="status">Daten werden geladen …</p>
    {:else if failed}<div role="alert">
        {error} <button onclick={() => load()}>Erneut versuchen</button>
      </div>
    {:else if staff}
      <div class="panel">
        <div class="tabs">
          {#each [false, true] as a (a)}<button
              aria-pressed={a === archive}
              onclick={() => (archive = a)}
              >{a ? "Archiviert" : "Aktiv"} ({people.filter(
                (p) => p.active !== a,
              ).length})</button
            >{/each}
        </div>
        {#each visible as p (p.id)}<div class="person">
            <b>{name(p)}</b>{#if p.active}<button onclick={() => edit(p)}
                >Bearbeiten</button
              ><button onclick={() => edit(p, true)}>Archivieren</button>{/if}
          </div>
        {:else}<p class="empty">
            Keine {archive ? "archivierten" : "aktiven"} Mitarbeiter.
          </p>{/each}
      </div>
    {:else if !lines.length}
      <div class="panel empty">
        <h2>Keine Mitarbeiter für diesen Tag</h2>
        <p>Lege eine Person an, um ihre Stunden einzutragen.</p>
        <button class="primary" onclick={() => edit()}
          >Ersten Mitarbeiter anlegen</button
        >
      </div>
    {:else}
      <div class="panel book">
        <div class="row heading">
          <span>Mitarbeiter</span><span>Beginn</span><span>Ende</span><span
            >Pause (Min.)</span
          ><span>Netto</span>
        </div>
        {#each lines as line, i (line.employee.id)}
          <div class="row" class:changed={line.changed}>
            <b
              >{name(line.employee)}{#if !line.employee.active}<small
                  >Archiviert</small
                >{/if}</b
            >
            {#each fields as k (k)}
              <label
                ><span>{labels[k]}</span><input
                  aria-label={labels[k] + " " + name(line.employee)}
                  aria-invalid={line.field === k}
                  aria-describedby={line.error ? "error" + i : undefined}
                  disabled={busy}
                  placeholder={k === "pause" ? "0" : "HH:MM"}
                  inputmode={k === "pause" ? "numeric" : "text"}
                  bind:value={forms[i][k]}
                  oninput={() => (status = "")}
                /></label
              >
            {/each}
            <strong>{line.net === null ? "—" : duration(line.net)}</strong>
            {#if line.error}<small class="error" id={"error" + i}
                >{line.error}</small
              >{/if}
          </div>
        {/each}
      </div>
      <footer>
        <div>
          {invalid ? "Zwischensumme gültiger Zeilen" : "Tagessumme"}<strong
            >{duration(total)} Std.</strong
          >
        </div>
        <div role="status">
          {error ||
            status ||
            (changed.length
              ? changed.length + " ungespeichert"
              : "")}{#if conflict}<button onclick={() => navigate(() => load())}
              >Neu laden</button
            >{/if}
        </div>
        <button
          class="primary"
          disabled={!changed.length || busy || invalid}
          onclick={() => save()}
          >{busy
            ? "Speichert …"
            : error && !conflict
              ? "Erneut versuchen"
              : "Alle Stunden speichern"}</button
        >
      </footer>
    {/if}
  {/if}
</main>
<dialog
  bind:this={dialog}
  aria-labelledby="title"
  oncancel={(e) => {
    if (busy) e.preventDefault();
  }}
>
  {#if mode === "leave"}<h2 id="title">Ungespeicherte Änderungen</h2>
    <p>Stunden vor dem Verlassen speichern?</p>
    <div class="actions">
      <button onclick={() => dialog.close()}>Abbrechen</button><button
        onclick={() => {
          dialog.close();
          accept(day);
          next();
        }}>Verwerfen</button
      ><button
        class="primary"
        disabled={invalid || conflict}
        onclick={() => save(true)}>Speichern</button
      >
    </div>
  {:else}
    <form onsubmit={submit}>
      <h2 id="title">
        {mode === "archive"
          ? "Mitarbeiter archivieren?"
          : person
            ? "Mitarbeiter bearbeiten"
            : "Mitarbeiter anlegen"}
      </h2>
      {#if mode === "archive" && person}<p>
          {name(person)} wird für neue Einträge ausgeblendet. Bisherige Stunden bleiben
          erhalten.
        </p>
      {:else}<label
          >Vorname<input
            id="first"
            maxlength="100"
            bind:value={first}
            disabled={busy}
          /></label
        ><label
          >Nachname<input
            id="last"
            maxlength="100"
            bind:value={last}
            disabled={busy}
          /></label
        >{/if}
      {#if problem}<p role="alert">{problem}</p>{/if}
      <div class="actions">
        <button type="button" disabled={busy} onclick={() => dialog.close()}
          >Abbrechen</button
        ><button class="primary" disabled={busy}
          >{mode === "archive" ? "Archivieren" : "Speichern"}</button
        >
      </div>
    </form>
  {/if}
</dialog>
