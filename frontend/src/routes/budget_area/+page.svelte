<script>
  import LicenseLink from "#lib/references/LicenseLink.svelte";
  import WorkspaceHeader from "#lib/workspace/WorkspaceHeader.svelte";
  import "leaflet/dist/leaflet.css";
  import { tick } from "svelte";

  const budget = 122_310_000_000_000;
  /** @typedef {[number, string, { note: string, detailNote?: string, shareOfTotal?: number, sources: { label: string, href: string }[] }?, string?]} Amount */
  const yenPerDollar = 157;
  // 2024年全国家計構造調査 表4-21-2。各十分位の平均純資産×推計世帯数の合計（円）。
  const totalHouseholdNetWealth = 1_653_072_120_642_000;
  const householdsPerDecile = 5_237_058;
  const eighthDecileMeanNetWealth = 40_516_000;
  const topDecileMeanNetWealth = 145_334_000;
  const ninthDecileMeanNetWealth = 61_119_000;
  const topTenPercentWealth = topDecileMeanNetWealth * householdsPerDecile;
  const topThirtyPercentWealth =
    (eighthDecileMeanNetWealth +
      ninthDecileMeanNetWealth +
      topDecileMeanNetWealth) *
    householdsPerDecile;
  const householdWealthDistributionSources = [
    {
      label: "総務省統計局「全国家計構造調査」表4-21-2",
      href: "https://www.e-stat.go.jp/dbview?sid=0004056061",
    },
  ];
  const rankingDetails = {
    note: "2026年3月1日時点の推定純資産。1米ドル＝157円（2026年3月の基準外国為替相場）で換算。",
    sources: [
      {
        label: "Forbes「World's Billionaires List 2026」",
        href: "https://www.forbes.com/sites/chasewithorn/2026/03/10/forbes-worlds-billionaires-list-2026-the-top-200/",
      },
      {
        label: "日本銀行「基準外国為替相場（2026年3月）」",
        href: "https://www.boj.or.jp/about/services/tame/tame_rate/kijun/kiju2603.htm",
      },
    ],
  };

  const lifetimeWageDetails = {
    note: "2025年の推計。大学卒業後すぐに就職し、60歳までフルタイムの正社員として働き続けた場合の平均的な賃金総額。退職金は含みません。",
    sources: [
      {
        label: "JILPT『ユースフル労働統計2026』図21-1",
        href: "https://www.jil.go.jp/kokunai/statistics/kako/2026/documents/useful2026_21_p318_348.pdf#page=4",
      },
    ],
  };

  /** @type {{ label: string, amounts: Amount[] }[]} */
  const groups = [
    {
      label: "予算",
      amounts: [
        [
          budget,
          "国家予算",
          {
            note: "2026年度一般会計当初予算。財務省の広報誌では122兆3,092億円で、この地図では122.31兆円に丸めて換算しています。",
            detailNote: "換算面積は新潟県の約97％です。",
            sources: [
              {
                label: "財務省「令和8年度予算について」",
                href: "https://www.mof.go.jp/public_relations/finance/202603/202603c.html",
              },
            ],
          },
        ],
      ],
    },
    {
      label: "金額の目安",
      amounts: [
        [10_000, "1万円"],
        [100_000, "10万円"],
        [1_000_000, "100万円"],
        [10_000_000, "1,000万円"],
        [100_000_000, "1億円"],
        [1_000_000_000, "10億円"],
        [10_000_000_000, "100億円"],
        [100_000_000_000, "1,000億円"],
        [1_000_000_000_000, "1兆円"],
        [10_000_000_000_000, "10兆円"],
        [100_000_000_000_000, "100兆円"],
      ],
    },
    {
      label: "生涯賃金（大卒・正社員）",
      amounts: [
        [
          272_700_000,
          "生涯賃金（大卒・男性）",
          lifetimeWageDetails,
          "生涯賃金・男性",
        ],
        [
          220_300_000,
          "生涯賃金（大卒・女性）",
          lifetimeWageDetails,
          "生涯賃金・女性",
        ],
      ],
    },
    {
      label: "富豪の純資産",
      amounts: [
        [51.5e9 * yenPerDollar, "孫 正義", rankingDetails],
        [839e9 * yenPerDollar, "イーロン・マスク", rankingDetails],
      ],
    },
    {
      label: "日本の資産分布",
      amounts: [
        [
          totalHouseholdNetWealth,
          "家計純資産（十分位に分類された世帯の合計・100％）",
          {
            note: "2024年全国家計構造調査の表4-21-2。純資産額で第1〜第10十分位に分類された世帯について、各階級の平均純資産に推計世帯数を掛けて合算した額です。純資産額が不詳の世帯は分位別の集計から除かれます。この合計を上位10％・30％の保有割合の分母としています。",
            sources: householdWealthDistributionSources,
          },
          "十分位の家計純資産合計（100％）",
        ],
        [
          topTenPercentWealth,
          "上位10％の純資産（全国家計構造調査）",
          {
            note: "2024年の総世帯の上位十分位。表4-21-2の平均純資産145,334千円/世帯に、同階級の推計世帯数5,237,058世帯を掛けた調査推計額です。",
            shareOfTotal: topTenPercentWealth / totalHouseholdNetWealth,
            sources: householdWealthDistributionSources,
          },
          "上位10％の家計純資産",
        ],
        [
          topThirtyPercentWealth,
          "上位30％の純資産（全国家計構造調査）",
          {
            note: "2024年の総世帯の上位3十分位。表4-21-2の第8〜第10十分位の平均純資産（40,516千円、61,119千円、145,334千円）に各階級の推計世帯数5,237,058世帯を掛けて合算した調査推計額です。",
            shareOfTotal: topThirtyPercentWealth / totalHouseholdNetWealth,
            sources: householdWealthDistributionSources,
          },
          "上位30％の家計純資産",
        ],
      ],
    },
  ];
  const amounts = groups
    .flatMap((group) => group.amounts)
    .sort(([left], [right]) => right - left);
  const sourceGroups = groups.filter((group) => group.label !== "金額の目安");
  /** @type {{ id: string, name: string, coordinates: import("leaflet").LatLngTuple }[]} */
  const locations = [
    {
      id: "tokyo-dome",
      name: "東京ドーム",
      coordinates: [35.70557, 139.75197],
    },
    {
      id: "shinjuku-station",
      name: "新宿駅",
      coordinates: [35.69026, 139.70051],
    },
    { id: "osaka-castle", name: "大阪城", coordinates: [34.6873, 135.5262] },
  ];
  let location = $state(
    locations.find((candidate) => candidate.id === "osaka-castle") ??
      locations[0],
  );
  let pickingLocation = $state(false);
  /** @type {"center" | "bottom-left"} */
  let squareAlignment = $state("bottom-left");
  const initialZoom = 23;
  const maxZoom = 24;
  const number = new Intl.NumberFormat("ja-JP", { maximumFractionDigits: 2 });

  /** @param {number} yen */
  function formatYen(yen) {
    if (yen >= 1e12) return number.format(yen / 1e12) + "兆円";
    if (yen >= 1e8) return number.format(yen / 1e8) + "億円";
    return number.format(yen / 1e4) + "万円";
  }

  /** @param {number} yen @param {string} label */
  function amountCaption(yen, label) {
    const amount = formatYen(yen);
    return label === amount ? label : `${label} · ${amount}`;
  }

  let activeAmount = $state.raw(/** @type {Amount | undefined} */ (undefined));

  /** @param {number} yen */
  function formatFullYen(yen) {
    let remaining = Math.round(yen);
    let result = "";
    for (const [unit, scale] of Object.entries({
      兆: 1e12,
      億: 1e8,
      万: 1e4,
    })) {
      const value = Math.floor(remaining / scale);
      if (value) result += number.format(value) + unit;
      remaining %= scale;
    }
    if (remaining || !result) result += number.format(remaining);
    return result + "円";
  }

  /** @param {Amount} amount */
  async function showAmount(amount) {
    activeAmount = amount;
    await tick();
    if (window.matchMedia("(max-width: 50rem)").matches) {
      document
        .getElementById("amount-detail")
        ?.scrollIntoView({ block: "start", behavior: "smooth" });
    }
  }

  let mapReady = $state(false);
  let mapError = $state("");
  let tileError = $state(false);
  /** @type {import("leaflet").Map | undefined} */
  let map;
  /** @type {(() => void) | undefined} */
  let updateOutlines;

  /** @param {number} sideMeters @returns {import("leaflet").LatLngTuple[]} */
  function squareCorners(sideMeters) {
    const [originLat, originLng] = location.coordinates;
    const radians = Math.PI / 180;
    const latitude = originLat * radians;
    const half = sideMeters / 2;
    const offsets =
      squareAlignment === "bottom-left"
        ? [
            [sideMeters, sideMeters],
            [sideMeters, 0],
            [0, 0],
            [0, sideMeters],
          ]
        : [
            [half, half],
            [half, -half],
            [-half, -half],
            [-half, half],
          ];
    // Inverse azimuthal equidistant projection on a sphere centered at the reference point.
    return offsets.map(([east, north]) => {
      const distance = Math.hypot(east, north);
      if (distance === 0) return [originLat, originLng];
      const angularDistance = distance / 6_371_008.8;
      const latitudeRadians = Math.asin(
        Math.sin(latitude) * Math.cos(angularDistance) +
          (north / distance) * Math.cos(latitude) * Math.sin(angularDistance),
      );
      const longitudeOffset = Math.atan2(
        east * Math.sin(angularDistance),
        distance * Math.cos(latitude) * Math.cos(angularDistance) -
          north * Math.sin(latitude) * Math.sin(angularDistance),
      );
      return [latitudeRadians / radians, originLng + longitudeOffset / radians];
    });
  }

  /** @param {string} id */
  async function selectLocation(id) {
    if (id === "pick-on-map") {
      pickingLocation = true;
      await tick();
      if (window.matchMedia("(max-width: 50rem)").matches) {
        document
          .getElementById("budget-map")
          ?.scrollIntoView({ block: "start" });
      }
      return;
    }

    pickingLocation = false;
    const next = locations.find((candidate) => candidate.id === id);
    if (next) setLocation(next);
  }

  /** @param {(typeof locations)[number]} next */
  function setLocation(next) {
    pickingLocation = false;
    location = next;
    updateOutlines?.();
    if (map && mapReady) {
      map.setView(next.coordinates, map.getZoom(), { animate: false });
    }
  }

  /** @param {"center" | "bottom-left"} alignment */
  function setSquareAlignment(alignment) {
    squareAlignment = alignment;
    updateOutlines?.();
  }

  /** @param {import("leaflet").LatLng} point */
  function chooseMapPoint(point) {
    const { lat, lng } = point.wrap();
    const latitude = Math.max(-85.05112878, Math.min(85.05112878, lat));
    setLocation({
      id: "custom",
      name: "指定地点",
      coordinates: [latitude, lng],
    });
  }

  /** @param {HTMLDivElement} mapElement */
  function attachMap(mapElement) {
    let disposed = false;
    let observer = /** @type {ResizeObserver | undefined} */ (undefined);

    async function initMap() {
      const L = await import("leaflet");
      if (disposed) return;
      map = L.map(mapElement, {
        maxZoom,
        scrollWheelZoom: true,
        zoomControl: false,
      });
      L.control.zoom({ position: "bottomright" }).addTo(map);
      const tiles = L.tileLayer(
        "https://tile.openstreetmap.org/{z}/{x}/{y}.png",
        {
          maxZoom,
          maxNativeZoom: 19,
          attribution:
            '© <a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a> contributors',
        },
      );
      tiles.on("loading", () => {
        tileError = false;
      });
      tiles.on("tileerror", () => {
        tileError = true;
      });
      tiles.addTo(map);
      const currentMap = map;
      /** @type {import("leaflet").Polygon | undefined} */
      let highlightedOutline;
      const outlines = amounts.map((amount) => {
        const [yen, label, , shortLabel] = amount;
        const sideMeters = Math.sqrt(yen / 10_000);
        const color = "#334e5e";
        const corners = squareCorners(sideMeters);
        const outline = L.polygon(corners, {
          color,
          dashArray: "5 5",
          weight: 3,
          fill: false,
          interactive: false,
        }).addTo(currentMap);
        const caption = document.createElement("button");
        caption.type = "button";
        caption.style.color = color;
        caption.textContent = shortLabel ?? label;
        caption.setAttribute("aria-controls", "amount-detail");
        L.DomEvent.disableClickPropagation(caption);
        caption.addEventListener("click", (event) => {
          if (pickingLocation) {
            const point = event.detail
              ? currentMap.mouseEventToLatLng(event)
              : tooltip.getLatLng();
            if (point) chooseMapPoint(point);
          } else {
            highlightedOutline?.setStyle({ weight: 3, dashArray: "5 5" });
            highlightedOutline = outline
              .setStyle({ weight: 5, dashArray: undefined })
              .bringToFront();
            showAmount(amount);
            updateLabels();
          }
        });
        const tooltip = L.tooltip({
          permanent: true,
          interactive: true,
          direction: "bottom",
          className: "amount-label",
          opacity: 1,
        }).setContent(caption);
        return {
          amount,
          sideMeters,
          outline,
          tooltip,
          corners,
        };
      });

      updateOutlines = () => {
        for (const entry of outlines) {
          entry.corners = squareCorners(entry.sideMeters);
          entry.outline.setLatLngs(entry.corners);
        }
        updateLabels();
      };

      function updateLabels() {
        const frame = mapElement.getBoundingClientRect();
        const padding = 6;
        /** @type {DOMRect[]} */
        const occupied = [];
        const zoomControl = mapElement.querySelector(".leaflet-control-zoom");
        if (zoomControl) occupied.push(zoomControl.getBoundingClientRect());

        const ordered = [...outlines].sort(
          (left, right) =>
            Number(right.amount === activeAmount) -
              Number(left.amount === activeAmount) ||
            Number(Boolean(right.amount[2])) - Number(Boolean(left.amount[2])),
        );

        /** @param {import("leaflet").Tooltip} tooltip */
        function hideLabel(tooltip) {
          tooltip.getElement()?.setAttribute("hidden", "");
          tooltip.removeFrom(currentMap);
        }

        for (const { amount, corners, tooltip } of ordered) {
          const east = currentMap.latLngToContainerPoint(corners[0]);
          const west = currentMap.latLngToContainerPoint(corners[3]);
          const y = (east.y + west.y) / 2;
          const left = Math.max(west.x, padding);
          const right = Math.min(east.x, frame.width - padding);

          if (
            east.x - west.x < 28 ||
            left > right ||
            y < 0 ||
            y > frame.height
          ) {
            hideLabel(tooltip);
            continue;
          }

          // Try several points along the top edge before hiding a conflicting label.
          const positions = [(left + right) / 2, left, right];
          tooltip.getElement()?.removeAttribute("hidden");
          tooltip
            .setLatLng(currentMap.containerPointToLatLng([positions[0], y]))
            .addTo(currentMap);
          const element = tooltip.getElement();
          if (!element) continue;
          /** @type {("top" | "bottom")[]} */
          const directions = amount[2] ? ["bottom", "top"] : ["bottom"];
          const placements = directions.flatMap((direction) =>
            positions.map((x) => ({ x, direction })),
          );
          const placed = placements.some(({ x, direction }) => {
            tooltip.options.direction = direction;
            tooltip.setLatLng(currentMap.containerPointToLatLng([x, y]));
            const box = element.getBoundingClientRect();
            const inside =
              box.left >= frame.left + padding &&
              box.right <= frame.right - padding &&
              box.top >= frame.top + padding &&
              box.bottom <= frame.bottom - padding;
            const overlaps = occupied.some(
              (other) =>
                box.left < other.right + padding &&
                box.right > other.left - padding &&
                box.top < other.bottom + padding &&
                box.bottom > other.top - padding,
            );
            if (!inside || overlaps) return false;
            occupied.push(box);
            return true;
          });

          if (!placed) hideLabel(tooltip);
        }
      }

      currentMap.on("click", ({ latlng }) => {
        if (pickingLocation) chooseMapPoint(latlng);
      });
      L.control.scale({ imperial: false }).addTo(currentMap);
      currentMap.setView(location.coordinates, initialZoom, { animate: false });
      updateLabels();
      currentMap.on("moveend resize", updateLabels);
      mapReady = true;
      observer = new ResizeObserver(() => {
        const size = currentMap.getSize();
        if (
          size.x !== mapElement.clientWidth ||
          size.y !== mapElement.clientHeight
        ) {
          currentMap.invalidateSize();
        }
      });
      observer.observe(mapElement);
    }

    initMap().catch(() => {
      if (!disposed) mapError = "地図を初期化できませんでした。";
    });
    return () => {
      disposed = true;
      updateOutlines = undefined;
      observer?.disconnect();
      map?.remove();
    };
  }
