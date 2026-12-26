#!/usr/bin/env bash
# Signs the setup file and writes latest.json, which tells installed apps about the release.
# Usage: sign.sh VERSION, or no version to check the preparations only.
#
# TAURI_SIGNING_PRIVATE_KEY and TAURI_SIGNING_PRIVATE_KEY_PASSWORD hold the private key. The app
# knows the public key from tauri.conf.json and refuses every update that doesn't fit it.
set -euo pipefail

setup=Better-Ambience-setup.exe
public="$(jq -r .plugins.updater.pubkey apps/settings/src-tauri/tauri.conf.json | tr -d '\r')"
if [ -z "$public" ] || [ -z "${TAURI_SIGNING_PRIVATE_KEY:-}" ]; then
  echo "Updates need a public key in tauri.conf.json and the private one in the secrets." >&2
  exit 1
fi
if [ $# -eq 0 ]; then
  exit
fi

(cd apps/settings && npx --no-install tauri signer sign --app-version "$1" "../../$setup" > /dev/null)
signature="$(tr -d '\r\n' < "$setup.sig")"

# Keys and signatures carry the number of their key pair behind two letters for the method.
number() { base64 -d | sed -n 2p | base64 -d | od -An -tx1 -j2 -N8 | tr -d ' \n'; }
if [ "$(number <<< "$public")" != "$(number <<< "$signature")" ]; then
  echo "The private key doesn't belong to the public key in tauri.conf.json." >&2
  exit 1
fi

jq -n --arg version "$1" --arg signature "$signature" --arg date "$(date -u +%Y-%m-%dT%H:%M:%SZ)" \
  --arg url "https://github.com/$GITHUB_REPOSITORY/releases/download/v$1/$setup" \
  '{version: $version, pub_date: $date,
    platforms: {"windows-x86_64": {signature: $signature, url: $url}}}' > latest.json
