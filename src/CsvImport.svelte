<script lang="ts">
  import { tick } from "svelte";
  import { api, type CsvPreview, type Decision } from "./api";
  let {
    busy = $bindable(),
    close,
    refresh,
  }: {
    busy: boolean;
    close: () => void;
    refresh: () => Promise<void>;
  } = $props();
  let view = $state<CsvPreview | null>(null),
    message = $state(""),
    error = $state("");
  let heading: HTMLHeadingElement;
  export async function cancel() {
    if (view) await run("cancel");
    else close();
  }
  async function run(action: Decision | "template" | "choose") {
    if (busy) return;
    busy = true;
    message = error = "";
    try {
      if (action === "template") {
        const path = await api.template();
        message = path
          ? "Vorlage gespeichert unter " + path
          : "Speichern abgebrochen.";
      } else if (action === "choose") {
        view = await api.csv();
        if (!view) message = "Dateiauswahl abgebrochen.";
      } else if (view) {
        const old = view;
        view = await api.finishCsv(old.token, action);
        if (action === "cancel") {
          close();
          return;
        }
        if (view)
          message =
            "Buchungen wurden inzwischen geändert. Bitte erneut prüfen.";
        else {
          message =
            "Import abgeschlossen. " +
            old.added +
            " neu, " +
            (action === "overwrite" ? old.conflicts.length : 0) +
            " überschrieben, " +
            (action === "ignore" ? old.conflicts.length : 0) +
            " ignoriert, " +
            old.identical +
            " identisch.";
          await refresh();
        }
      }
    } catch (e) {
      if (
        typeof e === "object" &&
        e &&
        "message" in e &&
        typeof e.message === "string"
      )
        error = e.message;
      else if (action === "template")
        error =
          "Vorlage konnte nicht gespeichert werden. Bitte einen freien Dateinamen wählen.";
      else if (e === "busy")
        error = "Datenbank belegt. Bitte erneut versuchen.";
      else
        error =
          "Import fehlgeschlagen. Bitte Datei und Datenbankzugriff prüfen.";
      if (action === "cancel" || e === "conflict") view = null;
    } finally {
      busy = false;
      await tick();
      heading?.focus();
      heading?.closest("dialog")?.scrollTo(0, 0);
    }
  }
</script>

<h2 id="title" tabindex="-1" bind:this={heading}>
  {view ? "Import prüfen" : "Arbeitszeiten importieren"}
</h2>
{#if error}<p role="alert">{error}</p>{/if}
<p role="status">{busy ? "Bitte warten …" : message}</p>
{#if view}
  <p>
    {view.added} neu · {view.identical} identisch · {view.conflicts.length} abweichend
  </p>
  {#if view.conflicts.length}
    {#each view.conflicts as row (row.line)}
      <article>
        <strong>Zeile {row.line} · {row.person}</strong>
        <div>{row.date}</div>
        <div class="comparison">
          {#each [row.before, row.after] as h, i (i)}
            <div>
              <b>{i ? "CSV" : "Gespeichert"}</b><br />{h.start}–{h.end}<br
              />{h.breakMinutes} min Pause
            </div>
          {/each}
        </div>
      </article>
    {/each}
    <p>Wie möchtest du mit den angezeigten Konflikten umgehen?</p>
    <p>
      Überschreiben und Ignorieren gelten für alle Konflikte. In beiden Fällen
      werden neue Buchungen gespeichert. Abbrechen verwirft den gesamten Import.
    </p>
  {/if}
  <div class="actions">
    <button disabled={busy} onclick={cancel}>Abbrechen</button>
    {#if view.conflicts.length}
      <button disabled={busy} onclick={() => run("ignore")}>Ignorieren</button>
      <button class="danger" disabled={busy} onclick={() => run("overwrite")}
        >Überschreiben</button
      >
    {:else}
      <button class="primary" disabled={busy} onclick={() => run("add")}
        >Import bestätigen</button
      >
    {/if}
  </div>
{:else}
  <p>
    Die Mitarbeiter-ID findest du unter „Mitarbeiter“. Nachname, Vorname und
    Adresse sind optional. Wenn du sie einträgst, müssen sie zur ID passen. Der
    Import ändert nur Arbeitszeiten.
  </p>
  <button disabled={busy} onclick={() => run("template")}
    >CSV-Vorlage herunterladen</button
  >
  <p>
    Je Person und Tag eine Zeile. Verwende JJJJ-MM-TT für das Arbeitsdatum,
    HH:MM für Beginn und Ende und ganze Minuten für die Pause.
  </p>
  <code>2026-03-16;Muster;Test;Testweg 1;07:00;16:00;60;1</code>
  <p>
    CSV mit Semikolon und UTF-8, bis 4 MiB und 10 000 Buchungen. Vor dem
    Speichern siehst du eine Vorschau.
  </p>
  <div class="actions">
    <button disabled={busy} onclick={cancel}>Schließen</button>
    <button class="primary" disabled={busy} onclick={() => run("choose")}
      >CSV auswählen</button
    >
  </div>
{/if}

<style>
  .comparison {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 6px;
    margin: 12px 0;
  }
  .comparison div,
  code {
    display: block;
    background: #edf5f4;
    padding: 8px;
    border-radius: 6px;
  }
  .comparison div + div {
    background: #d7f6ea;
  }
  p,
  article,
  code {
    overflow-wrap: anywhere;
  }
  h2:focus {
    outline: none;
  }
</style>
