#!/usr/bin/env bash
# Checks core/ with Rattle. Needs x86-64 Linux; see docs/RATTLE.md for the other requirements.
# The first run builds Rattle's compiler, which takes four to six hours.
set -euo pipefail

readonly RATTLE_COMMIT=3237c1496bb7566637d2bacf51c67d8c984d4e56
readonly RATTLE_URL=https://github.com/anthropics/rattle.git

cd "$(dirname "$0")/.."

if [[ "$(uname -s)-$(uname -m)" != Linux-x86_64 ]]; then
    echo "Rattle only supports x86-64 Linux, and this is $(uname -s)-$(uname -m)." >&2
    exit 1
fi
for tool in git cargo rustup bazel gcc; do
    command -v "$tool" >/dev/null || { echo "$tool is missing; see docs/RATTLE.md." >&2; exit 1; }
done

rattle=third_party/rattle
if [[ ! -d $rattle/.git ]]; then
    git init --quiet "$rattle"
    git -C "$rattle" remote add origin "$RATTLE_URL"
fi
if [[ "$(git -C "$rattle" rev-parse --quiet --verify HEAD || true)" != "$RATTLE_COMMIT" ]]; then
    git -C "$rattle" fetch --quiet --depth 1 origin "$RATTLE_COMMIT"
    git -C "$rattle" checkout --quiet --detach "$RATTLE_COMMIT"
fi
if [[ ! -x $rattle/rattle/build/rattle ]]; then
    (cd "$rattle/antt" && rustup target add x86_64-unknown-linux-musl)
    (cd "$rattle/rattle" && ./bootstrap.sh)
fi

bazel build //core:sidehop_core
echo "Rattle accepts sidehop_core."
