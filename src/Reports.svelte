<script lang="ts">
  import { untrack } from "svelte";
  import { api, type Filter, type Report } from "./api";
  import { duration, type Employee } from "./book";
  let { initial, busy = $bindable() }: { initial: string; busy: boolean } =
    $props();
  const options = {
    day: "Tag",
    week: "Woche",
    month: "Monat",
    year: "Jahr",
    custom: "Freier Zeitraum",
  };
  let period = $state<Filter["period"]>("month");
  let anchor = $state(untrack(() => initial)),
    end = $state(untrack(() => initial)),
    employee = $state("");
  let people = $state<Employee[]>([]),
    report = $state<Report>(),
    refresh = $state(0);
  let warning = $state(""),
    message = $state(""),
    stale = $state(false);
  let filter = $derived<Filter>({
    period,
    anchor,
    end: period === "custom" ? end : anchor,
    employeeId: employee || null,
  });
  let count = $derived(
    report?.groups.reduce((n, g) => n + g.entries.length, 0) ?? 0,
  );
  let invalid = $derived(
    !filter.anchor ||
      !filter.end ||
      filter.anchor.length !== 10 ||
      filter.end.length !== 10
      ? "Bitte ein vollständiges Datum wählen."
      : filter.end < filter.anchor
        ? "Das Enddatum liegt vor dem Beginn."
        : "",
  );
  const fmt = (s: string) => s.split("-").reverse().join(".");
  function label(p: Employee) {
    const duplicate = people.some(
      (q) =>
        q.id !== p.id &&
        p.firstName === q.firstName &&
        p.lastName === q.lastName,
    );
    return (
      p.firstName +
      " " +
      p.lastName +
      (duplicate ? " · " + p.id : "") +
      (p.active ? "" : " (archiviert)")
    );
  }
  $effect(() => {
    let current = true;
    const query = filter;
    void refresh;
    report = undefined;
    warning = "";
    message = "";
    stale = false;
    if (invalid) return;
    Promise.all([api.people(), api.report(query)])
      .then(([staff, data]) => {
        if (current) {
          people = staff;
          report = data;
        }
      })
      .catch(() => {
        if (current) warning = "Auswertung konnte nicht geladen werden.";
      });
    return () => {
      current = false;
    };
  });
  async function download(format: "csv" | "xlsx") {
    if (!report?.groups.length || busy || stale) return;
    busy = true;
    message = "";
    try {
      const path = await api.exportReport(filter, report, format);
      message = path ? "Gespeichert unter " + path : "Export abgebrochen.";
    } catch (e) {
      stale = e === "conflict";
      message = stale
        ? "Die Einträge haben sich geändert. Bitte Auswertung neu laden."
        : "Export fehlgeschlagen. Bitte einen freien Dateinamen mit passender Endung und einen beschreibbaren Ordner wählen.";
    } finally {
      busy = false;
    }
  }
</script>

<div class="bar">
  <h1>Auswertungen</h1>
  <div class="exports">
    <button
      disabled={busy || stale || !report?.groups.length}
      onclick={() => download("csv")}>CSV exportieren</button
    >
    <button
      class="primary"
      disabled={busy || stale || !report?.groups.length}
      onclick={() => download("xlsx")}>Excel exportieren</button
    >
  </div>
