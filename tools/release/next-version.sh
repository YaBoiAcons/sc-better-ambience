#!/usr/bin/env bash
# Prints the version of the next release, or nothing if the last release already has this state.
# The website and the READMEs are not part of the app, so changes to them don't count.
#
# The commits since the last release decide: a breaking change ("feat!:") raises the first number,
# a feature ("feat:") the second and everything else the third. Before 1.0.0, a breaking change
# raises the second number.
set -euo pipefail

app=(':/' ':(top,exclude)docs' ':(top,exclude)README*.md')

last="$(git describe --tags --abbrev=0 --match 'v[0-9]*.[0-9]*.[0-9]*' 2>/dev/null || true)"
if [ -z "$last" ]; then
  echo "0.1.0"
  exit
fi
if git diff --quiet "$last" HEAD -- "${app[@]}"; then
  exit
fi

IFS=. read -r major minor patch <<< "${last#v}"
subjects="$(git log --format=%s "$last..HEAD" -- "${app[@]}")"
bodies="$(git log --format=%b "$last..HEAD" -- "${app[@]}")"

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
