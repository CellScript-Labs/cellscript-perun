#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
ref=.deps/perun
test -d .deps/cellscript || ./scripts/prepare.sh
rev=$(cat upstream.rev)
if [[ ! -e "$ref" ]]; then
  git init -q "$ref"
  git -C "$ref" fetch -q --depth 1 --no-tags https://github.com/perun-network/perun-ckb-contract.git "$rev"
  git -C "$ref" checkout -q --detach FETCH_HEAD
fi
test "$(git -C "$ref" rev-parse HEAD)" = "$rev"
test -z "$(git -C "$ref" status --porcelain --untracked-files=no)"
cd "$ref"
export RUSTUP_TOOLCHAIN=1.97.1
unset CARGO_TARGET_DIR
cargo fetch --locked --target riscv64imac-unknown-none-elf
libc=$(echo "${CARGO_HOME:-$HOME/.cargo}"/registry/src/*/ckb-std-0.17.2/c/ckb-c-stdlib/libc)
test -f "$libc/string.h"
export CFLAGS_riscv64imac_unknown_none_elf="-DCKB_DECLARATION_ONLY -I$libc -I$libc/.. -ffreestanding -march=rv64imac -mabi=lp64"
make -C contracts/perun-funds-lockscript TOP="$PWD" CUSTOM_RUSTFLAGS="-C debug-assertions --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo" MODE=release BUILD_DIR=build CARGO_ARGS=--locked build
mkdir -p "$root/target"
cp build/perun-funds-lockscript "$root/target/upstream.elf"
sha256sum "$root/target/upstream.elf"

# The upstream channel Type needs the earlier RISC-V toolchain.
export RUSTUP_TOOLCHAIN=1.92.0
for name in perun-channel-lockscript perun-channel-typescript perun-vchannel-lockscript perun-vchannel-typescript sample-udt; do
  make -C "contracts/$name" TOP="$PWD" CUSTOM_RUSTFLAGS="-C debug-assertions --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo" MODE=release BUILD_DIR=build CARGO_ARGS=--locked build
  cp "build/$name" "$root/target/$name.elf"
  sha256sum "$root/target/$name.elf"
done

# Extract the trusted predicates only in a disposable source archive.
stage=$(mktemp -d "$root/target/engines.XXXXXXXX")
git archive "$rev" | tar -xf - -C "$stage"
cd "$stage"
node "$root/scripts/engines.mjs"
mkdir -p "$root/target/artifacts"
for entry in ledger:perun-channel-typescript virtual:perun-vchannel-typescript; do
  name=${entry#*:}
  make -C "contracts/$name" TOP="$PWD" CUSTOM_RUSTFLAGS="-C debug-assertions --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo" MODE=release BUILD_DIR=build CARGO_ARGS=--locked build
  cp "build/$name" "$root/target/artifacts/${entry%:*}-engine.elf"
done
