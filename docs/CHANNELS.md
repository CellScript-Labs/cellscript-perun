# Ledger and virtual channel replay

The [ledger](../types/ledger/src/main.cell) and [virtual channel](../types/virtual/src/main.cell) are separate Type deployments. Each uses the [shared parser](../types/src/shared.cell) for source coordinates, WitnessArgs, channel parameters and action selection. The parents bind a specific verifier by data hash and transfer execution to it after their own checks.

The ledger checks group shape, thread token, Lock continuity, funding flags, abort and close state. The virtual channel checks parent selection, version progress, closing status and rent payout. [Two Rust components](../scripts/engines.mjs) retain upstream decoding, signature and identity checks, allocation and asset rules, dispute deadlines and merge logic. They build from the pinned source in an isolated archive. Each component depends on its parent for removed checks. Never deploy a component alone as a channel Type.

| Program | Rust ELF bytes | CellScript ELF bytes | Additional Rust verifier bytes | Proof records |
| --- | ---: | ---: | ---: | ---: |
| Funds Lock | 36,056 | 2,464 | 0 | 16 |
| Channel Lock | 53,616 | 5,288 | 0 | 25 |
| Virtual channel Lock | 22,064 | 656 | 0 | 0 |
| Sample UDT | 32,032 | 4,656 | 0 | 26 |
| Channel Type | 232,952 | 21,464 | 229,784 | 115 |
| Virtual channel Type | 197,576 | 19,168 | 193,512 | 111 |

## Whole transactions

Run `./scripts/channels.sh` with the [build prerequisites](../README.md#reproduce). The two original test benches first run unchanged. The [observer](../scripts/observe.mjs) then seeds disposable fixture accounts, nonces and outpoints, sorts unordered header sets, adds the required verifier dependencies before signing and records the existing verification calls. Each arm runs twice. All six reference binaries occupy the release directory. The debug directory selects all six translations and both verifiers. All guests use release builds.

The [comparison](../scripts/channels.mjs) checks scenario and operation order, input counts, the first failed group and numeric exit, and repeats each arm exactly. The [report](channels.json) stores the compiler and upstream pins, artifact digests, the two raw transaction hashes and measurements for every pair. All 34 scenarios completed, including abort, disputes, force close, virtual updates, merges and both closing phases. Of 164 pairs, 156 succeeded and eight failed with codes 69, 22, 18, 18, 22, 27, 113 and 113 in order. Failed transactions have no aggregate cycle measurement.

| Metric | Rust total | Translation total | Rust peak | Translation peak |
| --- | ---: | ---: | ---: | ---: |
| Cycles, 156 accepted | 923,113,397 | 904,755,313 | 23,440,981 | 23,350,132 |
| Transaction bytes, all 164 | 266,106 | 273,902 | 3,005 | 3,079 |
| Witness vector bytes | 17,599 | 17,588 | 535 | 534 |
| Witness payload bytes | 15,975 | 15,964 | 523 | 522 |
| Cell dependencies | 712 | 923 | 7 | 9 |

All 211 additional dependencies cost 7,807 serialized bytes. Changed deployment identities affect signed state and DER lengths. Those lengths account for the remaining −11 bytes. The comparison verifies both relationships per transaction. Different deployment identities preclude byte identity across arms.

These are whole-transaction CKB-VM observations. The harness does not report per-group stack, instructions or pages for these transactions. The [signed chain](SIGNED_NODE.md) covers a separate ordinary CKB ledger lifecycle. Neither exercise establishes general equivalence, arbitrary malformed-input behavior or production readiness.
