#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/../.."
compiler=$(realpath "${1:?provide the compiler checkout}")
sdk=$(realpath "${2:?provide the SDK checkout}")
lab=research/mixed-bundle
frame=research/entry-frame
node "$frame/compare.mjs"
extract() {
    local src=$1 rev=$2 dir=$3 tmp
    git -C "$src" cat-file -e "$rev^{commit}"
    tmp=$(mktemp -d "$base/deps/checkout.XXXXXXXX")
    git -C "$src" archive "$rev" | tar -x -C "$tmp"
    if [[ -d $dir ]]; then
        diff -qr "$tmp" "$dir"
        find "$tmp" -depth -delete
    else
        mv -T "$tmp" "$dir"
    fi
}
for arm in control candidate; do
    base=target/mixed-bundle/$arm
    mkdir -p "$base/deps" "$base/probe"
    extract "$compiler" "$(cat "$frame/$arm.rev")" "$base/deps/cellscript"
    extract "$sdk" "$(cat "$lab/sdk.rev")" "$base/deps/ckb-sdk-rust"
    cp -R "$lab"/{Cargo.toml,Cargo.lock,examples,src} "$base/probe/"
    export CARGO_TARGET_DIR="$PWD/$base/build"
    export SDK_CLI="$CARGO_TARGET_DIR/debug/examples/cellc"
    manifest="$base/probe/Cargo.toml"
    cargo build --locked --manifest-path "$manifest" --example cellc
    cargo run --locked --manifest-path "$manifest" -- "$arm"
    cmp "$lab/$arm.json" "$base/evidence.json"
done
node "$lab/check.mjs"
