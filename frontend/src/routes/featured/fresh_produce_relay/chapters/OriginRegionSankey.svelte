<script>
  import { sankey, sankeyLinkHorizontal } from "d3-sankey";
  import {
    getConsumerRegionSankeyColor,
    getPrefectureSankeyStyle,
  } from "../../../vegetable_production_relay/utils/aggregateSankey.js";
  /** @typedef {{year:number,item_code:string,item_label:string,region_code:string,region_label:string,month:number,origin_code:string,origin_label:string,quantity_t:number,share:number}} OriginShare */
  /** @typedef {{code:string,label:string,quantity:number}} OriginSummary */
  /** @typedef {{id:string,name:string,side:"source"|"target",color:string,order:number}} SankeyNodeData */
  /** @typedef {{source:string,target:string,value:number}} SankeyLinkData */
  /** @typedef {import("d3-sankey").SankeyNode<SankeyNodeData,{value:number}>} SankeyNode */
  /** @typedef {{published:number,origins:number,coverage:number|null}} QuantitySummary */
  /** @type {{rows:OriginShare[],itemLabel:string,month:number,summary:QuantitySummary}} */
  let { rows, itemLabel, month, summary } = $props();

  const width = 1040;
  const height = 500;
  const nodeWidth = 16;
  const consumerRegionOrder = ["1001", "1002", "1004", "1006", "1007", "1008", "1009", "1010", "1011"];
  /** @param {number} value */
  const number = (value) =>
    Number(value).toLocaleString("ja-JP", { maximumFractionDigits: 1 });
  let tooltip = $state.raw();
  let tooltipWidth = $state(320);
  let tooltipHeight = $state(76);

  const graph = $derived.by(() => {
    const validRows = rows.filter(
      (row) => Number.isFinite(row.quantity_t) && row.quantity_t > 0,
    );
    if (!validRows.length) return undefined;

    /** @type {Record<string, OriginSummary>} */
    const origins = {};
    for (const row of validRows) {
      const origin = origins[row.origin_code] ?? {
        code: row.origin_code,
        label: row.origin_label,
        quantity: 0,
      };
      origin.quantity += row.quantity_t;
      origins[row.origin_code] = origin;
    }
    const rankedOrigins = Object.values(origins)
      .sort((a, b) => b.quantity - a.quantity || a.code.localeCompare(b.code))
      .slice(0, 8);
    const hokkaido = Object.values(origins).find((origin) => origin.label === "北海道");
    if (hokkaido && !rankedOrigins.some((origin) => origin.code === hokkaido.code)) {
      rankedOrigins.pop();
      rankedOrigins.push(hokkaido);
    }
    rankedOrigins.sort((a, b) => {
      const aOrder = getPrefectureSankeyStyle(a.code).order;
      const bOrder = getPrefectureSankeyStyle(b.code).order;
      return aOrder - bOrder || a.code.localeCompare(b.code);
    });
    const topOrigins = rankedOrigins;
    const topCodes = new Set(topOrigins.map((origin) => origin.code));
    /** @type {SankeyNodeData[]} */
    const sourceNodes = topOrigins.map((origin) => {
      const style = getPrefectureSankeyStyle(origin.code);
      return {
        id: `origin:${origin.code}`,
        name: origin.label,
        side: "source",
        color: style.color,
        order: style.order,
      };
    });
    const otherId = "origin:__other__";
    const hasOther = validRows.some((row) => !topCodes.has(row.origin_code));
    if (hasOther) {
      sourceNodes.push({
        id: otherId,
        name: "その他の産地",
        side: "source",
        color: "#94a3b8",
        order: Number.MAX_SAFE_INTEGER,
      });
    }

    /** @type {Record<string, {source:string,target:string,value:number}>} */
    const aggregated = {};
    /** @type {Record<string, SankeyNodeData>} */
    const targets = {};
    for (const row of validRows) {
      const source = topCodes.has(row.origin_code)
        ? `origin:${row.origin_code}`
        : otherId;
      const target = `region:${row.region_code}`;
      const key = `${source}|${target}`;
      const link = aggregated[key] ?? { source, target, value: 0 };
      link.value += row.quantity_t;
      aggregated[key] = link;
      targets[target] = {
        id: target,
        name: row.region_label,
        side: "target",
        color: getConsumerRegionSankeyColor(row.region_code),
        order: consumerRegionOrder.indexOf(row.region_code),
      };
    }
    const links = Object.values(aggregated);
    const nodes = [...sourceNodes, ...Object.values(targets)];
    const layout =
      /** @type {import("d3-sankey").SankeyLayout<{nodes:SankeyNodeData[],links:SankeyLinkData[]},SankeyNodeData,{value:number}>} */ (
        /** @type {unknown} */ (sankey())
      );
    return layout
      .nodeId((node) => node.id)
      .nodeAlign((node) => (node.side === "source" ? 0 : 1))
      .nodeSort((a, b) => a.order - b.order)
      .nodeWidth(nodeWidth)
      .nodePadding(14)
      .extent([
        [150, 42],
        [width - 150, height - 32],
      ])({
      nodes: nodes.map((node) => ({ ...node })),
      links: links.map((link) => ({ ...link })),
    });
  });

  const tooltipId = $props.id();
  const visibleTooltip = $derived(tooltip?.graph === graph ? tooltip : undefined);

  /** @param {PointerEvent | MouseEvent | FocusEvent | KeyboardEvent} event @param {string} label */
  function showTooltip(event, label) {
    const bounds = /** @type {SVGElement} */ (event.currentTarget).getBoundingClientRect();
    const pointer = "clientX" in event && (event.clientX !== 0 || event.clientY !== 0);
    const x = pointer ? event.clientX : bounds.left + bounds.width / 2;
    const y = pointer ? event.clientY : Math.max(0, bounds.top);
    tooltip = {
      label,
      graph,
      x: Math.max(8, Math.min(x + 14, window.innerWidth - tooltipWidth - 8)),
      y: Math.max(8, y + 14 + tooltipHeight <= window.innerHeight - 8
        ? y + 14
        : y - tooltipHeight - 14),
    };
  }

  function hideTooltip() {
    tooltip = undefined;
  }

  /** @param {KeyboardEvent} event @param {string} label */
  function tooltipKeydown(event, label) {
    if (event.key === "Escape") hideTooltip();
    else if (event.key === "Enter" || event.key === " ") {
      event.preventDefault();
      showTooltip(event, label);
    }
  }

  const linkPath = sankeyLinkHorizontal();
  /** @param {unknown} node */
  function asNode(node) {
    return /** @type {SankeyNode} */ (node);
  }
  /** @param {SankeyNode} node */
  function nodeLabel(node) {
    return `${node.side === "source" ? "産地" : "消費地域"}：${node.name}、報告数量 ${number(node.value ?? 0)} t`;
  }
