#!/usr/bin/env bash
# Runs the tests of the graphical app. With `--snapshots FOLDER`, draws its screens there instead.
set -euo pipefail

cd "$(dirname "$0")/.."
source scripts/swift-env.sh

if [[ "${1:-}" == --snapshots ]]; then
    swift run --package-path ui ${swift_flags[@]+"${swift_flags[@]}"} Snapshots "$2"
else
    swift test --package-path ui ${swift_flags[@]+"${swift_flags[@]}"} "$@"
fi
