#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
./scripts/prepare.sh
./scripts/reference.sh
cargo run --locked
stage=$(mktemp -d "$root/target/channels.XXXXXXXX")
git -C .deps/perun archive "$(cat upstream.rev)" | tar -xf - -C "$stage"
cd "$stage"
mkdir -p build/release build/debug logs
for spec in funds:perun-funds-lockscript channel:perun-channel-lockscript \
            virtual_channel:perun-vchannel-lockscript sample_udt:sample-udt \
            ledger:perun-channel-typescript virtual:perun-vchannel-typescript; do
  name=${spec#*:}
  entry=${spec%:*}
  original=$name
  if [[ $entry == funds ]]; then original=upstream; fi
  cp "$root/target/$original.elf" "build/release/$name"
  cp "$root/target/artifacts/$entry.elf" "build/debug/$name"
  if [[ $entry == ledger || $entry == virtual ]]; then
    cp "$root/target/artifacts/$entry-engine.elf" "build/debug/$name-engine"
  fi
done

# MODE selects only the binary directory. All guests are release builds.
export TOP="$stage" RUSTUP_TOOLCHAIN=1.92.0
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$root/target/bench"}
export CARGO_PROFILE_TEST_OPT_LEVEL=1 CARGO_PROFILE_TEST_DEBUG=0
bench() {
  MODE=$1 cargo test --locked -p tests --lib test_bench -- --test-threads=1 --nocapture >"logs/p-$2.log" 2>&1 || {
    tail -40 "logs/p-$2.log" >&2
    return 1
  }
}
bench release base
node "$root/scripts/observe.mjs"
for mode in release debug; do
  bench "$mode" "$mode-1"
  bench "$mode" "$mode"
done
cd "$root"
node scripts/channels.mjs "$stage/logs"
cmp target/channels.json docs/channels.json
