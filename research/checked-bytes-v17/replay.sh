#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
lab=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$lab/../.." && pwd)
compiler=$(realpath "${1:?supply the CellScript checkout containing compiler.rev}")
sdk=$(realpath "${2:?supply a ckb-sdk-rust checkout containing v5.1.0}")
mkdir -p "$repo/target"
trial=$(mktemp -d "$repo/target/checked-bytes.XXXXXXXX")
printf 'Pair evidence in %s\n' "$trial"
stage="$trial/work"
mkdir -p "$stage"/{host,compiler,manual/src,after/src}
trap 'rm -r -- "$stage"' EXIT
mkdir "$stage/ckb-sdk-rust"
git -C "$sdk" archive 1fbf3d4c9b35ef90bdb9e6621a8d26edde6325ce | tar -xf - -C "$stage/ckb-sdk-rust"
git -C "$compiler" archive "$(cat "$lab/compiler.rev")" | tar -xf - -C "$stage/compiler"
git -C "$repo" archive "$(cat "$lab/source.rev")" | tar -xf - -C "$stage/host"
cmp "$lab/src/checked.cell" "$stage/compiler/examples/checked-bytes/checked.cell"
cp "$stage/host/research/argument-cost/manual.cell" "$stage/manual/src/funds.cell"
cp "$lab/src/"*.cell "$stage/after/src/"
export CARGO_TARGET_DIR="$repo/target/checked-bytes-compiler"
(cd "$stage/compiler" && cargo build --locked -p cellscript --bin cellc)
node "$lab/compile.mjs" "$CARGO_TARGET_DIR/debug/cellc" "$stage/manual" "$stage/host" "$stage/after" "$trial"

cd "$stage/host"
./scripts/study-deps.sh "$repo"
mkdir -p target
cp "$repo/target/upstream.elf" target/upstream.elf
for side in manual before after; do ln -s "$trial/$side" "target/$side"; done
git apply --unidiff-zero --whitespace=error-all "$lab/fixture.patch"
cp "$lab/checked_pairs.rs" tests/
export CARGO_TARGET_DIR="$repo/target/checked-bytes-host"
cargo test --locked --test replay -- checked_byte_pairs --exact
cp target/pairs.json "$trial/"
node "$lab/compare.mjs" "$trial"
