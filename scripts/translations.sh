#!/usr/bin/env bash
# How many sentences each language has, and which are missing. A person reads English in their place, as a whole.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo run --locked --quiet -p cause-check -- --translations
