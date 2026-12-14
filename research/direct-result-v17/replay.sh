#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
lab=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$lab/../.." && pwd)
compiler=$(realpath "${1:?provide a CellScript checkout with the pinned revision}")
sdk=$(realpath "${2:?provide ckb-sdk-rust at v5.1.0}")
mkdir -p "$repo/target"
trial=$(mktemp -d "$repo/target/direct-result.XXXXXXXX")
printf 'Pair evidence in %s\n' "$trial"
stage="$trial/work"
mkdir -p "$stage"/{compiler,ckb-sdk-rust,host,manual/src,after/src}
trap 'rm -r -- "$stage"' EXIT
git -C "$repo" archive def16a795c9cbc63ede5a590c43c55b8e59c4c94 research/checked-bytes-v17 | tar -xf - -C "$stage"
controls="$stage/research/checked-bytes-v17"
git -C "$sdk" archive 1fbf3d4c9b35ef90bdb9e6621a8d26edde6325ce | tar -xf - -C "$stage/ckb-sdk-rust"
git -C "$compiler" archive "$(cat "$lab/compiler.rev")" | tar -xf - -C "$stage/compiler"
git -C "$repo" archive "$(cat "$controls/source.rev")" | tar -xf - -C "$stage/host"
cp "$stage/host/research/argument-cost/manual.cell" "$stage/manual/src/funds.cell"
cp "$lab/src/funds.cell" "$stage/after/src/"
cp "$stage/compiler/examples/checked-bytes/checked.cell" "$stage/after/src/"
(cd "$stage/after" && git apply --unidiff-zero --whitespace=error-all "$lab/profile.patch")
cp "$stage/after/src/checked.cell" "$trial/checked.cell"
export CARGO_TARGET_DIR="$repo/target/checked-bytes-compiler"
(cd "$stage/compiler" && cargo build --locked -p cellscript --bin cellc)
node "$controls/compile.mjs" "$CARGO_TARGET_DIR/debug/cellc" "$stage/manual" "$stage/host" "$stage/after" "$trial"
cd "$stage/host"
./scripts/study-deps.sh "$repo"
mkdir -p target
cp "$repo/target/upstream.elf" target/upstream.elf
for side in manual before after; do ln -s "$trial/$side" "target/$side"; done
git apply --unidiff-zero --whitespace=error-all "$controls/fixture.patch"
cp "$controls/checked_pairs.rs" tests/
export CARGO_TARGET_DIR="$repo/target/checked-bytes-host"
cargo test --locked --test replay -- checked_byte_pairs --exact
cp target/pairs.json "$trial/"
node "$controls/compare.mjs" "$trial"
cd "$trial"
cmp manual/unlock/independent.elf after/unlock/independent.elf
cmp before/unlock/independent.elf after/unlock/independent.elf
node - <<'NODE'
const assert = require('node:assert/strict')
for (const row of require('./pairs.json')) {
  assert.deepEqual(row.after, row.manual, row.name)
  assert.deepEqual(row.after, row.before, row.name)
}
NODE
cmp cost.json "$lab/cost.json"
