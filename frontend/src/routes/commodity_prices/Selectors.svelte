<script>
  import SearchableFieldset from "#lib/workspace/SearchableFieldset.svelte";
  /** @typedef {import("./constants/types.js").AreaLookup} AreaLookup */
  /** @typedef {import("./constants/types.js").Cat02Lookup} Cat02Lookup */
  /** @typedef {{ cat02Code: string, areaCode: string }} Combination */
  /** @type {{ cat02Lookup: Cat02Lookup, areaLookup: AreaLookup, selectedCat02Codes: string[], selectedAreaCodes: string[], excludedPairKeys: string[], selectedCombinations: Combination[] }} */
  let {
    cat02Lookup,
    areaLookup,
    selectedCat02Codes = $bindable(),
    selectedAreaCodes = $bindable(),
    excludedPairKeys = $bindable(),
    selectedCombinations,
  } = $props();
  let itemQuery = $state("");
  let areaQuery = $state("");
  let filteredItems = $derived(
    cat02Lookup.filter((item) => item.cat02_name.includes(itemQuery.trim())),
  );
  let filteredAreas = $derived(
    areaLookup.filter((item) => item.area_name.includes(areaQuery.trim())),
  );
  /** @param {string[]} values @param {string} value @param {boolean} checked */
  const toggle = (values, value, checked) =>
    checked
      ? [...new Set([...values, value])]
      : values.filter((entry) => entry !== value);
  /** @param {string} code */
  function itemIsSelected(code) {
    return selectedAreaCodes.length === 0
      ? selectedCat02Codes.includes(code)
      : selectedCombinations.filter((entry) => entry.cat02Code === code)
          .length === selectedAreaCodes.length;
  }
  /** @param {string} code */
  function itemIsPartial(code) {
    const n = selectedCombinations.filter(
      (entry) => entry.cat02Code === code,
    ).length;
    return n > 0 && n < selectedAreaCodes.length;
  }
  /** @param {string} code */
  function areaIsSelected(code) {
    return selectedCat02Codes.length === 0
      ? selectedAreaCodes.includes(code)
      : selectedCombinations.filter((entry) => entry.areaCode === code)
          .length === selectedCat02Codes.length;
  }
  /** @param {string} code */
  function areaIsPartial(code) {
    const n = selectedCombinations.filter(
      (entry) => entry.areaCode === code,
    ).length;
    return n > 0 && n < selectedCat02Codes.length;
  }
</script>

<div class="selector-group">
  <SearchableFieldset
    legend="品目（複数選択可）"
    searchLabel="品目を検索"
    bind:value={itemQuery}
    placeholder="例：食パン"
  >
    {#snippet options()}
      {#each filteredItems as item (item.cat02_code)}
        <label class="option">
          <input
            type="checkbox"
            checked={itemIsSelected(item.cat02_code)}
            indeterminate={itemIsPartial(item.cat02_code)}
            aria-checked={itemIsPartial(item.cat02_code)
              ? "mixed"
              : itemIsSelected(item.cat02_code)}
            onchange={(event) => {
              selectedCat02Codes = toggle(
                selectedCat02Codes,
                item.cat02_code,
                event.currentTarget.checked,
              );
              if (event.currentTarget.checked)
                excludedPairKeys = excludedPairKeys.filter(
                  (key) => !key.startsWith(`${item.cat02_code}:`),
                );
            }}
          />
          {item.cat02_name}
        </label>
      {:else}<p class="muted search-empty-message">
          該当する品目がありません。
        </p>{/each}
    {/snippet}
  </SearchableFieldset>
  <SearchableFieldset
    legend="地域（複数選択可）"
    searchLabel="地域を検索"
    bind:value={areaQuery}
    placeholder="例：札幌市"
  >
    {#snippet options()}
      {#each filteredAreas as area (area.area_code)}
        <label class="option">
          <input
            type="checkbox"
            checked={areaIsSelected(area.area_code)}
            indeterminate={areaIsPartial(area.area_code)}
            aria-checked={areaIsPartial(area.area_code)
              ? "mixed"
              : areaIsSelected(area.area_code)}
            onchange={(event) => {
              selectedAreaCodes = toggle(
                selectedAreaCodes,
                area.area_code,
                event.currentTarget.checked,
              );
              if (event.currentTarget.checked)
                excludedPairKeys = excludedPairKeys.filter(
                  (key) => !key.endsWith(`:${area.area_code}`),
                );
            }}
          />
          {area.area_name}
        </label>
      {:else}<p class="muted search-empty-message">
          該当する地域がありません。
        </p>{/each}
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
