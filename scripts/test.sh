#!/usr/bin/env sh

set -eu

cd "$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P)"/..

cargo +stable hack nextest run \
    --feature-powerset \
    --show-progress only --no-input-handler \
    --frozen \
    --cargo-quiet --no-tests pass

cargo +stable hack test \
    --feature-powerset \
    --frozen \
    --doc --quiet

cargo +nightly hack nextest run \
    --feature-powerset \
    --show-progress only --no-input-handler \
    --frozen \
    --cargo-quiet --no-tests pass

cargo +nightly hack test \
    --feature-powerset \
    --frozen \
    --doc --quiet
