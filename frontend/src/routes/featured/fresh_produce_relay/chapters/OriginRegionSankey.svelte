<script>
  import { sankey, sankeyLinkHorizontal } from "d3-sankey";
  /** @typedef {{year:number,item_code:string,item_label:string,region_code:string,region_label:string,month:number,origin_code:string,origin_label:string,quantity_t:number,share:number}} OriginShare */
  /** @typedef {{code:string,label:string,quantity:number}} OriginSummary */
  /** @typedef {{id:string,name:string,side:"source"|"target",color:string}} SankeyNodeData */
  /** @typedef {{source:string,target:string,value:number}} SankeyLinkData */
  /** @typedef {import("d3-sankey").SankeyNode<SankeyNodeData,{value:number}>} SankeyNode */
  /** @typedef {{published:number,origins:number,coverage:number|null}} QuantitySummary */
  /** @type {{rows:OriginShare[],itemLabel:string,month:number,summary:QuantitySummary}} */
  let { rows, itemLabel, month, summary } = $props();

  const width = 1040;
  const height = 500;
  const nodeWidth = 16;
  const palette = [
    "#176b5b",
    "#275d96",
    "#9a5b00",
    "#75469a",
    "#a94343",
    "#087e8b",
    "#64748b",
    "#477a3c",
  ];
  const number = (value) =>
    Number(value).toLocaleString("ja-JP", { maximumFractionDigits: 1 });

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
    const topOrigins = Object.values(origins)
      .sort((a, b) => b.quantity - a.quantity || a.code.localeCompare(b.code))
      .slice(0, 8);
    const topCodes = new Set(topOrigins.map((origin) => origin.code));
    /** @type {SankeyNodeData[]} */
    const sourceNodes = topOrigins.map((origin, index) => ({
      id: `origin:${origin.code}`,
      name: origin.label,
      side: "source",
      color: palette[index % palette.length],
    }));
    const otherId = "origin:__other__";
    const hasOther = validRows.some((row) => !topCodes.has(row.origin_code));
    if (hasOther) {
      sourceNodes.push({
        id: otherId,
        name: "その他の産地",
        side: "source",
        color: "#94a3b8",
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
        color: "#0f766e",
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
  <!-- Keyboard users can focus this region and scroll the wide chart. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div
    class="chart-scroll"
    tabindex="0"
    role="region"
    aria-label="産地と消費地域のSankey図。横スクロールできます"
  >
    <svg
      viewBox={`0 0 ${width} ${height}`}
      role="group"
      aria-label={`${itemLabel} ${month}月。上位8産地とその他から9親消費地域への報告数量。線幅は数量に比例。`}
    >
      <text x="150" y="22">産地都道府県区分</text>
      <text x={width - 150} y="22" text-anchor="end">親消費地域（9区分）</text>
      {#each graph.links as link (`${asNode(link.source).id}:${asNode(link.target).id}`)}
        {@const source = asNode(link.source)}
        {@const target = asNode(link.target)}
        <path
          d={linkPath(link) ?? ""}
          stroke={source.color}
          stroke-width={link.width}
        >
          <title>{source.name} → {target.name}：{number(link.value)} t</title>
        </path>
      {/each}
      {#each graph.nodes as node (node.id)}
        {@const label = nodeLabel(node)}
        <g role="img" aria-label={label}>
          <title>{label}</title>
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
    表示数量合計と公表数量は9親消費地域分の合算です。未報告・特殊値・表示対象外の数量をゼロとして補完していません。
  </p>
{:else}
  <p role="status">この月は表示できる正の産地数量がありません。</p>
{/if}

<style>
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
  }
  g:focus {
    outline: 2px solid #0f766e;
    outline-offset: 2px;
  }
  .note {
    color: #475569;
    font-size: 0.9rem;
  }
</style>
