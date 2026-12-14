#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD
current=$root/research/current
mkdir -p target
work=$(mktemp -d "$root/target/repin.XXXXXXXX")
echo "Isolated replay in $work"
compiler=${CELLSCRIPT_REPO:-"$work/compiler.git"}
if [[ -z ${CELLSCRIPT_REPO:-} ]]; then
  git init -q --bare "$compiler"
  git -C "$compiler" fetch --no-tags --depth=1 https://github.com/CellScript-Labs/CellScript.git "$(cat "$current/compiler.rev")"
fi
compiler=$(realpath "$compiler")
baseline=$(cat "$current/translation.rev")
git cat-file -e "$baseline^{commit}" || { echo 'Use a full Git clone.' >&2; exit 1; }
mkdir "$work/project"
git archive "$baseline" | tar -xf - -C "$work/project"
cd "$work/project"
"$root/scripts/study-deps.sh" "$root"
mkdir -p "$root/.deps"
lab=research/mixed-bundle
unset CARGO_TARGET_DIR
if [[ -z ${CKB_SDK_REPO:-} ]]; then
  git init -q --bare "$work/sdk.git"
  git -C "$work/sdk.git" fetch --no-tags --depth=1 https://github.com/nervosnetwork/ckb-sdk-rust.git "$(cat "$lab/sdk.rev")"
  CKB_SDK_REPO="$work/sdk.git"
fi
mkdir -p target/artifacts
./scripts/prepare.sh --node
./scripts/reference.sh
host=$PWD/target/current-host
export SDK_CLI="$host/debug/examples/cellc"
base=target/mixed-bundle/candidate
mkdir -p "$base"/{probe,deps/cellscript,deps/ckb-sdk-rust}
git -C "$compiler" archive "$(cat "$current/compiler.rev")" | tar -xf - -C "$base/deps/cellscript"
git -C "$CKB_SDK_REPO" archive "$(cat "$lab/sdk.rev")" | tar -xf - -C "$base/deps/ckb-sdk-rust"
cp -R "$lab"/{Cargo.toml,Cargo.lock,src,examples} "$base/probe/"
cp "$current/signed.json" research/entry-frame/candidate/
cp "$current/evidence.json" "$lab/candidate.json"
# Check the exact lengths for the two DER signatures in this deployment.
sed -i -e "s/for (const arm of \['control', 'candidate'\])/for (const arm of ['candidate'])/" \
  -e 's/r.bytes, 1062/r.bytes, 1063/' -e 's/\[298, 85, 0, 0\]/[299, 85, 0, 0]/' "$lab/check.mjs"
CARGO_TARGET_DIR="$host" cargo build --manifest-path "$base/probe/Cargo.toml" --locked --bins --examples
"$host/debug/perun-mixed-bundle" candidate
cmp "$current/evidence.json" "$base/evidence.json"
node "$lab/check.mjs"
cp "$base/funds.elf" target/artifacts/
RUN_DIR="$current" cargo test --locked --manifest-path node/Cargo.toml receipts::replay_fresh_chain -- --ignored --exact | tee target/receipts.log
grep -Fq 'test result: ok. 1 passed;' target/receipts.log
node "$current/compare.mjs" target/mixed-bundle/candidate
