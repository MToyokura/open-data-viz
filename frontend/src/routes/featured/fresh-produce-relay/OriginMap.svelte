<script>
  import "leaflet/dist/leaflet.css";
  import { FRESH_PRODUCE_GEOJSON_PATH } from "./freshProduceData.js";
  import {
    createOkinawaInsetGeojson,
    prefectureKey,
  } from "../../vegetable_production_relay/utils/relayMap.js";

  /** @typedef {{origin_label: string, share: number}} OriginShare */
  /** @typedef {import("../../vegetable_production_relay/constants/types.js").GeoCollection} GeoCollection */

  /** @type {{shares: OriginShare[]}} */
  let { shares } = $props();
  let loading = $state(true);
  let error = $state("");
  let geoLayer = $state.raw(
    /** @type {import("leaflet").GeoJSON | null} */ (null),
  );

  /** @param {{properties?: Record<string, unknown>} | null | undefined} feature */
  function originName(feature) {
    return prefectureKey(String(feature?.properties?.N03_001 ?? "").trim());
  }

  /** @param {{properties?: Record<string, unknown>} | null | undefined} feature @param {Map<string, number>} sharesByOrigin */
  function styleForOrigin(feature, sharesByOrigin) {
    const share = sharesByOrigin.get(originName(feature)) ?? 0;
    return {
      color: "#ffffff",
      weight: 0.65,
      fillColor: share > 0 ? "#16705a" : "#e8eee8",
      fillOpacity: share > 0 ? 0.24 + Math.sqrt(share) * 0.72 : 1,
    };
  }

  $effect(() => {
    const currentShares = new Map(
      shares.map((row) => [row.origin_label, row.share]),
    );
    const layer = geoLayer;
    if (!layer) return;
    layer.setStyle((feature) => styleForOrigin(feature, currentShares));
    layer.eachLayer((child) => {
      /** @type {import("leaflet").Layer & {feature?: {properties?: Record<string, unknown>}}} */
      const featureLayer = child;
      const name = originName(featureLayer.feature);
      const share = currentShares.get(name);
      featureLayer.unbindTooltip();
      featureLayer.bindTooltip(
        share === undefined
          ? `${name}: 正の表示数量なし`
          : `${name}: ${(share * 100).toFixed(1)}%`,
      );
    });
  });

  /** @param {HTMLDivElement} host */
  function attachMap(host) {
    /** @type {import("leaflet").Map | undefined} */
    let map;
    /** @type {IntersectionObserver | undefined} */
    let observer;
    let cancelled = false;

    async function renderMap() {
      if (cancelled) return;
      loading = true;
      error = "";
      try {
        const response = await fetch(FRESH_PRODUCE_GEOJSON_PATH);
        if (!response.ok) throw new Error(`GeoJSON HTTP ${response.status}`);
        /** @type {GeoCollection} */
        const original = await response.json();
        if (
          !Array.isArray(original.features) ||
          original.features.length < 40
        ) {
          throw new Error("都道府県地図データの形式が想定と異なります");
        }
        const L = await import("leaflet");
        if (cancelled || !host) return;
        const inset = createOkinawaInsetGeojson(original, [41, 131]);
        const initialShareMap = new Map(
          shares.map((row) => [row.origin_label, row.share]),
        );
        map = L.map(host, {
          attributionControl: false,
          zoomControl: false,
          scrollWheelZoom: false,
          doubleClickZoom: false,
          dragging: false,
          touchZoom: false,
          boxZoom: false,
          keyboard: false,
        });
        const layer = L.geoJSON(
          /** @type {import("geojson").GeoJsonObject} */ (
            /** @type {unknown} */ (inset.geojson)
          ),
          {
            style: (feature) => styleForOrigin(feature, initialShareMap),
            onEachFeature: (feature, layerFeature) => {
              const name = originName(feature);
              const share = initialShareMap.get(name);
              layerFeature.bindTooltip(
                share === undefined
                  ? `${name}: 正の表示数量なし`
                  : `${name}: ${(share * 100).toFixed(1)}%`,
              );
            },
          },
        ).addTo(map);
        geoLayer = layer;
        map.fitBounds(layer.getBounds(), { padding: [6, 6] });
        loading = false;
      } catch (cause) {
        if (cancelled) return;
        error =
          cause instanceof Error ? cause.message : "地図を読み込めませんでした";
        loading = false;
      }
    }

    observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((entry) => entry.isIntersecting)) {
          observer?.disconnect();
          void renderMap();
        }
      },
      { rootMargin: "160px" },
    );
    observer.observe(host);

    return () => {
      cancelled = true;
      observer?.disconnect();
      map?.remove();
    };
  }
</script>

<div class="map-wrap">
  <div
    {@attach attachMap}
    class="origin-map"
    role="img"
    aria-label="産地都道府県ごとの卸売数量シェアを示す日本地図"
  ></div>
  {#if loading}<p class="map-state" role="status">
      地図データを読み込み中です。
    </p>{/if}
  {#if error}<p class="map-state" role="alert">
      地図を表示できません: {error}
    </p>{/if}
  <p class="map-note">
    色が濃いほど、都道府県内訳数量のシェアが大きいことを示します。詳しい値は産地一覧を参照してください。
  </p>
  <div class="map-legend" aria-label="地図のシェア凡例">
    <span><i class="share-swatch" style="--swatch-opacity: 0.24"></i>0%</span>
    <span><i class="share-swatch" style="--swatch-opacity: 0.75"></i>50%</span>
    <span><i class="share-swatch" style="--swatch-opacity: 0.96"></i>100%</span>
  </div>
</div>

<style>
  .map-wrap {
    position: relative;
  }
  .origin-map {
    min-height: 20rem;
    width: 100%;
    background: #f8faf7;
  }
  .map-state {
    margin: 0.5rem 0;
    color: #59665e;
  }
  .map-note {
    margin: 0.5rem 0 0;
    color: #59665e;
    font-size: 0.9rem;
  }
  .map-legend {
    display: flex;
    flex-wrap: wrap;
    gap: 0.8rem;
    margin-top: 0.5rem;
    font-size: 0.8rem;
  }
  .map-legend span {
    display: inline-flex;
    align-items: center;
    gap: 0.3rem;
  }
  .share-swatch {
    width: 0.8rem;
    height: 0.8rem;
    border: 1px solid #6d7d72;
    background: rgb(22 112 90 / var(--swatch-opacity));
  }
</style>
