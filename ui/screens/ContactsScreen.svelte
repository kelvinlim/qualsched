<script lang="ts">
  import { tick, untrack } from "svelte";

  import * as api from "@qualsched/api";
  import { matchesQuery } from "../lib/filter";
  import { maskPhiCell, participantLabel, subjectCodeUnderName } from "../lib/phi";
  import { app } from "../lib/state.svelte";
  import { errorMessage, type ContactView } from "../lib/types";
  import BusyMark from "../components/BusyMark.svelte";
  import ContactEditor from "../components/ContactEditor.svelte";
  import ConfirmDialog from "../components/ConfirmDialog.svelte";
  import {
    asNumber,
    asText,
    compareCells,
    nextSort,
    type Cell,
    type SortDir,
  } from "../lib/sort";

  interface Column {
    key: string;
    label: string;
    /** Value used for both sorting and, unless the cell is special-cased, display. */
    value: (c: ContactView) => Cell;
    mono?: boolean;
  }

  /**
   * Table columns in the order they read best. Header labels for embedded data keep the
   * Qualtrics field names, so they match what the editor and Qualtrics itself show.
   */
  const COLUMNS: Column[] = [
    {
      key: "name",
      label: "Name",
      // Sort key stays the primary line. The subject code is drawn under the
      // name only while PHI is visible, and must not change this order.
      value: (c) => participantLabel(app.hidePhi, sortableName(c), c.extRef, c.contactId),
    },
    // Phone and email are shown side by side rather than picking one by ContactMethod:
    // participants can be on either channel, and a blank cell is itself worth seeing.
    { key: "phone", label: "Phone", mono: true, value: (c) => maskPhiCell(app.hidePhi, c.phone) },
    { key: "email", label: "Email", mono: true, value: (c) => maskPhiCell(app.hidePhi, c.email) },
    { key: "StartDate", label: "StartDate", mono: true, value: (c) => asText(c.embedded.StartDate) },
    { key: "NumDays", label: "NumDays", mono: true, value: (c) => asNumber(c.embedded.NumDays) },
    { key: "TimeSlots", label: "TimeSlots", mono: true, value: (c) => asText(c.embedded.TimeSlots) },
    { key: "TimeZone", label: "TimeZone", mono: true, value: (c) => asText(c.embedded.TimeZone) },
    {
      key: "ContactMethod",
      label: "ContactMethod",
      mono: true,
      value: (c) => asText(c.embedded.ContactMethod),
    },
    {
      key: "SurveysScheduled",
      label: "Scheduled",
      mono: true,
      value: (c) => asNumber(c.embedded.SurveysScheduled),
    },
    { key: "status", label: "Status", value: (c) => c.eligible },
  ];

  let contacts = $state<ContactView[]>([]);
  let selected = $state<Set<string>>(new Set());
  /** null = closed, "new" = adding, otherwise the contact being edited. */
  let editor = $state<ContactView | "new" | null>(null);
  let error = $state("");
  let notice = $state("");
  let busy = $state(false);
  let busyOp = $state(0);
  let loading = $state(false);
  let loadOp = $state(0);
  let pendingRemoval = $state<ContactView | null>(null);
  let confirmRemove = $state(false);
  let sort = $state<{ key: string; dir: SortDir }>({ key: "name", dir: "asc" });
  let query = $state("");
  let editorPanel = $state<HTMLDivElement | null>(null);

  $effect(() => {
    // load() increments loadOp before its first await. Reading that state from
    // this effect subscribed the effect to it, so every fetch started another
    // fetch. Only a project change should reload the mailing list.
    if (app.hasProject) untrack(() => void load());
  });

  // Its own effect rather than a line in load(): Refresh should not wipe what was typed.
  $effect(() => {
    void app.selectedProjectId;
    query = "";
  });

  // Turning Hide PHI on clears any search text or transient notice that could carry a name.
  $effect(() => {
    if (app.hidePhi) {
      query = "";
      notice = "";
    }
  });

  async function load() {
    if (!app.account || !app.project) return;
    // Capture the context so a result that lands after the user switched profiles
    // is discarded instead of showing the old profile's mailing list.
    const accountId = app.account.id;
    const projectId = app.project.id;
    loadOp += 1;
    const op = loadOp;
    loading = true;
    error = "";
    try {
      const next = await api.getContacts(accountId, projectId);
      if (
        op !== loadOp ||
        app.selectedAccountId !== accountId ||
        app.selectedProjectId !== projectId
      ) {
        return;
      }
      contacts = next;
      selected = new Set();
    } catch (e) {
      if (op !== loadOp) return;
      error = errorMessage(e);
    } finally {
      if (op === loadOp) loading = false;
    }
  }

  function toggle(contactId: string) {
    const next = new Set(selected);
    if (next.has(contactId)) next.delete(contactId);
    else next.add(contactId);
    selected = next;
  }

  function toggleAll() {
    const next = new Set(selected);
    // A subset test, not a size comparison: two different sets can be the same size.
    if (matching.length > 0 && matching.every((c) => next.has(c.contactId))) {
      for (const contact of matching) next.delete(contact.contactId);
    } else {
      for (const contact of matching) next.add(contact.contactId);
    }
    selected = next;
  }

  async function save(core: Record<string, string>, embedded: Record<string, string>) {
    if (!app.account || !app.project || editor === null) return;
    const op = ++busyOp;
    busy = true;
    error = "";
    notice = "";
    try {
      if (editor === "new") {
        const created = await api.createContact(
          app.account.id,
          app.project.id,
          core,
          embedded,
        );
        if (op !== busyOp) return;
        contacts = [...contacts, created];
        // Otherwise the notice announces a row the search is hiding.
        query = "";
        notice = `Added ${visibleName(created)} to the mailing list.`;
      } else {
        const updated = await api.updateContact(
          app.account.id,
          app.project.id,
          editor.contactId,
          core,
          embedded,
        );
        if (op !== busyOp) return;
        contacts = contacts.map((c) =>
          c.contactId === updated.contactId ? updated : c,
        );
        notice = `Updated ${visibleName(updated)}.`;
      }
      editor = null;
    } catch (e) {
      if (op !== busyOp) return;
      error = errorMessage(e);
    } finally {
      if (op === busyOp) busy = false;
    }
  }

  function askRemove(contact: ContactView) {
    pendingRemoval = contact;
    confirmRemove = true;
  }

  /** Same path as the Edit control: populate the existing form and bring it into view. */
  async function openEditor(contact: ContactView) {
    editor = contact;
    await tick();
    editorPanel?.scrollIntoView({ behavior: "smooth", block: "start" });
    editorPanel
      ?.querySelector<HTMLElement>("input, select, textarea")
      ?.focus({ preventScroll: true });
  }

  function onRowClick(event: MouseEvent, contact: ContactView) {
    const target = event.target;
    if (!(target instanceof Element)) return;
    // Checkboxes, Edit, and Remove keep their own actions.
    if (target.closest("button, input, a, select, textarea, label")) return;
    void openEditor(contact);
  }

  async function remove() {
    if (!app.account || !app.project || !pendingRemoval) return;
    const target = pendingRemoval;
    const op = ++busyOp;
    busy = true;
    error = "";
    notice = "";
    try {
      const result = await api.deleteContact(
        app.account.id,
        app.project.id,
        target.contactId,
      );
      if (op !== busyOp) return;
      contacts = contacts.filter((c) => c.contactId !== target.contactId);
      const next = new Set(selected);
      next.delete(target.contactId);
      selected = next;
      if (editor !== "new" && editor?.contactId === target.contactId) editor = null;
      const removedLabel = participantLabel(
        app.hidePhi,
        result.contactName || displayName(target),
        target.extRef,
        target.contactId,
      );
      notice =
        result.cancelled > 0
          ? `Removed ${removedLabel} and cancelled ${result.cancelled} pending invitation(s).`
          : `Removed ${removedLabel} from the mailing list.`;
    } catch (e) {
      if (op !== busyOp) return;
      error = errorMessage(e);
    } finally {
      if (op === busyOp) busy = false;
      pendingRemoval = null;
    }
  }

  async function applyDefaults() {
    if (!app.account || !app.project || selectedVisible.length === 0) return;
    const op = ++busyOp;
    busy = true;
    error = "";
    notice = "";
    try {
      const applied = selectedVisible;
      const updated = await api.applyEmbeddedDefaults(
        app.account.id,
        app.project.id,
        applied,
      );
      if (op !== busyOp) return;
      const byId = new Map(updated.map((c) => [c.contactId, c]));
      contacts = contacts.map((c) => byId.get(c.contactId) ?? c);
      notice = `Filled in missing values for ${updated.length} participant(s).`;
      // Drop only what was acted on: anything the search is hiding was never sent.
      const next = new Set(selected);
      for (const id of applied) next.delete(id);
      selected = next;
    } catch (e) {
      if (op !== busyOp) return;
      error = errorMessage(e);
    } finally {
      if (op === busyOp) busy = false;
    }
  }

  /** Natural order, for prose: "Removed Kelvin Lim from the mailing list." */
  function displayName(c: ContactView): string {
    const name = `${c.firstName} ${c.lastName}`.trim();
    return name || c.email || c.phone || c.contactId;
  }

  function visibleName(c: ContactView): string {
    return participantLabel(app.hidePhi, displayName(c), c.extRef, c.contactId);
  }

  /** "Lim, Kelvin" — scannable down a column, and sorts by family name. */
  function sortableName(c: ContactView): string {
    const last = c.lastName.trim();
    const first = c.firstName.trim();
    if (last && first) return `${last}, ${first}`;
    return last || first || c.email || c.phone || c.contactId;
  }

  // Counts the whole mailing list, not the search: this is a statement about who can be
  // scheduled, and scheduling ignores whatever is typed in the search box.
  let eligibleCount = $derived(contacts.filter((c) => c.eligible).length);

  let matching = $derived(
    contacts.filter((c) =>
      app.hidePhi
        ? matchesQuery(query, [c.extRef, c.contactId])
        : // sortableName so a name copied out of the table ("Lim, Kelvin") still matches.
          matchesQuery(query, [c.firstName, c.lastName, sortableName(c), c.phone, c.email, c.extRef]),
    ),
  );

  /** Nothing acts on a row the search is hiding — see the same rule on Distributions. */
  let selectedVisible = $derived(
    matching.filter((c) => selected.has(c.contactId)).map((c) => c.contactId),
  );
  let hiddenSelected = $derived(selected.size - selectedVisible.length);

  let sorted = $derived.by(() => {
    const column = COLUMNS.find((c) => c.key === sort.key);
    if (!column) return matching;
    // Copy first: sort() mutates, and reordering the source array in place would
    // fight the reactive updates that edit and remove make to it.
    return [...matching].sort((a, b) =>
      compareCells(column.value(a), column.value(b), sort.dir),
    );
  });
