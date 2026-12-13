# Preserving Funds Lock exits with one size read

Both programs enforce the typed [failure policy](../failure-abi/).
The [control](manual.cell) compares the complete Script size against
53 and 85. The [candidate](checked.cell) calls `script_args_nonempty` and
`script_args_exact` on the same size value. The protocol still requires
32 argument bytes. Only a successful check reaches the exact getter.
An empty field returns 19, the 31-byte and 33-byte fields return 13, and
a missing input channel returns 77. Finding the channel only in the
outputs also returns 77.

## Matched execution

[Compiler 522454a41](https://github.com/CellScript-Labs/CellScript/commit/522454a41a74d99dc9dc14c495c4794647ce0028)
produces **the same ELF** for both programs under both assurance modes.
The EffectFacts agree. Each program reports 16 ProofPlan records with
zero soundness issues. Source locations in the proof records can differ.
Each SDK manifest carries the selected Lock's effects and artifact hash.
The [earlier comparison](../authoring-v16/) remains reproducible at its
own pins.

| Across nine cases | Manual | Checked |
| --- | ---: | ---: |
| Successful cases | 3 | 3 |
| Group cycles, sum | 50,572 | 50,572 |
| Instructions, sum | 8,772 | 8,772 |
| Largest observed stack in bytes | 544 | 544 |
| Largest touched guest pages in bytes | 12,288 | 12,288 |
| ELF bytes | 2,632 | 2,632 |
| Code Cell occupied capacity in CKB for a 20-byte Lock argument | 2,693 | 2,693 |

The [comparison](measure.patch) fixes the resolved input OutPoints
explicitly. The test framework's deterministic deployment option still
allocates random OutPoints when creating ordinary inputs. The harness
compares packed transaction and witness bytes, resolved input contents,
the loaded program SHA-256, script identity, authoritative and stepped
cycles, and exact exits. All [nine rows](measurements.json) agree in full.

## Signed local trials

The [first receipt](signed.json) and [repeat](repeat.json) come from
two isolated CKB 0.207.0 nodes with distinct participant keys. On each,
the upstream and translated Funds Locks completed opening, second
funding and cooperative closure. Each leg produced six expected refusals.

| Control | Exit |
| --- | ---: |
| Nonzero start version | 59 |
| Short second funding | 46 |
| Nonparticipant | 26 |
| Funds without channel | 77 |
| Reversed state signatures | 18 |
| Short settlement | 68 |

The original Channel Lock and Channel Type remain in use. The
[pair check](pairs.mjs) compares the channel ID and state digest within
each trial. Rust verifies the stored signed transactions and their VM
results. The matched Funds Lock rows isolate helper cost. Complete
close cycles include the other scripts and fresh signatures.

## Reproduce

Use a full clone of this repository, Node 22, npm, TypeScript 5.9 on
`PATH`, and the Rust toolchains in the project guides. Set
`COMPILER_REPO` to a clean CellScript checkout of [compiler.rev](compiler.rev)
with `ckb-sdk-rust` v5.1.0 beside it. Start at this repository's root.

```bash
export COMPILER_REPO=/absolute/path/to/CellScript
lab=research/argument-cost
test "$(git -C "$COMPILER_REPO" rev-parse HEAD)" = "$(cat "$lab/compiler.rev")"
(cd "$COMPILER_REPO" && cargo build --locked -p cellscript --bin cellc)
export CELLC="$COMPILER_REPO/target/debug/cellc"
./scripts/prepare.sh --node
./scripts/reference.sh
"$lab/replay.sh"
"$lab/signed.sh"
```

The [VM driver](replay.sh) exports the harness revisions recorded at
[driver.rev](driver.rev). Its pinned test support provides the VM
instrumentation. Both sources compile with the same `CELLC`. The checked
module comes directly from the pinned compiler tree. Every build checks
source identity, denies fail-closed obligations and runs the generated
TypeScript tests. Architect mode additionally requires the independent
artifact checker. [The assertions](check.mjs) bind ELF digests, effects,
SDK evidence and the measured costs.

[Signed replay](signed.sh) checks both saved receipts offline after
dependencies are prepared. To run a fresh trial, set `CKB_BIN` to the
absolute path of the node built from `node/ckb.rev` and run
`research/argument-cost/signed.sh --fresh`. Only the verified receipt
is retained under a fresh `target/argument-cost.*` directory. The node
runs on an isolated local network. These experiments do not authorize a
production deployment.