</div>
<fieldset disabled={busy} class="panel">
  <label
    >Zeitraum<select bind:value={period}
      >{#each Object.entries(options) as [key, title] (key)}<option value={key}
          >{title}</option
        >{/each}</select
    ></label
  >
  <label
    >{period === "custom"
      ? "Von"
      : period === "day"
        ? "Datum"
        : "Bezugsdatum"}<span class="calendar">
      <span aria-hidden="true">{fmt(anchor) || "TT.MM.JJJJ"}</span><input
        type="date"
        min="0001-01-01"
        max="9999-12-31"
        bind:value={anchor}
      /></span
    ></label
  >
  {#if period === "custom"}<label
      >Bis<span class="calendar"
        ><span aria-hidden="true">{fmt(end) || "TT.MM.JJJJ"}</span><input
          type="date"
          min="0001-01-01"
          max="9999-12-31"
          bind:value={end}
        /></span
      ></label
    >{/if}
  <label
    >Mitarbeiter<select bind:value={employee}
      ><option value="">Alle Mitarbeiter</option
      >{#each people as p (p.id)}<option value={p.id}>{label(p)}</option
        >{/each}</select
    ></label
  >
</fieldset>
{#if invalid}<p role="alert">{invalid}</p>
{:else if warning}<p role="alert">
    {warning} <button onclick={() => refresh++}>Erneut versuchen</button>
  </p>
{:else if report}
  <div class="summary" role="status">
    <div>
      <b
        >{fmt(report.start)}{report.start !== report.end
          ? " – " + fmt(report.end)
          : ""}</b
      >
      <div>
        {report.groups.length} Mitarbeiter · {count}
        {count === 1 ? "Eintrag" : "Einträge"}
      </div>
    </div>
    <div>Netto gesamt<strong>{duration(report.total)} Std.</strong></div>
  </div>
  {#if message || busy}<p role="status">
      {busy ? "Export läuft …" : message}
      {#if stale}<button onclick={() => refresh++}>Neu laden</button>{/if}
    </p>{/if}
  <section class="panel">
    {#each report.groups as g (g.id)}
      <details open={report.groups.length === 1}>
        <summary
          ><span
            >{g.name}{#if people.filter((p) => p.firstName + " " + p.lastName === g.name).length > 1}
              · {g.id}{/if}{#if g.archived}<small>Archiviert</small>{/if}</span
          ><span
            >{g.entries.length} {g.entries.length === 1 ? "Tag" : "Tage"}</span
          ><b>{duration(g.total)} Std.</b></summary
        >
        <table aria-label={"Stunden von " + g.name}>
          <thead
            ><tr
              ><th>Datum</th><th>Beginn</th><th>Ende</th><th>Pause</th><th
                >Netto</th
              ></tr
            ></thead
          >
          <tbody
            >{#each g.entries as e (e.date)}<tr
                ><td>{fmt(e.date)}</td><td>{e.start}</td><td>{e.end}</td><td
                  >{e.pause} min</td
                ><td>{duration(e.net)}</td></tr
              >{/each}</tbody
          >
        </table>
      </details>
    {:else}<p class="empty">
        Keine gespeicherten Arbeitszeiten für diese Auswahl.
      </p>{/each}
  </section>
{:else}<p role="status">Auswertung wird geladen …</p>{/if}

<style>
  .calendar {
    display: block;
    width: 100%;
    margin-top: 5px;
    font-size: 16px;
    font-weight: 400;
    color: #172f39;
  }
  .calendar span {
    justify-items: start;
    padding-left: 13px;
    border: 1px solid #abbfc3;
    border-radius: 8px;
  }
  .calendar span::after {
    content: "▾";
    position: absolute;
    right: 12px;
  }
  .calendar input {
    margin: 0;
  }
  .exports,
  fieldset,
  .summary {
    display: flex;
    align-items: center;
    gap: 12px;
    flex-wrap: wrap;
  }
  fieldset {
    min-width: 0;
    margin: 0;
    padding: 20px;
    border: 0;
  }
  label {
    flex: 1 1 152px;
    min-width: 0;
    font-size: 14px;
    color: #405860;
    font-weight: 600;
  }
  label:last-child {
    flex-grow: 2;
  }
  select,
  input {
    display: block;
    width: 100%;
    margin-top: 5px;
    font-weight: 400;
    color: #172f39;
    font-size: 16px;
  }
  .summary {
    background: #daf2ea;
    color: #005447;
    justify-content: space-between;
    margin: 18px 0;
    padding: 20px;
    border-radius: 12px;
    font-size: 14px;
  }
  .summary b {
    font-size: 18px;
  }

  .summary > div + div {
    text-align: right;
    font-weight: 600;
  }
  strong {
    font-size: 24px;
    display: block;
  }
  details + details {
    border-top: 1px solid #dfe9e9;
  }
  summary {
    display: grid;
    grid-template-columns: 16px minmax(0, 1fr) auto minmax(110px, auto);
    align-items: center;
    gap: 12px;
    padding: 18px 22px;
    cursor: pointer;
    font-weight: 600;
    overflow-wrap: anywhere;
  }
  summary::-webkit-details-marker {
    display: none;
  }
  summary:before {
    content: "›";
    font-size: 23px;
    color: #00695c;
    text-align: center;
  }
  details[open] summary:before {
    transform: rotate(90deg);
  }
  summary:focus-visible {
    outline-offset: -3px;
  }
  summary span + span {
    font-size: 14px;
    color: #506670;
    font-weight: 400;
  }
  summary b {
    text-align: right;
    color: #00695c;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 15px;
    text-align: right;
  }
  th,
  td {
    padding: 10px 22px;
    border-top: 1px solid #eff4f4;
  }
  th {
    background: #f5f8f8;
    color: #405860;
  }
  th:first-child,
  td:first-child {
    text-align: left;
  }
  @media (max-width: 600px) {
    .exports {
      width: 100%;
      gap: 6px;
    }
    .exports button {
      flex: 1;
      padding: 8px 3px;
      font-size: 14px;
    }
    fieldset,
    .summary {
      padding: 14px;
    }
    .summary b {
      font-size: 15px;
    }
    summary {
      padding: 12px;
      grid-template-columns: 12px 1fr auto;
      gap: 3px 8px;
    }
    summary span + span {
      grid-column: 2;
    }
    summary b {
      grid-area: 1/3/3/4;
    }
    th,
    td {
      padding: 10px 4px;
      font-size: clamp(11px, 3.3vw, 14px);
    }
  }
</style>
