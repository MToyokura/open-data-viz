#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"

usage() {
  cat <<'USAGE'
Usage: ./data_preparation/scripts/publish.sh [--only PROJECT[,PROJECT...]] [--dry-run]

Projects:
  asset_distribution
  commodity_prices
  workers_by_age_employment_type_education_sex
  consumer_price_index
  vegetable_production_relay
  prefectures
  social_security_budget_flow
  marine_fishery_catch
  fresh_produce_paper

Without --only, all projects are published.
--dry-run collects and gzip-compresses the allowlisted files locally, then lists them without uploading.
USAGE
}

PROJECTS=(
  asset_distribution
  commodity_prices
  workers_by_age_employment_type_education_sex
  consumer_price_index
  vegetable_production_relay
  prefectures
  social_security_budget_flow
  marine_fishery_catch
  fresh_produce_paper
)
declare -A SELECTED_PROJECTS=()
ONLY_PROJECTS_SET=0
DRY_RUN=0

while (($#)); do
  case "$1" in
    --only)
      if ((ONLY_PROJECTS_SET)) || (($# < 2)) || [[ -z "$2" ]]; then
        usage >&2
        exit 2
      fi
      case "$2" in
        ,*|*,|*,,*) echo "Invalid --only list: $2" >&2; exit 2 ;;
      esac
      ONLY_PROJECTS_SET=1
      IFS=',' read -r -a requested_projects <<< "$2"
      for project in "${requested_projects[@]}"; do
        known=0
        for candidate in "${PROJECTS[@]}"; do
          if [[ "$project" == "$candidate" ]]; then
            known=1
            break
          fi
        done
        if (( ! known )); then
          echo "Unknown project for --only: $project" >&2
          usage >&2
          exit 2
        fi
        SELECTED_PROJECTS["$project"]=1
      done
      shift 2
      ;;
    --dry-run)
      DRY_RUN=1
      shift
      ;;
    --help|-h)
      usage
      exit 0
      ;;
    *)
      echo "Unknown argument: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

should_publish() {
  (( ! ONLY_PROJECTS_SET )) || [[ -n "${SELECTED_PROJECTS[$1]:-}" ]]
}

if [[ -f .env ]]; then
  set -a
  # shellcheck disable=SC1091
  source .env
  set +a
fi
if (( ! DRY_RUN )); then
  : "${GCS_BUCKET:?Set GCS_BUCKET to a gs:// bucket or prefix in .env or the environment}"
  case "$GCS_BUCKET" in
    gs://*) ;;
    *) echo "GCS_BUCKET must start with gs://" >&2; exit 1 ;;
  esac
  GCS_BUCKET="${GCS_BUCKET%/}"
  command -v gcloud >/dev/null || { echo "gcloud is required" >&2; exit 1; }
fi
command -v gzip >/dev/null || { echo "gzip is required" >&2; exit 1; }

OUTPUT="$ROOT/data_preparation/output"
WORK_DIR="$(mktemp -d)"
PUBLISH_DIR="$WORK_DIR/publish"
trap 'rm -rf "$WORK_DIR"' EXIT

copy_file() {
  local source="$1" destination="$2"
  [[ -s "$source" ]] || { echo "Missing or empty required file: $source" >&2; return 1; }
  mkdir -p "$(dirname "$PUBLISH_DIR/$destination")"
  cp "$source" "$PUBLISH_DIR/$destination"
}

copy_json_tree() {
  local source="$1" destination="$2" found=0 file relative
  [[ -d "$source" ]] || { echo "Missing required directory: $source" >&2; return 1; }
  while IFS= read -r -d '' file; do
    found=1
    relative="${file#"$source"/}"
    mkdir -p "$PUBLISH_DIR/$destination/$(dirname "$relative")"
    cp "$file" "$PUBLISH_DIR/$destination/$relative"
  done < <(find "$source" -type f \( -name '*.json' -o -name '*.geojson' \) -print0)
  (( found )) || { echo "No JSON or GeoJSON files in $source" >&2; return 1; }
}

if should_publish asset_distribution; then
  copy_file "$OUTPUT/asset_distribution/manifest.json" asset_distribution/manifest.json
  copy_json_tree "$OUTPUT/asset_distribution/items" asset_distribution/items
fi
if should_publish commodity_prices; then
  copy_file "$OUTPUT/commodity_prices/v2/meta_data/cat02_lookup.json" commodity_prices/v2/meta_data/cat02_lookup.json
  copy_file "$OUTPUT/commodity_prices/v2/meta_data/area_lookup.json" commodity_prices/v2/meta_data/area_lookup.json
  copy_json_tree "$OUTPUT/commodity_prices/v2/transformed_data" commodity_prices/v2/transformed_data
