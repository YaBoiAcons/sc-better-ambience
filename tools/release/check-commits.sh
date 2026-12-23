#!/usr/bin/env bash
# Usage: check-commits.sh <base> <head>
#
# Fails if a commit between the two adds a private file or shows a personal e-mail address. Deleting
# such a file later doesn't help, because it stays in the history.
set -euo pipefail

range="$1..$2"
failed=0

private='(^|/)(\.env(\..+)?|user\.cfg|CLAUDE\.md|AGENTS\.md|passphrase\.bin|places\.json|Game( Build.*)?\.log)$'
private+='|(^|/)(\.claude|internal|notes|plans)/'
private+='|\.(mp3|flac|ogg|wav|m4a|aac|p4k|capture|key|pem|pfx|p12)$'

while read -r commit; do
  short="$(git rev-parse --short "$commit")"
  while read -r file; do
    echo "::error::$short adds the private file $file"
    failed=1
  done < <(git show --format= --name-only --diff-filter=d "$commit" | grep -iE "$private" || true)

  while read -r address; do
    case "$address" in
      *@users.noreply.github.com | noreply@github.com) ;;
      *)
        echo "::error::$short shows a personal e-mail address. Use the noreply address of GitHub."
        failed=1
        ;;
    esac
  done < <(git show --no-patch --format='%ae%n%ce' "$commit" | sort -u)
done < <(git rev-list "$range")

exit "$failed"
