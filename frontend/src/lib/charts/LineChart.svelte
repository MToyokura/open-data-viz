<script>
  import ChartViewControls from "#lib/charts/ChartViewControls.svelte";
  import { onMount } from "svelte";
  /** @typedef {import("echarts").EChartsType} EChartsType */
  /** @typedef {import("echarts").EChartsOption} EChartsOption */

  /** @type {{ viewMode: "fit" | "scroll", chartData: EChartsOption, accessibleName: string }} */
  let { chartData, accessibleName, viewMode = $bindable() } = $props();

  /** @type {HTMLDivElement} */
  let scrollContainer;
  /** @type {HTMLDivElement} */
  let container;
  let chart = $state.raw(/** @type {EChartsType | null} */ (null));

  /** @param {"fit" | "scroll"} mode */
  function handleViewModeChange(mode) {
    requestAnimationFrame(() => {
      if (mode === "fit") scrollContainer.scrollLeft = 0;
      chart?.resize();
    });
  }

  onMount(() => {
    let disposed = false;
    /** @type {ResizeObserver | undefined} */
    let resizeObserver;

    import("echarts")
      .then(({ init }) => {
        if (disposed) return;

        chart = init(container);
        resizeObserver = new ResizeObserver(() => chart?.resize());
        resizeObserver.observe(container);
      })
      .catch((error) => {
        console.error("Failed to load Apache ECharts:", error);
      });

    return () => {
      disposed = true;
      resizeObserver?.disconnect();
      chart?.dispose();
      chart = null;
    };
  });

  $effect(() => {
    const option = chartData;
    if (!chart) return;

    const currentZoom = chart.getOption()?.dataZoom;
    const nextZoom = Array.isArray(option.dataZoom)
      ? option.dataZoom
      : option.dataZoom
        ? [option.dataZoom]
        : [];
    const zoomState = Array.isArray(currentZoom) ? currentZoom : [];

    chart.setOption(
      {
        ...option,
        dataZoom: nextZoom.map((zoom, index) => ({
          ...zoom,
          ...(zoomState[index]?.start != null
            ? { start: zoomState[index].start }
            : {}),
          ...(zoomState[index]?.end != null
            ? { end: zoomState[index].end }
            : {}),
        })),
      },
      { notMerge: true },
    );
  });
</script>

<ChartViewControls bind:mode={viewMode} onchange={handleViewModeChange} />
<div
  class={[
    "chart-scroll-container",
    { "chart-scroll-container--fit": viewMode === "fit" },
    { "chart-scroll-container--scroll": viewMode === "scroll" },
  ]}
  bind:this={scrollContainer}
  role="region"
  aria-label={viewMode === "fit"
    ? `${accessibleName}推移グラフ（画面幅表示）`
    : `${accessibleName}推移グラフ。左右にスクロールできます`}
>
  <div
    id="chart-container"
    class="chart-scroll-content"
    bind:this={container}
    role="img"
    aria-label="{accessibleName}の推移"
  ></div>
</div>

<style>
  #chart-container {
    box-sizing: border-box;
    height: var(--chart-height, 60vh);
    min-height: 320px;
    padding: var(--space-8) 0;
  }

  @media (max-width: 48rem) {
    #chart-container {
      height: 55vh;
      padding: var(--space-4) 0;
    }
  }
</style>
