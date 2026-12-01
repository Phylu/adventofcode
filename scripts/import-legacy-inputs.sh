#!/usr/bin/env bash
# Copy inputs/examples from an old per-year checkout (input/N.txt, input_test/N[_k].txt)
# into this repo's layout (inputs/YEAR/NN.txt, examples/YEAR/NN[-k].txt). Both dirs are gitignored.
# Usage: scripts/import-legacy-inputs.sh ../adventofcode2024 2024
set -euo pipefail
src="$1"; year="$2"; root="$(cd "$(dirname "$0")/.." && pwd)"
copy() {  # $1 = source dir, $2 = target kind
  [ -d "$src/$1" ] || return 0
  mkdir -p "$root/$2/$year"
  for f in "$src/$1"/*.txt; do
    base="$(basename "$f" .txt)"; day="${base%%_*}"; suffix=""
    [[ "$base" == *_* ]] && suffix="-${base#*_}"
    cp "$f" "$root/$2/$year/$(printf '%02d' "$day")$suffix.txt"
  done
}
copy input inputs
copy input_test examples
echo "Imported $year from $src"
