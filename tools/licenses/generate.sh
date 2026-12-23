#!/usr/bin/env bash
# Writes the licences of all Rust libraries in the two programs. Needs cargo-about.
set -euo pipefail

cd "$(dirname "$0")/../.."
for program in player settings; do
  case "$program" in
    player) manifest=crates/ambience-service/Cargo.toml ;;
    settings) manifest=apps/settings/src-tauri/Cargo.toml ;;
  esac
  cargo about generate --locked --fail --manifest-path "$manifest" \
    --config tools/licenses/about.toml --output-file "licenses/THIRD_PARTY_RUST_$program.html" \
    tools/licenses/about.hbs
done
