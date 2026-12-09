<script>
  import { onMount } from "svelte";

  /** @typedef {import("echarts").EChartsType} EChartsType */
  /** @typedef {{month:number,eligible:boolean,total:number,segments:Array<{code:string,label:string,quantity:number}>}} MonthRow */

  /** @type {{months:MonthRow[],onmonthselect:(month:number)=>void}} */
  let { months, onmonthselect } = $props();
  const plotGrid = { left: 68, right: 20, top: 54, bottom: 42 };

  /** @type {HTMLDivElement | undefined} */
  let container;
  let chart = $state.raw(/** @type {EChartsType | null} */ (null));
  /** @type {((event:MouseEvent)=>void)|undefined} */
  let handlePlotClick;
  /** @type {((event:MouseEvent)=>void)|undefined} */
  let handlePlotMove;
  /** @type {(()=>void)|undefined} */
  let handlePlotLeave;

  const origins = $derived(months[0]?.segments ?? []);
  const chartOption = $derived.by(() => ({
    animation: false,
    aria: { enabled: true },
    grid: plotGrid,
    legend: { type: "scroll", top: 8, data: origins.map((origin) => origin.label) },
    tooltip: {
      trigger: "axis",
      axisPointer: { type: "shadow" },
      /** @param {Array<{axisValue?:string,seriesName:string,value:number|null,color:string}>} params */
      formatter: (params) => {
        const monthNumber = Number.parseInt(params[0]?.axisValue ?? "", 10);
        const month = months.find((row) => row.month === monthNumber);
        if (!month?.eligible) return `${monthNumber}月<br/>選択基準未達`;
        const rows = params
          .filter((row) => Number(row.value) > 0)
          .map((row) => `${row.seriesName}: ${Number(row.value).toLocaleString("ja-JP", { maximumFractionDigits: 0 })} t`);
        return [`${monthNumber}月 · 合計 ${month.total.toLocaleString("ja-JP", { maximumFractionDigits: 0 })} t`, ...rows].join("<br/>");
      },
    },
    xAxis: {
      type: "category",
      data: months.map((row) => `${row.month}月`),
      axisTick: { alignWithLabel: true },
    },
    yAxis: {
      type: "value",
      name: "数量（t）",
      nameLocation: "middle",
      nameGap: 52,
      axisLabel: { formatter: /** @param {string | number} value */ (value) => Number(value).toLocaleString("ja-JP") },
    },
    series: origins.map((origin) => ({
      name: origin.label,
      type: "bar",
      stack: "quantity",
      barMaxWidth: 42,
      cursor: "pointer",
      data: months.map((row) => row.eligible
        ? row.segments.find((segment) => segment.code === origin.code)?.quantity ?? 0
        : null),
    })),
  }));

  /** @param {MouseEvent} event */
  function plotDataIndexAt(event) {
    if (!chart || !container || !months.length) return null;
    const bounds = container.getBoundingClientRect();
    if (!bounds.width || !bounds.height) return null;
    const x = (event.clientX - bounds.left) * (chart.getWidth() / bounds.width);
    const y = (event.clientY - bounds.top) * (chart.getHeight() / bounds.height);
    const plotRight = chart.getWidth() - plotGrid.right;
    const plotBottom = chart.getHeight() - plotGrid.bottom;
    if (x < plotGrid.left || x > plotRight || y < plotGrid.top || y > plotBottom) return null;
    return Math.min(
      months.length - 1,
      Math.floor(((x - plotGrid.left) / (plotRight - plotGrid.left)) * months.length),
    );
  }

  onMount(() => {
    let disposed = false;
    /** @type {ResizeObserver | undefined} */
    let resizeObserver;

    import("echarts")
      .then(({ init }) => {
        if (disposed || !container) return;
        chart = init(container);
        handlePlotClick = (event) => {
          const dataIndex = plotDataIndexAt(event);
          if (dataIndex == null) return;
          const month = months[dataIndex]?.month;
          if (month != null) onmonthselect(month);
        };
        handlePlotMove = (event) => {
          chart?.getZr().setCursorStyle(plotDataIndexAt(event) == null ? "default" : "pointer");
        };
        handlePlotLeave = () => chart?.getZr().setCursorStyle("default");
        container.addEventListener("click", handlePlotClick);
        container.addEventListener("mousemove", handlePlotMove);
        container.addEventListener("mouseleave", handlePlotLeave);
        resizeObserver = new ResizeObserver(() => chart?.resize());
        resizeObserver.observe(container);
      })
      .catch((error) => console.error("Failed to load Apache ECharts:", error));

    return () => {
      disposed = true;
      resizeObserver?.disconnect();
      if (container && handlePlotClick) container.removeEventListener("click", handlePlotClick);
      if (container && handlePlotMove) container.removeEventListener("mousemove", handlePlotMove);
      if (container && handlePlotLeave) container.removeEventListener("mouseleave", handlePlotLeave);
      chart?.dispose();
      chart = null;
      handlePlotClick = undefined;
      handlePlotMove = undefined;
      handlePlotLeave = undefined;
    };
  });

  $effect(() => {
    const option = chartOption;
    if (chart) chart.setOption(option, { notMerge: true });
  });
</script>

<div
  bind:this={container}
  class="chart"
  role="img"
  aria-label="月別産地別数量。単位トン。凡例で産地を識別する。選択基準未達月は棒を表示しない。"
></div>

<style>
  .chart {
    width: 100%;
    height: 360px;
    min-height: 280px;
  }

  @media (max-width: 48rem) {
    .chart {
      height: 320px;
    }
  }
</style>