</script>

<h1>Contacts</h1>
<p class="subtitle">
  Participants in this profile's mailing list, with the embedded data that decides when
  they get invitations.
</p>
{#if error}<div class="banner error">{error}</div>{/if}
{#if notice}<div class="banner ok">{notice}</div>{/if}

<div class="row" style="margin-bottom: 0.85rem;">
  <button class="primary" onclick={() => (editor = "new")} disabled={busy}>
    + Add participant
  </button>
  <button onclick={load} disabled={loading}>
    {#if loading}
      <BusyMark operation={`contacts-${loadOp}`} label="Loading" />
    {:else}
      Refresh
    {/if}
  </button>
  <button onclick={applyDefaults} disabled={busy || selectedVisible.length === 0}>
    Fill in missing values ({selectedVisible.length})
  </button>
  <input
    class="search"
    type="search"
    bind:value={query}
    placeholder={app.hidePhi ? "Search external reference or ID" : "Search name, phone or email"}
    aria-label="Search participants"
  />
  {#if query.trim()}
    <span class="hint" style="margin: 0;">{matching.length} of {contacts.length} shown</span>
  {/if}
  {#if hiddenSelected > 0}
    <span class="hint" style="margin: 0;">
      {hiddenSelected} selected but hidden
      <button class="link" onclick={() => (selected = new Set())}>clear</button>
    </span>
  {/if}
  <span class="spacer"></span>
  <span class="hint">{eligibleCount} of {contacts.length} ready to schedule</span>
</div>

{#if editor !== null}
  <div bind:this={editorPanel}>
    <ContactEditor
      contact={editor === "new" ? null : editor}
      {busy}
      hidePhi={app.hidePhi}
      onsave={save}
      oncancel={() => (editor = null)}
    />
  </div>
{/if}

{#if sorted.length === 0 && !loading}
  <div class="empty">
    {contacts.length === 0
      ? "No participants in this mailing list."
      : "No participants match this search."}
  </div>
{:else}
  <div class="card scroll-x" style="padding: 0;">
    <table>
      <thead>
        <tr>
          <th>
            <input
              type="checkbox"
              checked={matching.length > 0 && selectedVisible.length === matching.length}
              onchange={toggleAll}
              aria-label="Select all participants"
            />
          </th>
          {#each COLUMNS as column (column.key)}
            <th
              aria-sort={sort.key === column.key
                ? sort.dir === "asc"
                  ? "ascending"
                  : "descending"
                : "none"}
            >
              <button class="sort" onclick={() => (sort = nextSort(sort, column.key))}>
                {column.label}
                <span class="arrow" class:on={sort.key === column.key}>
                  {sort.key === column.key && sort.dir === "desc" ? "▼" : "▲"}
                </span>
              </button>
            </th>
          {/each}
          <th></th>
        </tr>
      </thead>
      <tbody>
        {#each sorted as contact (contact.contactId)}
          <!-- svelte-ignore a11y_click_events_have_key_events -->
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <tr
            class="contact-row"
            class:editing={editor !== "new" && editor?.contactId === contact.contactId}
            title="Edit this participant"
            onclick={(event) => onRowClick(event, contact)}
          >
            <td>
              <input
                type="checkbox"
                checked={selected.has(contact.contactId)}
                onchange={() => toggle(contact.contactId)}
                aria-label={`Select ${visibleName(contact)}`}
              />
            </td>
            {#each COLUMNS as column (column.key)}
              {#if column.key === "status"}
                <td class="wrap">
                  {#if contact.eligible}
                    <span class="badge ok">ready</span>
                  {:else}
                    <span class="badge muted" title={contact.skipReason ?? ""}>skipped</span>
                    <div class="hint">{contact.skipReason}</div>
                  {/if}
                </td>
              {:else if column.key === "name"}
                {@const code = subjectCodeUnderName(app.hidePhi, contact.extRef)}
                <td class:mono={app.hidePhi}>
                  {#if code}
                    <div>{column.value(contact) ?? "—"}</div>
                    <div class="subject-code">{code}</div>
                  {:else}
                    {column.value(contact) ?? "—"}
                  {/if}
                </td>
              {:else}
                <td class:mono={column.mono}>
                  {column.value(contact) ?? "—"}
                </td>
              {/if}
            {/each}
            <td>
              <button class="link" onclick={() => void openEditor(contact)}>Edit</button>
              <button
                class="link"
                style="color: var(--danger);"
                onclick={() => askRemove(contact)}
                disabled={busy}
              >
                Remove
              </button>
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
{/if}

<ConfirmDialog
  bind:open={confirmRemove}
  title="Remove this participant?"
  body={pendingRemoval
    ? `${visibleName(pendingRemoval)} will be taken out of this study's mailing list, and any invitations already booked for them but not yet sent will be cancelled first. They stay in your Qualtrics directory, and survey responses they have already submitted are not affected.`
    : ""}
  confirmLabel="Remove"
  danger
  onconfirm={remove}
/>

<style>
  tr.contact-row {
    cursor: pointer;
  }
  tr.contact-row.editing,
  tr.contact-row.editing:hover {
    background: var(--accent-soft);
  }

  /* Subject code under the name. Hidden entirely while Hide PHI is on. */
  .subject-code {
    margin-top: 0.12rem;
    color: var(--muted);
    font-family: ui-monospace, "SF Mono", Menlo, Consolas, monospace;
    font-size: 0.75rem;
    font-weight: 500;
    line-height: 1.25;
  }
</style>
