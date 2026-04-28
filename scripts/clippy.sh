#!/usr/bin/env sh

set -eu

cd "$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P)"/..

cargo +stable hack check \
    --feature-powerset --exclude-features default \
    --version-range .. \
    --frozen \
    --lib --quiet

cargo +nightly hack clippy \
    --feature-powerset --exclude-features default \
    --frozen \
    --lib --quiet -- -D warnings
