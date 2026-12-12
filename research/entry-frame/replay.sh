#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD
lab=$root/research/entry-frame
compiler=$(realpath "${1:?pass a local CellScript checkout containing both revisions}")
if [[ $# -gt 2 || (${2:-} != "" && ${2:-} != --live) ]]; then
  echo "Usage: $0 /path/to/CellScript [--live]" >&2
  exit 2
fi
node "$lab/compare.mjs"
if [[ ${2:-} == --live ]]; then
  ./scripts/prepare.sh --node
  export CKB_BIN=$(realpath "${CKB_BIN:?set CKB_BIN to the pinned node executable}")
fi
# Run scripts/reference.sh once before starting this comparison.
test "$(git -C .deps/perun rev-parse HEAD)" = "$(cat upstream.rev)"
test -z "$(git -C .deps/perun status --porcelain --untracked-files=no)"
mkdir -p target/entry-frame
run_case() {
  local log
  log=$(mktemp "$trial/target/result.XXXXXXXX")
  cargo test --locked "$@" | tee "$log"
  grep -Fq "test result: ok. 1 passed; 0 failed;" "$log"
}
for arm in control candidate; do
  (
    revision=$(cat "$lab/$arm.rev")
    trial=$(mktemp -d "$root/target/entry-frame/$arm.XXXXXXXX")
    echo "Replaying $revision in $trial"
    git archive "$(cat "$lab/baseline.rev")" | tar -x -C "$trial"
    cd "$trial"
    mkdir -p .deps/cellscript target
    git -C "$compiler" archive "$revision" | tar -x -C .deps/cellscript
    patch -s -p1 < "$lab/deps.patch"
    cp "$lab/$arm/"*.json docs/
    export CARGO_TARGET_DIR="$root/target/entry-frame/$arm"
    ln -s "$root/.deps/perun" .deps/perun
    cp .deps/perun/build/perun-funds-lockscript target/upstream.elf
    for name in perun-channel-lockscript perun-channel-typescript; do
      cp ".deps/perun/build/$name" "target/$name.elf"
    done
    cargo run --locked
    run_case --test replay funds_lock_replay -- --exact --test-threads=1
    run_case --manifest-path node/Cargo.toml receipts::replay_signed_steps_and_controls -- --exact
    if [[ ${2:-} == --live ]]; then
      ln -s "$root/.deps/ckb" .deps/ckb
      export RUN_DIR="$trial/target/chain"
      mkdir "$RUN_DIR"
      cargo run --locked --manifest-path node/Cargo.toml
      run_case --manifest-path node/Cargo.toml receipts::replay_fresh_chain -- --ignored --exact
    fi
  )
done