</script>

<svelte:window
  onscroll={hideTooltip}
  onresize={hideTooltip}
  onkeydown={(event) => {
    if (event.key === "Escape") hideTooltip();
  }}
/>

<div class="sankey-summary">
  <span>産地表示数量合計：{number(summary.origins)} t</span>
  <span>公表卸売数量：{number(summary.published)} t</span>
  <span
    >公表数量に対するカバー率：{summary.coverage == null
      ? "—"
      : `${number(summary.coverage)}%`}</span
  >
</div>
{#if graph}
  {#if visibleTooltip}
    <div
      id={tooltipId}
      class="quantity-tooltip"
      role="tooltip"
      style:left={`${visibleTooltip.x}px`}
      style:top={`${visibleTooltip.y}px`}
      bind:clientWidth={tooltipWidth}
      bind:clientHeight={tooltipHeight}
    >{visibleTooltip.label}</div>
  {/if}
  <!-- Keyboard users can focus this region and scroll the wide chart. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div
    class="chart-scroll"
    tabindex="0"
    role="region"
    aria-label="産地と消費地域のSankey図。横スクロール可能"
    onscroll={hideTooltip}
  >
    <p class="scroll-note">線やノードにポインターを合わせるか、タップ・Tab キーで数量を確認できる。</p>
    <svg
      viewBox={`0 0 ${width} ${height}`}
      role="group"
      aria-label={`${itemLabel} ${month}月。北海道を含む数量上位産地とその他から9親消費地域への報告数量。線幅は数量に比例。`}
    >
      <text x="150" y="22">産地都道府県区分</text>
      <text x={width - 150} y="22" text-anchor="end">親消費地域（9区分）</text>
      {#each graph.links as link (`${asNode(link.source).id}:${asNode(link.target).id}`)}
        {@const source = asNode(link.source)}
        {@const target = asNode(link.target)}
        {@const label = `産地：${source.name} → 消費地域：${target.name}、報告数量 ${number(link.value)} t`}
        <path
          d={linkPath(link) ?? ""}
          stroke={source.color}
          stroke-width={link.width}
          tabindex="0"
          role="button"
          aria-label={label}
          aria-describedby={visibleTooltip?.label === label ? tooltipId : undefined}
          onclick={(event) => showTooltip(event, label)}
          onkeydown={(event) => tooltipKeydown(event, label)}
          onpointerenter={(event) => showTooltip(event, label)}
          onpointermove={(event) => showTooltip(event, label)}
          onpointerleave={hideTooltip}
          onfocus={(event) => showTooltip(event, label)}
          onblur={hideTooltip}
        >
        </path>
      {/each}
      {#each graph.nodes as node (node.id)}
        {@const label = nodeLabel(node)}
        <g
          tabindex="0"
          role="button"
          aria-label={label}
          aria-describedby={visibleTooltip?.label === label ? tooltipId : undefined}
          onclick={(event) => showTooltip(event, label)}
          onkeydown={(event) => tooltipKeydown(event, label)}
          onpointerenter={(event) => showTooltip(event, label)}
          onpointermove={(event) => showTooltip(event, label)}
          onpointerleave={hideTooltip}
          onfocus={(event) => showTooltip(event, label)}
          onblur={hideTooltip}
        >
          <rect
            x={node.x0}
            y={node.y0}
            width={nodeWidth}
            height={Math.max(1, (node.y1 ?? 0) - (node.y0 ?? 0))}
            fill={node.color}
          />
          <text
            x={node.side === "source" ? (node.x0 ?? 0) - 8 : (node.x1 ?? 0) + 8}
            y={((node.y0 ?? 0) + (node.y1 ?? 0)) / 2}
            dy="0.35em"
            text-anchor={node.side === "source" ? "end" : "start"}
            >{node.name}</text
          >
        </g>
      {/each}
    </svg>
  </div>
  <p class="note">
    表示数量合計と公表数量は9親消費地域分の合算である。未報告・特殊値・表示対象外の数量をゼロとして補完しない。
  </p>
{:else}
  <p role="status">この月に表示できる正の産地数量はない。</p>
{/if}

<style>
  .quantity-tooltip {
    position: fixed;
    z-index: 1000;
    width: max-content;
    max-width: min(320px, calc(100vw - 16px));
    box-sizing: border-box;
    padding: .65rem .85rem;
    border: 1px solid #64748b;
    border-radius: .5rem;
    background: #fff;
    color: #17241f;
    font-size: .9rem;
    line-height: 1.6;
    box-shadow: 0 4px 16px #17241f30;
    pointer-events: none;
  }
  .sankey-summary {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem 1.5rem;
    font-size: 0.9rem;
    font-variant-numeric: tabular-nums;
  }
  .chart-scroll {
    overflow-x: auto;
    max-width: 100%;
    margin-block: 0.75rem;
  }
  .scroll-note { margin: .25rem 0 .5rem; color: #475569; font-size: .85rem; }
  svg {
    display: block;
    width: 100%;
    min-width: 58rem;
    height: auto;
  }
  text {
    fill: #334155;
    font-size: 13px;
  }
  path {
    fill: none;
    stroke-opacity: 0.42;
  }
  path:hover,
  path:focus {
    stroke-opacity: 0.78;
    outline: none;
  }
  g:focus { outline: none; }
  g:focus rect, g:hover rect { stroke: #64748b; stroke-width: 3; }
  .note {
    color: #475569;
    font-size: 0.9rem;
  }
</style>