</script>

<svelte:head>
  <title>金額を面積で見る | Open Data Viz</title>
</svelte:head>

<div class="visualization-page visualization-page--chart-first">
  <main class="page-content">
    <WorkspaceHeader title="金額を面積で見る" />
    <div class="workspace">
      <aside class="details-column" aria-label="金額の比較">
        <p class="intro">
          <strong>1万円=1m²</strong>
          金額を1万円あたり1m²に換算し、正方形で地図上に表示します。たとえば100万円は100m²です。正方形の中心または左下角を基準地点に合わせて、金額ごとの面積を比べられます。
        </p>
        <p class="inspiration-note">
          大きな数値を視覚化する発想は、<a
            href="https://www.not-ship.com/large-numbers/"
            target="_blank"
            rel="noopener noreferrer">Not-Shipの記事</a
          >にインスパイアされています。
        </p>
        <label for="map-center">基準地点</label>
        <select
          id="map-center"
          value={pickingLocation ? "pick-on-map" : location.id}
          onchange={(event) => selectLocation(event.currentTarget.value)}
        >
          {#each locations as option (option.id)}
            <option value={option.id}>{option.name}</option>
          {/each}
          {#if location.id === "custom"}
            <option value="custom">指定地点</option>
          {/if}
          <option value="pick-on-map" disabled={!mapReady}>地図から選ぶ</option>
        </select>
        <label for="square-alignment">正方形の揃え方</label>
        <select
          id="square-alignment"
          value={squareAlignment}
          onchange={(event) =>
            setSquareAlignment(
              /** @type {"center" | "bottom-left"} */ (
                event.currentTarget.value
              ),
            )}
        >
          <option value="center">中心を揃える</option>
          <option value="bottom-left">左下の角を揃える</option>
        </select>
        <p class="map-note">
          ラベルを選ぶと金額と出典が表示されます。地図上では投影の影響で形状が歪んで見えることがあります。面積は球面モデルによる近似です。
        </p>
        <div aria-live="polite">
          {#if activeAmount}
            {@const [yen, label, details] = activeAmount}
            {@const area = yen / 10_000}
            {@const side = Math.sqrt(area)}
            <section
              id="amount-detail"
              class="amount-detail"
              aria-labelledby="amount-detail-title"
            >
              <h2 id="amount-detail-title">{label}</h2>
              <dl>
                <div>
                  <dt>換算に使った金額</dt>
                  <dd>{formatFullYen(yen)}</dd>
                </div>
                {#if details?.shareOfTotal !== undefined}
                  <div>
                    <dt>全体に占める割合</dt>
                    <dd>{number.format(details.shareOfTotal * 100)}％</dd>
                  </div>
                {/if}
                <div>
                  <dt>面積</dt>
                  <dd>
                    {area >= 1e6
                      ? number.format(area / 1e6) + " km²"
                      : number.format(area) + " m²"}
                  </dd>
                </div>
                <div>
                  <dt>一辺の長さ</dt>
                  <dd>
                    {side >= 1e3
                      ? number.format(side / 1e3) + " km"
                      : number.format(side) + " m"}
                  </dd>
                </div>
              </dl>
              {#if details}
                <p class="data-note">{details.note}</p>
                {#if details.detailNote}
                  <p class="data-note">{details.detailNote}</p>
                {/if}
                <h3 class="source-heading">出典</h3>
                <ul class="sources">
                  {#each details.sources as source (source.href)}
                    <li>
                      <a
                        href={source.href}
                        target="_blank"
                        rel="noopener noreferrer">{source.label}</a
                      >
                    </li>
                  {/each}
                </ul>
              {/if}
            </section>
          {/if}
        </div>
        <details class="amounts">
          <summary>金額と出典</summary>
          {#each sourceGroups as group (group.label)}
            <h2>{group.label}</h2>
            <ul>
              {#each group.amounts as [yen, label, details] (label)}
                <li>
                  <strong>{amountCaption(yen, label)}</strong>
                  {#if details}
                    <p class="data-note">{details.note}</p>
                    <h3 class="source-heading">出典</h3>
                    <ul class="sources">
                      {#each details.sources as source (source.href)}
                        <li>
                          <a
                            href={source.href}
                            target="_blank"
                            rel="noopener noreferrer">{source.label}</a
                          >
                        </li>
                      {/each}
                    </ul>
                  {/if}
                </li>
              {/each}
            </ul>
          {/each}
        </details>
        <LicenseLink />
      </aside>

      <section
        id="budget-map"
        class="chart-panel map-panel"
        aria-label={`${location.name}を基準とした面積の地図`}
      >
        {#if pickingLocation}
          <div class="pick-controls">
            <p role="status">
              基準にしたい地点をクリック・タップしてください。
            </p>
            <button onclick={() => (pickingLocation = false)}
              >指定をキャンセル</button
            >
          </div>
        {/if}
        <div class={["map-frame", { picking: pickingLocation }]}>
          <div class="map" {@attach attachMap}></div>
        </div>
        {#if mapError || tileError}
          <p class="map-status" role="status">
            {mapError || "一部の地図タイルを読み込めませんでした。"}
          </p>
        {/if}
      </section>
    </div>
  </main>
</div>

<style>
  .details-column {
    display: flex;
    flex-direction: column;
  }

  .details-column :global(.cc-icons--workspace) {
    margin-top: auto;
  }

  p {
    margin: 0;
  }

  .intro {
    margin-bottom: 1rem;
  }

  .intro strong {
    display: block;
    margin-bottom: 0.25rem;
    font-size: 1.4rem;
  }

  .map-note {
    margin-top: 0.75rem;
    color: #4f625b;
    font-size: 0.8125rem;
  }

  label {
    display: block;
    font-weight: 700;
    margin-bottom: 0.5rem;
  }
  select,
  button {
    font: inherit;
    color: inherit;
    border: 1px solid #aebdb7;
    border-radius: 0.4rem;
    background: #fff;
  }
  select {
    width: 100%;
    padding: 0.6rem;
  }
  button {
    padding: 0.35rem 0.65rem;
    font-size: 0.875rem;
    cursor: pointer;
  }
  button:disabled {
    cursor: default;
    opacity: 0.6;
  }
  .amounts {
    margin-top: 1rem;
    padding-top: 0.8rem;
    border-top: 1px solid #d5ddda;
    font-size: 0.875rem;
  }
  .inspiration-note {
    margin: -0.55rem 0 1rem;
    color: #4f625b;
    font-size: 0.8rem;
  }
  summary {
    cursor: pointer;
    font-weight: 700;
  }
  .amounts h2 {
    font-size: 1rem;
    margin: 1rem 0 0.4rem;
  }
  .amounts ul {
    list-style: none;
    padding: 0;
    margin: 0;
  }
  .amounts li + li {
    margin-top: 0.55rem;
  }
  .data-note {
    margin-top: 0.2rem;
    color: #4f625b;
  }
  .sources {
    list-style: none;
    padding: 0;
    margin: 0;
  }

  .source-heading {
    margin: 0.5rem 0 0.25rem;
    font-size: 0.875rem;
  }

  .amount-detail {
    margin-top: 1rem;
    padding: 0.8rem;
    border: 1px solid #d5ddda;
    border-radius: 0.4rem;
    scroll-margin-top: 1rem;
  }

  .amount-detail h2 {
    margin: 0;
    font-size: 1.125rem;
  }

  .amount-detail dl {
    margin: 0.75rem 0;
    display: grid;
    gap: 0.6rem;
  }

  .amount-detail dt {
    font-size: 0.875rem;
    color: #4f625b;
  }

  .amount-detail dd {
    margin: 0;
    font-size: 1.125rem;
    font-weight: 700;
  }

  .amount-detail .data-note,
  .amount-detail .sources,
  .amount-detail .source-heading {
    font-size: 0.875rem;
  }

  .pick-controls {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 0.5rem;
    padding: 0.55rem 0.7rem;
    background: #eaf2f8;
    font-size: 0.875rem;
  }

  .map-panel {
    position: relative;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    padding: 0;
  }

  .map-frame {
    position: relative;
    flex: 1;
    min-height: 0;
  }

  .picking .map {
    cursor: crosshair;
  }

  .map {
    width: 100%;
    height: 100%;
    background: #e5ebe8;
    isolation: isolate;
  }
  .map :global(.amount-label) {
    color: #203a49;
    font:
      700 0.8125rem/1.25 system-ui,
      sans-serif;
    padding: 0;
  }

  .map :global(.amount-label[hidden]) {
    display: none;
  }

  .map :global(.amount-label button) {
    display: block;
    padding: 0.2rem 0.4rem;
    border: 0;
    border-radius: inherit;
    background: transparent;
    cursor: pointer;
    font: inherit;
  }

  .map :global(.amount-label button:hover) {
    text-decoration: underline;
  }

  .map :global(.amount-label button:focus-visible) {
    outline: 2px solid #245ba7;
    outline-offset: 1px;
  }

  .map-status {
    position: absolute;
    z-index: 500;
    inset: auto 0.75rem 0.75rem;
    padding: 0.55rem 0.7rem;
    font-size: 0.8125rem;
    color: #4f625b;
  }
  .map-status {
    background: #fff2e1;
  }

  @media (max-width: 50rem) {
    .map {
      height: clamp(21rem, 62dvh, 42rem);
    }
  }
</style>
