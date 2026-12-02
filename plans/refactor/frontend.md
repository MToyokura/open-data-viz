# Frontend CSS refactor

Consolidate text sizes into a shared scale and put styles next to the markup that owns them. This is the CSS portion of the [Stage 2 frontend refactor](index.md#stage-2--frontend-refactor). Keep data loading and chart behavior outside the migration.

## Audit

| Area | Current evidence | Opportunity |
| --- | --- | --- |
| Global stylesheet | [app.html](../../frontend/src/app.html) loads the 1,049-line [global.css](../../frontend/static/global.css). It contains root tokens, element defaults, UI primitives, workspace selectors, and styles for the homepage, articles, header, and license links. | Keep one app-wide entry point for tokens and defaults. Split style ownership by the markup each rule serves. |
| Repeated typography | The two selector components in [commodity prices](../../frontend/src/routes/commodity_prices/Selectors.svelte) and [CPI](../../frontend/src/routes/consumer_price_index/Selectors.svelte) both use `0.875rem` for search labels and empty results. [Budget area](../../frontend/src/routes/budget_area/+page.svelte), [vegetable relay](../../frontend/src/routes/vegetable_production_relay/+page.svelte), and [asset distribution](../../frontend/src/routes/asset_distribution/+page.svelte) set local heading or detail sizes. Budget area also sizes a Leaflet amount label through a `font` shorthand. | Map each use to a text role. Pilot the scale on selectors and shared workspace text before the denser map and detail views. |
| Editorial typography | Global article styles use several close values for metadata, captions, and prose, including `1.02rem` desktop and `0.98rem` at `40rem`. The homepage hero and article title each use a distinct fluid `clamp()`. The [CPI explainer](../../frontend/src/routes/articles/understanding_consumer_price_index/+page.svelte) also sets local text sizing. | Normalize the near-duplicate sizes and retain the two fluid display roles. Check Japanese heading wrapping and body readability when changing article text. |
| Component boundaries | [ReferencePanel](../../frontend/src/lib/ReferencePanel.svelte) styles slotted headings and notes within its wrapper, and also emits unqualified global rules for `.reference-table` and its links. [ReferenceTable](../../frontend/src/lib/ReferenceTable.svelte) renders that markup. [LicenseLink](../../frontend/src/lib/LicenseLink.svelte) gets its styles globally, and budget area reaches into its workspace variant. | Give the table its own styles after checking all class consumers. Move license presentation into the component and give budget area a layout hook if it needs one. Keep snippet styling under the panel wrapper. |
| Visualization styles | [SplitSankey](../../frontend/src/routes/social_security_budget_flow/SplitSankey.svelte), [VegetableSankey](../../frontend/src/routes/vegetable_production_relay/VegetableSankey.svelte), and [DistributionChart](../../frontend/src/routes/asset_distribution/DistributionChart.svelte) already consume chart or tooltip tokens. The budget map qualifies its generated labels under `.map`, while [RelayMap](../../frontend/src/routes/vegetable_production_relay/RelayMap.svelte) emits several unqualified marker rules. ECharts also renders text from JavaScript options and library defaults. | Keep chart typography roles and their geometry under review. Qualify generated DOM rules with the owning map wrapper wherever the elements are descendants of that wrapper. |
| Responsive rules | Workspace columns and disclosure behavior use `50rem` in global CSS, several routes, [useResponsivePanels](../../frontend/src/lib/useResponsivePanels.svelte.js), and budget area JavaScript. The chart scroll viewport uses `48rem`. | Document both thresholds by purpose and test CSS and JS together. Keep the other thresholds tied to the layout each serves. |

## Proposed type scale

Define the scale once in `:root` using `rem`. Start with the values already in use across the app, and confirm the near-size merges with screenshots. A size describes the intended hierarchy, so map by role before comparing the old number.

| Token | Proposed value | Typical uses |
| --- | --- | --- |
| `--font-size-xs` | `0.8125rem` | Dense metadata and detail labels |
| `--font-size-sm` | `0.875rem` | Search labels, helper text, captions, and compact controls |
| `--font-size-md` | `1rem` | Body, form controls through inheritance, and compact headings |
| `--font-size-lg` | `1.125rem` | Reference and panel headings, mobile workspace title |
| `--font-size-xl` | `1.25rem` | Desktop workspace title and prominent panel headings |
| `--font-size-2xl` | `1.5rem` | Article section headings and the error title |

Keep `--chart-font-size-title`, `--chart-font-size-label`, `--chart-font-size-detail`, and `--tooltip-font-size` as role names. Alias the last three to `md`, `xs`, and `sm` respectively. Review the current `1.1875rem` chart title with loaded charts before choosing a scale step, since text width can affect label placement. Give the homepage hero and article title named fluid roles with their current `clamp()` values. Keep relative ornament sizing such as the article anchor's `0.8em` tied to the surrounding text. Preserve existing weights and line heights during the size migration, including the article prose line height.

## E2E coverage before implementation

Use deterministic fixtures and get these checks passing against the current CSS before changing it.

1. Extend the existing loaded CPI smoke test to resize across the `50rem` workspace breakpoint in both directions. Check that chart and controls stay reachable, disclosures follow the mobile and desktop layout, and the plotted series survives resizing. The commodity prices test already checks narrow chart scrolling, and asset distribution already covers resizing on its own route.
2. Add a budget area check with a fixture that renders a Leaflet amount label. At a narrow viewport, verify that the label can receive visible keyboard focus, opens the corresponding details, and fits within the page layout. This covers generated markup and scoped styles that the generic workspace audit misses.
3. Extend the CPI explainer smoke test at 320px. Verify that the article heading, formula, and chart remain reachable, the page has no horizontal overflow, and the heading permalink is visible on keyboard focus.

Capture before-and-after screenshots as review artifacts. Assert layout and interaction in Playwright so intentional changes to font sizes can be reviewed without locking tests to the old values.

## Implementation order

1. **Capture baselines.** Record representative desktop and narrow mobile screenshots and computed sizes before changing CSS. Include the homepage, an article with charts and formulas, the error page, both selector routes, budget area, vegetable relay, asset distribution, and social security. Capture loaded, empty, and error states where applicable.
2. **Add and adopt the scale in place.** Keep the current stylesheet entry point for this pass. Tokenize body and compact text, the chart aliases, and shared workspace headings first, then migrate route-local headings, details, and article prose. Include `font` shorthand and inherited text in the inventory. Review near-size merges such as `1.1rem` to `lg` and article date text from `0.82rem` to `xs`. Check both Leaflet labels and ECharts output. If an ECharts text role is included in the migration, resolve its token to a numeric pixel size at the browser rendering boundary and verify that its layout still fits.
3. **Move rules to their owners in small batches.** Keep tokens, document defaults, focus and form defaults, and genuinely shared primitives such as `.ui-panel` and `.ui-table` under the app-wide stylesheet entry point. Move homepage rules to the home page, article-wide descendant typography under the articles layout wrapper, and chart, heading, and license styles into their respective components where those components own the markup. Check all consumers of `.page-heading` and `.wordmark` before moving rules because the root layout also renders them. Keep the shared workspace grid, series controls, and chart-scroll classes together in a shared workspace stylesheet while they serve multiple routes. Use scoped styles for route-specific layout and a custom property where the parent needs to supply a value to a child. Check cascade order, Svelte's added selector specificity, and styles that need to reach child components or generated DOM after each move. Preserve base-path asset loading if changing the stylesheet entry point.
4. **Consolidate matching patterns.** Compare the two selectors' fieldsets, search labels, scroll lists, checkbox states, and empty messages after token adoption. Extract shared styles where markup and interaction match. Keep CPI hierarchy indentation and route-specific selection behavior with their route. Use the existing spacing, border, and surface tokens for equivalent repeated values in the files touched by this pass.

## Verification

- Run `npm run check`, `npm run build`, and `npm test` from `frontend/`. Verify the production build under the configured base path.
- Reuse the [responsive audit](../../frontend/e2e/responsive-visual-audit.test.js), [route smoke tests](../../frontend/e2e/route-smoke.test.js), and [keyboard focus audit](../../frontend/e2e/keyboard-focus-audit.test.js). The responsive audit covers five visualization routes with unavailable data. Supplement it with loaded charts and maps and with CPI, budget area, marine fishery, home, articles, and the error route.
- Compare screenshots at 320px and desktop widths and check just below, at, and above the existing workspace and chart-scroll thresholds. Confirm Japanese titles wrap, long URLs remain usable, focus outlines stay visible, horizontal chart scrolling stays inside its container, and mobile disclosure state tracks the workspace layout when resizing. Check map labels, chart axes, and tooltips with data loaded.
- Finish when app-owned CSS text sizes resolve to the scale, a documented chart or fluid display role, or an intentional relative size. Review raw `font-size` and `font` declarations across `frontend/src` and `frontend/static`, confirm shared rules have an identifiable owner, and record intended visual differences against the baseline.
