<script>
  import { page } from "$app/state";
  import { VITE_ROOT_PATH } from "#lib/paths.js";

  const message = $derived(
    page.status === 404
      ? "お探しのページは見つかりませんでした。"
      : (page.error?.message ?? "ページの表示中にエラーが発生しました。"),
  );
</script>

<svelte:head>
  <title>{page.status} エラー | Open Data Viz</title>
</svelte:head>

<div class="page-shell">
  <main class="page-content">
    <section class="error-page" aria-labelledby="error-title">
      <h1 id="error-title">
        {page.status === 404
          ? "ページが見つかりません"
          : "ページを表示できません"}
      </h1>
      <p class="error-message">{message}</p>
      <p>URLを確認するか、ホームに戻ってください。</p>
      <p class="error-code">エラーコード: {page.status}</p>
      <a class="home-link" href={`${VITE_ROOT_PATH}/`}>ホームへ戻る</a>
    </section>
  </main>
</div>

<style>
  .error-page {
    max-width: 42rem;
    margin: var(--space-8) auto;
    padding: var(--space-6);
    border-radius: var(--radius-hero);
    border: var(--border-default);
    color: var(--heading-color);
  }

  h1 {
    margin: 0 0 var(--space-4);
    font-size: var(--font-size-2xl);
  }

  .error-message {
    margin: 0 0 var(--space-3);
  }

  .error-code {
    color: var(--text-muted-color);
    font-size: var(--font-size-sm);
  }

  .home-link {
    display: inline-block;
    margin-top: var(--space-2);
    padding: var(--space-2) var(--space-4);
    border: 1px solid var(--accent-color);
    border-radius: var(--radius-md);
    background: var(--surface-color);
    color: var(--text-color);
    text-decoration: none;
  }

  .home-link:hover {
    background: var(--surface-hover-color);
  }

  @media (max-width: 700px) {
    .error-page {
      margin-block: var(--space-4);
      padding: var(--space-4);
    }
  }
</style>
