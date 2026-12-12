<script lang="ts">
  import BusyMark from "./BusyMark.svelte";
  import { sortQualtricsOptions } from "../lib/option-sort";
  import { errorMessage } from "../lib/types";

  interface Option {
    id: string;
    label: string;
    /** Qualtrics name or description; used for sort order, not the displayed label. */
    name?: string;
  }

  let {
    label,
    value = $bindable(""),
    loader,
    placeholder = "Select…",
    disabled = false,
    hint = "",
  }: {
    label: string;
    value: string;
    loader: () => Promise<Option[]>;
    placeholder?: string;
    disabled?: boolean;
    hint?: string;
  } = $props();

  let options = $state<Option[]>([]);
  let loading = $state(false);
  let loadOp = $state(0);
  const markId = Math.random().toString(36).slice(2);
  let error = $state("");
  let loaded = $state(false);

  async function load(force = false) {
    const op = ++loadOp;
    loading = true;
    error = "";
    try {
      const next = await loader();
      // A refresh started after this one has already landed; applying ours now
      // would overwrite the newer list with a stale one.
      if (op !== loadOp) return;
      options = sortQualtricsOptions(next);
      loaded = true;
    } catch (e) {
      if (op !== loadOp) return;
      error = errorMessage(e);
    } finally {
      if (op === loadOp) loading = false;
    }
  }

  // The current value may not be in the list (offline, or an id typed by hand);
  // keep it selectable so opening the form never silently clears a saved setting.
  let valueMissing = $derived(
    value !== "" && loaded && !options.some((o) => o.id === value),
  );
</script>

<div class="field">
  <div class="row" style="justify-content: space-between; margin-bottom: 0.25rem;">
    <label for={`dd-${label}`}>{label}</label>
    <button
      type="button"
      class="link"
      onclick={() => load(true)}
      disabled={disabled || loading}
    >
      {#if loading}
        <BusyMark operation={`${markId}-${loadOp}`} label="Loading" />
      {:else}
        {loaded ? "Refresh" : "Load from Qualtrics"}
      {/if}
    </button>
  </div>

  {#if loaded && !error}
    <select id={`dd-${label}`} bind:value {disabled}>
      <option value="">{placeholder}</option>
      {#if valueMissing}
        <option value={value}>{value} (not in list)</option>
      {/if}
      {#each options as option (option.id)}
        <option value={option.id}>{option.label}</option>
      {/each}
    </select>
  {:else}
    <input
      id={`dd-${label}`}
      type="text"
      bind:value
      {disabled}
      placeholder="Enter the ID, or load the list above"
    />
  {/if}

  {#if error}
    <div class="hint" style="color: var(--danger);">
      Could not load the list: {error} You can still type the ID by hand.
    </div>
  {:else if hint}
    <div class="hint">{hint}</div>
  {/if}
</div>
