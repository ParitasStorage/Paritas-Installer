#!/bin/bash
# Compares the release keys this program takes (src/release-key.pub) with
# those Paritas' updater takes (crates/paritasd/release-key.pub in
# ParitasStorage/Paritas), which have to be the same:
#
#   tools/check-keys.sh          # with the runtime on GitHub, branch main
#   tools/check-keys.sh FILE     # with a file, such as a clone's
#
# The order and the comments do not matter. Needs: git, for the first.
set -euo pipefail
ours=$(cd "$(dirname "$0")/.." && pwd)/src/release-key.pub
keys() { tr -d '\r' | sed -e '/^untrusted comment:/d' -e '/^ *$/d' | LC_ALL=C sort; }
if [ $# -gt 0 ]; then
  theirs=$(keys < "$1")
else
  work=$(mktemp -d)
  trap 'rm -rf "$work"' EXIT
  # Not from raw.githubusercontent.com, which is minutes behind a push.
  git clone -q --depth 1 --filter=blob:none --no-checkout https://github.com/ParitasStorage/Paritas "$work/runtime"
  theirs=$(git -C "$work/runtime" show HEAD:crates/paritasd/release-key.pub | keys)
fi
if [ "$(keys < "$ours")" = "$theirs" ]; then
  echo "the same keys: $(printf '%s\n' "$theirs" | wc -l)"
else
  echo "the installer and the updater take different release keys:" >&2
  diff <(keys < "$ours") <(printf '%s\n' "$theirs") | sed -n 's/^</  only the installer:/p; s/^>/  only the updater:  /p' >&2
  exit 1
fi
