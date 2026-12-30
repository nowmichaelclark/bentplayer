#!/usr/bin/env bash
# The checks of CI. Run from anywhere: bash tools/check.sh
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
echo "check.sh: all checks pass"
