#!/usr/bin/env bash
# Prints the version of the next release, or nothing if the last release already has this state.
#
# The commits since the last release decide: a breaking change ("feat!:") raises the first number,
# a feature ("feat:") the second and everything else the third. Before 1.0.0, a breaking change
# raises the second number.
set -euo pipefail

last="$(git describe --tags --abbrev=0 --match 'v[0-9]*.[0-9]*.[0-9]*' 2>/dev/null || true)"
if [ -z "$last" ]; then
  echo "0.1.0"
  exit
fi
if [ "$(git rev-list --count "$last..HEAD")" -eq 0 ]; then
  exit
fi

IFS=. read -r major minor patch <<< "${last#v}"
subjects="$(git log --format=%s "$last..HEAD")"
bodies="$(git log --format=%b "$last..HEAD")"

if grep -qE '^[a-z]+(\([^)]*\))?!:' <<< "$subjects" || grep -q '^BREAKING CHANGE:' <<< "$bodies"; then
  change=breaking
elif grep -qE '^feat(\([^)]*\))?:' <<< "$subjects"; then
  change=feature
else
  change=fix
fi

if [ "$change" = breaking ] && [ "$major" -gt 0 ]; then
  echo "$((major + 1)).0.0"
elif [ "$change" != fix ]; then
  echo "$major.$((minor + 1)).0"
else
  echo "$major.$minor.$((patch + 1))"
fi
