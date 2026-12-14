#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
lab=$(cd "$(dirname "$0")" && pwd)
repo=${SOURCE_REPO:-$(cd "$lab/../.." && pwd)}
: "${OLD_CELLC:?supply the absolute path to the v14 compiler}"
: "${CELLC:?supply the absolute path to the v16 compiler}"
stage=$(mktemp -d "${TMPDIR:-/tmp}/vm-authoring.XXXXXXXX")
trap 'rm -rf "$stage"' EXIT
git -C "$repo" archive "$(cat "$lab/source.rev")" | tar -x -C "$stage"
cd "$stage"
git apply --unidiff-zero --whitespace=error-all "$lab/comparison.patch"
"$repo/scripts/study-deps.sh" "$repo"
mkdir -p target/artifacts
reference=${REFERENCE_DIR:-"$repo/target/reference"}
if [[ -d "$reference" ]]; then ln -s "$reference" target/reference; fi
export ARTIFACT_DIR="$stage/target/current"
node "$lab/verify.mjs"
export OLD_ARTIFACT="$stage/target/control.elf"
export NEW_ARTIFACT="$ARTIFACT_DIR/research_failure-abi_source_src_funds.cell-unlock.elf"
"$OLD_CELLC" ./research/failure-abi/source/src/funds.cell --entry-lock unlock --target riscv64-elf --target-profile ckb -o "$OLD_ARTIFACT"
echo "ae9a20114ea98383edfbf5668f75e0a80d74f1ccf28fbdaa26b6c72564f0de12  $OLD_ARTIFACT" | sha256sum --check
cargo test --locked --test replay -- authoring_pair --nocapture
cmp "$lab/vm.json" target/authoring.json
