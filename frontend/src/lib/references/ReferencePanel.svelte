<script>
  /** @type {{ title: string, marginTop?: string, children: import("svelte").Snippet }} */
  let { title, marginTop = "var(--space-4)", children } = $props();
</script>

<section class="reference ui-panel" style:margin-top={marginTop}>
  {#if title}<h2>{title}</h2>{/if}
  {@render children()}
</section>

<style>
  .reference h2 {
    margin: 0 0 var(--space-4);
    font-size: var(--font-size-lg);
  }

  .reference :global(h3) {
    margin: var(--space-4) 0 var(--space-3);
    font-size: var(--font-size-md);
  }

  .reference :global(.reference-notes) {
    margin: 0;
    padding-left: 1.5em;
  }

  .reference :global(.reference-notes li + li) {
    margin-top: var(--space-3);
  }

</style>
