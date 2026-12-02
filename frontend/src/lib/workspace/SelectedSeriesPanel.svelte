<script>
  import deleteIcon from "#lib/assets/icons/delete.svg";

  /** @typedef {{ key: string, label: string, removeLabel: string, status?: string, error?: string, statusMessage?: string, [key: string]: any }} SeriesRow */
  /** @type {{ rows: SeriesRow[], emptyMessage: string, resetDisabled: boolean, onremove: (row: SeriesRow) => void, onretry?: (row: SeriesRow) => void, onreset: () => void, open?: boolean }} */
  let {
    rows,
    emptyMessage,
    resetDisabled,
    onremove,
    onretry,
    onreset,
    open = $bindable(),
  } = $props();
</script>

<details class="added-items" bind:open>
  <summary>
    <h2>
      選択中の系列 <span aria-live="polite" aria-atomic="true"
        >{rows.length}系列</span
      >
    </h2>
  </summary>
  <fieldset class="selected-list">
    <legend>選択中の系列</legend>
    {#if rows.length > 0}
      <ul>
        {#each rows as row (row.key)}
          <li>
            <span>{row.label}</span>
            {#if row.status === "loading"}
              <span class="muted" role="status">取得中…</span>
            {:else if row.status === "error"}
              <span class="error" role="alert"
                >{row.error ?? "データを取得できませんでした"}</span
              >
              {#if onretry}
                <button type="button" onclick={() => onretry(row)}
                  >再試行</button
                >
              {/if}
            {:else if row.status === "empty"}
              <span class="muted" role="status">該当データなし</span>
            {:else if row.statusMessage}
              <span class="muted" role="status">{row.statusMessage}</span>
            {/if}
            <button
              type="button"
              class="icon-button"
              aria-label={row.removeLabel}
              onclick={() => onremove(row)}
              ><img src={deleteIcon} alt="" aria-hidden="true" /></button
            >
          </li>
        {/each}
      </ul>
    {:else}
      <p class="empty-comparison">{emptyMessage}</p>
    {/if}
  </fieldset>
  <button
    type="button"
    onclick={onreset}
    class="reset-button"
    disabled={resetDisabled}
  >
    すべて消去
  </button>
</details>

<style>
  .muted {
    color: var(--text-muted-color);
    font-size: var(--font-size-sm);
  }
  .error {
    color: var(--error-color, #a00);
  }
</style>
