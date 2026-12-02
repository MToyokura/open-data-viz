<script>
  import SearchableFieldset from "#lib/workspace/SearchableFieldset.svelte";
  import { buildItemDisplayHierarchy } from "./utils/itemDisplayHierarchy.js";

  /** @typedef {{ code: string, name: string, level?: string, parentCode?: string }} Item */
  /** @typedef {{ code: string, name: string }} Region */
  /** @typedef {{ itemCode: string, areaCode: string }} SelectedCombination */
  /** @type {{ items: Item[], regions: Region[], selectedItemCodes: string[], selectedAreaCodes: string[], excludedCombinationKeys: string[], selectedCombinations: SelectedCombination[] }} */
  let {
    items,
    regions,
    selectedItemCodes = $bindable(),
    selectedAreaCodes = $bindable(),
    excludedCombinationKeys = $bindable(),
    selectedCombinations,
  } = $props();
  let itemQuery = $state("");
  let regionQuery = $state("");
  let displayItems = $derived(buildItemDisplayHierarchy(items));
  let filteredItems = $derived(
    displayItems.filter((item) => item.name.includes(itemQuery.trim())),
  );
  let filteredRegions = $derived(
    regions.filter((region) => region.name.includes(regionQuery.trim())),
  );

  /** @param {string} itemCode */
  function itemIsSelected(itemCode) {
    return (
      selectedAreaCodes.length > 0 &&
      selectedCombinations.filter((entry) => entry.itemCode === itemCode)
        .length === selectedAreaCodes.length
    );
  }

  /** @param {string} itemCode */
  function itemIsPartial(itemCode) {
    const count = selectedCombinations.filter(
      (entry) => entry.itemCode === itemCode,
    ).length;
    return count > 0 && count < selectedAreaCodes.length;
  }

  /** @param {string} areaCode */
  function areaIsSelected(areaCode) {
    return (
      selectedItemCodes.length > 0 &&
      selectedCombinations.filter((entry) => entry.areaCode === areaCode)
        .length === selectedItemCodes.length
    );
  }

  /** @param {string} areaCode */
  function areaIsPartial(areaCode) {
    const count = selectedCombinations.filter(
      (entry) => entry.areaCode === areaCode,
    ).length;
    return count > 0 && count < selectedItemCodes.length;
  }

  /** @param {string[]} values @param {string} value @param {boolean} checked */
  function toggle(values, value, checked) {
    return checked
      ? [...new Set([...values, value])]
      : values.filter((entry) => entry !== value);
  }
</script>

<div class="selector-group">
  <SearchableFieldset
    legend="品目（複数選択可）"
    searchLabel="品目を検索"
    bind:value={itemQuery}
    placeholder="例：食料"
  >
    {#snippet options()}
      {#each filteredItems as item (item.code)}
        <label
          class="option"
          style:padding-left={`calc(${item.displayDepth} * 0.65rem)`}
        >
          <input
            type="checkbox"
            checked={itemIsSelected(item.code)}
            onchange={(event) => {
              selectedItemCodes = toggle(
                selectedItemCodes,
                item.code,
                event.currentTarget.checked,
              );
              if (event.currentTarget.checked) {
                excludedCombinationKeys = excludedCombinationKeys.filter(
                  (key) => !key.startsWith(`${item.code}:`),
                );
              }
            }}
            indeterminate={itemIsPartial(item.code)}
            aria-checked={itemIsPartial(item.code)
              ? "mixed"
              : itemIsSelected(item.code)}
          />
          {item.name}
        </label>
      {:else}
        <p class="muted search-empty-message">該当する品目がありません。</p>
      {/each}
    {/snippet}
  </SearchableFieldset>

  <SearchableFieldset
    legend="地域（複数選択可）"
    searchLabel="地域を検索"
    bind:value={regionQuery}
    placeholder="例：全国"
  >
    {#snippet options()}
      {#each filteredRegions as region (region.code)}
        <label class="option">
          <input
            type="checkbox"
            checked={areaIsSelected(region.code)}
            onchange={(event) => {
              selectedAreaCodes = toggle(
                selectedAreaCodes,
                region.code,
                event.currentTarget.checked,
              );
              if (event.currentTarget.checked) {
                excludedCombinationKeys = excludedCombinationKeys.filter(
                  (key) => !key.endsWith(`:${region.code}`),
                );
              }
            }}
            indeterminate={areaIsPartial(region.code)}
            aria-checked={areaIsPartial(region.code)
              ? "mixed"
              : areaIsSelected(region.code)}
          />
          {region.name}
        </label>
      {:else}
        <p class="muted search-empty-message">該当する地域がありません。</p>
      {/each}
    {/snippet}
  </SearchableFieldset>
</div>

<style>
  .selector-group {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
</style>
