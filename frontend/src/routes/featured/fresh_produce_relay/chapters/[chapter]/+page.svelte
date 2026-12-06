<script>
  import { resolve } from "$app/paths";
  import DataAndMethods from "../DataAndMethods.svelte";
  import Introduction from "../Introduction.svelte";
  import LiteratureReview from "../LiteratureReview.svelte";
  import RelayStructure from "../RelayStructure.svelte";

  /** @type {import("./$types").PageProps} */
  let { data } = $props();

  const chapterRoute = "/featured/fresh_produce_relay/chapters/[chapter]";
  const chapterTitle = $derived(
    `第${data.chapter.number}章 ${data.chapter.title}`,
  );
</script>

<svelte:head>
  <title>{chapterTitle} | 青果物の産地リレー研究</title>
  <meta name="description" content={data.chapter.summary} />
</svelte:head>

<main lang="ja">
  <nav aria-label="論文の目次">
    <a href={resolve("/featured/fresh_produce_relay#paper-toc")}
      >← 論文の目次へ</a
    >
  </nav>

  <article>
    <h1>{chapterTitle}</h1>
    {#if data.chapter.id === "01"}
      <Introduction />
    {:else if data.chapter.id === "03"}
      <DataAndMethods />
    {:else if data.chapter.id === "04"}
      <RelayStructure />
    {:else}
      <p>{data.chapter.summary}</p>

      {#if data.chapter.id === "02"}
        <LiteratureReview />
      {/if}
    {/if}
  </article>

  <nav class="chapter-navigation" aria-label="前後の章">
    {#if data.previous}
      <a href={resolve(chapterRoute, { chapter: data.previous.id })}>
        ← 第{data.previous.number}章 {data.previous.title}
      </a>
    {/if}
    {#if data.next}
      <a href={resolve(chapterRoute, { chapter: data.next.id })}>
        第{data.next.number}章 {data.next.title} →
      </a>
    {/if}
  </nav>
</main>

<style>
  main {
    box-sizing: border-box;
    max-width: 48rem;
    margin-inline: auto;
    padding: clamp(1rem, 4vw, 2.5rem);
    line-height: 1.8;
  }

  article {
    margin-block: 2rem;
  }

  h1 {
    font-size: clamp(1.5rem, 4vw, 2.25rem);
    line-height: 1.4;
  }

  .chapter-navigation {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 0.5rem 1.5rem;
    border-top: 1px solid #cbd5e1;
    padding-top: 1rem;
  }
</style>
