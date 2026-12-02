<script>
  /** @type {{ legend: string, searchLabel: string, placeholder?: string, value?: string, options: import("svelte").Snippet }} */
  let {
    legend,
    searchLabel,
    placeholder = "",
    value = $bindable(),
    options,
  } = $props();
</script>

<fieldset>
  <legend>{legend}</legend>
  <label class="search-label">
    <span>{searchLabel}</span>
    <input type="search" bind:value {placeholder} />
  </label>
  <div class="options">
    {@render options()}
  </div>
</fieldset>

<style>
  fieldset {
    min-width: 0;
    margin: 0;
    padding: var(--space-2) var(--space-3);
    border: var(--border-default);
    border-radius: var(--radius-md);
  }
  legend {
    padding: 0 var(--space-1);
    font-weight: 600;
  }
  .search-label {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    margin-bottom: var(--space-2);
    font-size: var(--font-size-sm);
  }
  .search-label input {
    box-sizing: border-box;
    width: 100%;
    min-width: 0;
  }
  .options {
    display: flex;
    flex-direction: column;
    min-width: 0;
    max-height: 12rem;
    overflow-y: auto;
  }
  fieldset :global(.option) {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-1) 0;
    cursor: pointer;
  }
  fieldset :global(.option input[type="checkbox"]) {
    width: 13px;
    height: 13px;
    flex: 0 0 13px;
  }
  fieldset :global(.option input:indeterminate) {
    appearance: none;
    border: 1px solid var(--focus-color);
    border-radius: 0.2rem;
    background-color: var(--focus-color);
    background-image: linear-gradient(
      var(--surface-color),
      var(--surface-color)
    );
    background-repeat: no-repeat;
    background-position: center;
    background-size: 60% 3px;
  }
  fieldset :global(.muted) {
    color: var(--text-muted-color);
    font-size: var(--font-size-sm);
  }
  fieldset :global(.search-empty-message) {
    margin: var(--space-2) 0;
  }
</style>
