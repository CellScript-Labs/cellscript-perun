# Two-party CKB ledger on a disposable node

The [saved transactions](signed.json) use the [CKB 0.207.0 integration chain](https://github.com/nervosnetwork/ckb/commit/f7fa4436737756f97a24e254f22c13a36316ecea). The translated arm deploys the [Channel Lock](../src/channel.cell) and [Funds Lock](../src/funds.cell) with the [Channel Type](../types/ledger/src/main.cell) and its hash-bound Rust verifier. The Rust arm uses all three upstream scripts. The original participant signatures, payment Script hashes and Molecule state formats remain in use.

## Reproduction

From a clean clone, follow the [prerequisites](../README.md). Run `./scripts/check.sh` for offline receipt verification after the pinned builds. To start a fresh chain, run `./scripts/node.sh`. Set `CKB_BIN` to an executable built from [the exact node revision](../node/ckb.rev) or install Rust 1.95.0 and the CKB build prerequisites for the automatic local build. Every live run uses new ephemeral keys. The script prints its local evidence directory. No wallet, remote endpoint or real funds are required.

[Reference compilation](../scripts/reference.sh) retains Rust 1.97.1 for the funds Lock and uses 1.92.0 for the other five programs and the two verifiers. Rust 1.97.1 failed RISC-V instruction selection for AtomicLoadAdd during the channel Type build. The translated channel Lock measures 5,288 bytes. The ledger Type adds 21,464 bytes and its Rust verifier adds 229,784 bytes. The upstream channel Lock and Type ELFs measure 53,616 and 232,952 bytes. The funds ELFs measure 36,056 bytes for the original and 2,464 for the translation. This mixed build keeps the isolation study comparable. The programs use data2 in this experiment. Deployment on a different chain or with a different code hash needs its own review.

## Transaction and state signatures

A first transaction deploys the verifier. A second spends its change under the integration miner Lock, deploys six binaries and funds disjoint participant inputs for each arm. Alice, Bob and an outsider receive 1,502, 402 and 402 CKB respectively in each arm. The outsider participates only in a negative control. Each successful step below pays one CKB in fees.

| Step | Rust cycles | Translation cycles | Rust tx bytes | Translated tx bytes | Packed witnesses, both | Payload, both |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Alice opens the ledger | 3,014,182 | 3,013,620 | 1,342 | 1,379 | 97 | 85 |
| Bob completes funding | 2,635,445 | 2,549,657 | 1,456 | 1,493 | 130 | 110 |
| Alice submits the joint close | 13,003,872 | 12,920,940 | 1,062 | 1,099 | 419 | 383 |

Each translation adds one 37-byte dependency. The table gives whole-transaction dry-run cycles verified by offline Script execution. Only the close consumes funds Cells and invokes the funds Lock. Differences during opening and funding include changes to Script identities, outpoints and signature inputs. None of these deltas isolates compiler performance.

1. [Opening](../node/src/ledger.rs) creates a 1,000 CKB channel Cell, places 200 CKB under its funds Lock and returns 301 CKB to Alice. The channel starts unfunded at version zero.
2. Bob signs the second funding transaction. It replaces the channel with its funded successor, adds a second 200 CKB funds Cell and returns 201 CKB to Bob.
3. Both parties sign final version one with a 150 / 250 CKB allocation. The close consumes the funded channel, Alice's change and both funds Cells. It pays Alice 1,450 CKB and Bob 250 CKB.

The [ABI builder](../node/src/abi.rs) keeps the same participant parameters and nonce across the paired executions. The channel ID and final state digest therefore match. The two deterministic DER signatures are identical across arms. The thread tokens and funds code hashes reside in the channel constants. Each arm has different channel Script hashes, actual outpoints and [secp256k1 transaction signatures](../node/src/signatures.rs). There are six signed transactions and two distinct off-chain signatures, verified in each arm. This pairing is confined to a disposable chain.

## Expected refusals

Each signed negative alternative is signed for its altered transaction. The isolated funds spend requires no participant signature. The [receipt checker](../node/src/receipts.rs) matches the failing group, data hash and exit on the node and in CKB-VM.

| Alternative | Rejected by | Original | Translation configuration |
| --- | --- | ---: | ---: |
| Start at version one | Channel Type | 59 | 59 |
| Fund only 199 CKB | Channel Type | 46 | 46 |
| Spend as a nonparticipant | Channel Lock | 26 | 26 |
| Spend funds without a channel | Funds Lock | 77 | 77 |
| Reverse the state signatures | Channel Type | 18 | 18 |
| Pay Bob only 249 CKB | Channel Type | 68 | 68 |

Offline replay restores the redacted code from independently built files, checks the stored data and transaction hashes, reconstructs each transaction, recovers the secp256k1 signers and verifies both final-state signatures. Tests change code identity, signature order, opening witnesses, rejection evidence and control count. The [live run](../node/src/chain.rs) also checks pool submission, inclusion, witnesses, new live outputs and consumption of previous inputs. Saved receipts alone cannot establish independent inclusion.

The paired observations do not establish full equivalence. The [upstream VM benches](CHANNELS.md) separately exercise disputes, deadlines, tokens and virtual channels. Those paths have no signed node deployment here. Neither ProtocolBundle mode is established by these receipts.
