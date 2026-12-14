#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
./scripts/prepare.sh
cmp .deps/cellscript/examples/checked-bytes/checked.cell src/checked.cell
./scripts/reference.sh
cargo run --locked
cargo test --locked --tests -- --test-threads=1
cargo test --manifest-path node/Cargo.toml --locked -- --test-threads=1 | tee target/receipt-tests.log
grep -Fq 'test result: ok. 2 passed; 0 failed; 1 ignored;' target/receipt-tests.log
