#!/usr/bin/env bash
# Everything that has to be right before a change lands.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo fmt --all --check

# A crate stays small enough to compile quickly and to be taken by itself. Tests don't count.
for crate in crates/*; do
  lines=$(find "$crate/src" -name '*.rs' -exec cat {} + | wc -l)
  if [ "$lines" -gt 15000 ]; then
    echo "$crate has $lines lines without its tests; 15000 are the limit" >&2
    exit 1
  fi
done

cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace --no-fail-fast

# The recorded answers are unchanged copies: each file but the README has its line in the list, and no line is without its file.
for sums in crates/*/fixtures/SHA256SUMS; do
  (
    cd "$(dirname "$sums")"
    shasum -a 256 --check --quiet SHA256SUMS
    diff <(cut -c67- SHA256SUMS | LC_ALL=C sort) \
      <(find . -type f ! -path ./README.md ! -path ./SHA256SUMS ! -name .DS_Store | cut -c3- | LC_ALL=C sort)
  )
done
