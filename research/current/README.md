# Signed deployment on CellScript 0.40

The native Funds Lock closes the channel with the original Channel Type. Both SDKs also reconstruct the swapped and short-payment controls. Their Channel Type exits remain 18 and 68.

[Compiler b52e7e278](https://github.com/CellScript-Labs/CellScript/commit/b52e7e27804424cbd42f3ed31f51051c5a4ad73a) produced a 2136-byte executable with 10 ProofPlan records. Its [signed projections](evidence.json) bind the new script and transaction identities. [The control](../mixed-bundle/) retains the earlier deployment. A new data hash requires its own deployment review. This experiment leaves existing Cells and production authorizations unchanged.

| Projection | Packed bytes |
| --- | ---: |
| close | 1063 |
| swapped | 1063 |
| short | 1063 |

The first Witness grew from 298 to 299 bytes. The channel close carries two DER signatures. Their lengths were 71 and 70 bytes in the control and 71 and 71 here. The 85-byte wallet slot and two empty Funds slots are unchanged. The node replay verifies both signatures. Keep these exact lengths local to each fixture.

## Reproduce

Use a full clone with the [normal prerequisites](../../README.md), Node 22.18 or later and the pinned Rust toolchains. Run `./research/current/replay.sh`. It extracts [the original translation](translation.rev) under `target` and checks the new receipts with both SDKs and the VM. The final [comparison](compare.mjs) checks the executable digest, proof count, signed identities and per-step properties against the prior run. Set `CELLSCRIPT_REPO` and `CKB_SDK_REPO` to local Git checkouts to reuse pinned objects. The study covers the listed fixtures only.