fi
if should_publish workers_by_age_employment_type_education_sex; then
  copy_file "$OUTPUT/workers_by_age_employment_type_education_sex/meta_data/options.json" workers_by_age_employment_type_education_sex/meta_data/options.json
  copy_json_tree "$OUTPUT/workers_by_age_employment_type_education_sex/transformed_data" workers_by_age_employment_type_education_sex/transformed_data
fi
if should_publish consumer_price_index; then
  copy_json_tree "$OUTPUT/consumer_price_index/transformed_data" consumer_price_index/transformed_data
fi

if should_publish vegetable_production_relay; then
  copy_file "$OUTPUT/vegetable_production_relay/products.json" vegetable_production_relay/products.json
  shopt -s nullglob
  summaries=("$OUTPUT/vegetable_production_relay"/*.summary.json)
  details=("$OUTPUT/vegetable_production_relay"/veg-*/details)
  shopt -u nullglob
  (( ${#summaries[@]} > 0 )) || { echo "No vegetable summary files found" >&2; exit 1; }
  (( ${#details[@]} > 0 )) || { echo "No vegetable detail directories found" >&2; exit 1; }
  for file in "${summaries[@]}"; do
    copy_file "$file" "vegetable_production_relay/$(basename "$file")"
  done
  for directory in "${details[@]}"; do
    product="$(basename "$(dirname "$directory")")"
    copy_json_tree "$directory" "vegetable_production_relay/$product/details"
  done
fi
if should_publish prefectures; then
  copy_file "$OUTPUT/prefectures/N03-20260101_prefecture_simplified.geojson" prefectures/N03-20260101_prefecture_simplified.geojson
fi
if should_publish social_security_budget_flow; then
  copy_file "$OUTPUT/social_security_budget_flow/catalog.json" social_security_budget_flow/catalog.json
fi
if should_publish marine_fishery_catch; then
  copy_file "$OUTPUT/marine_fishery_catch/transformed_data/catches.json" marine_fishery_catch/transformed_data/catches.json
fi
if should_publish fresh_produce_paper; then
  copy_json_tree "$OUTPUT/fresh_produce_paper/2024/indicators" fresh_produce_paper/2024/indicators
  copy_json_tree "$OUTPUT/fresh_produce_paper/2024/longitudinal" fresh_produce_paper/2024/longitudinal
fi

mapfile -d '' files < <(find "$PUBLISH_DIR" -type f \( -name '*.json' -o -name '*.geojson' \) -print0)
(( ${#files[@]} > 0 )) || { echo "No publishable files were collected" >&2; exit 1; }
if (( DRY_RUN )); then
  printf 'Dry run: collected %d files (no upload):\n' "${#files[@]}"
else
  printf 'Publishing %d files to %s:\n' "${#files[@]}" "$GCS_BUCKET"
fi
for file in "${files[@]}"; do
  gzip -n -6 -c "$file" > "$file.gz"
  mv "$file.gz" "$file"
  printf '%s (%s gzip bytes)\n' "${file#"$PUBLISH_DIR"/}" "$(wc -c < "$file")"
done

if (( DRY_RUN )); then
  exit 0
fi

mapfile -d '' json_files < <(find "$PUBLISH_DIR" -type f -name '*.json' -print0)
mapfile -d '' geojson_files < <(find "$PUBLISH_DIR" -type f -name '*.geojson' -print0)

if ((${#json_files[@]})); then
  printf 'Syncing JSON files to %s...\n' "$GCS_BUCKET"
  gcloud storage rsync "$PUBLISH_DIR" "$GCS_BUCKET" \
    --recursive \
    --checksums-only \
    --exclude='.*\.geojson$' \
    --content-type=application/json \
    --content-encoding=gzip \
    --cache-control='public, max-age=300, no-transform'
fi

if ((${#geojson_files[@]})); then
  printf 'Syncing GeoJSON files to %s...\n' "$GCS_BUCKET"
  gcloud storage rsync "$PUBLISH_DIR" "$GCS_BUCKET" \
    --recursive \
    --checksums-only \
    --exclude='.*\.json$' \
    --content-type=application/geo+json \
    --content-encoding=gzip \
    --cache-control='public, max-age=300, no-transform'
fi

echo 'Publishing complete.'
