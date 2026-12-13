#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
lab=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$lab/../.." && pwd)
compiler=$(realpath "${1:?provide a compiler clone containing compiler.rev}")
sdk=$(realpath "${2:?provide a CKB SDK clone containing research/mixed-bundle/sdk.rev}")

: "${CELLC:?provide an absolute path to cellc built at compiler.rev}"
[[ "$CELLC" = /* && -x "$CELLC" ]]
mkdir -p "$repo/target"
stage=$(mktemp -d "$repo/target/dual-sdk.XXXXXXXX")
trap 'rm -r -- "$stage"' EXIT
git -C "$repo" archive "$(cat "$lab/source.rev")" | tar -x -C "$stage"
cd "$stage"
base=research/authoring-v16
signed="$base/signed"
(cd "$signed" && sha256sum --check receipts.sha256)
driver=research/mixed-bundle
deps=research/deps
mkdir -p "$deps"/{cellscript,ckb-sdk-rust} target
git -C "$compiler" archive "$(cat "$lab/compiler.rev")" | tar -x -C "$deps/cellscript"
git -C "$sdk" archive "$(cat "$driver/sdk.rev")" | tar -x -C "$deps/ckb-sdk-rust"
git apply --unidiff-zero --whitespace=error-all "$lab/driver.patch"
cp "$base/source/research/failure-abi/source/src/funds.cell" src/funds.cell
cp "$signed/signed.json" research/entry-frame/candidate/
export SDK_CLI="$CELLC" CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$repo/target/dual-sdk-cargo"}
cargo run --locked --manifest-path "$driver/Cargo.toml" -- candidate
node "$lab/binding.mjs"
cmp target/mixed-bundle/candidate/evidence.json "$lab/evidence.json"
cp "$lab/evidence.json" "$driver/candidate.json"
node "$driver/check.mjs"
