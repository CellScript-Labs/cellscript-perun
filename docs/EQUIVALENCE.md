# Perun evidence · 2026-12-12

## Reference and coverage

[Upstream revision](https://github.com/perun-network/perun-ckb-contract/tree/1effe30f6a1ce24dc0b35c0ff33b492a87eb1958) · [Entry source](https://github.com/perun-network/perun-ckb-contract/blob/1effe30f6a1ce24dc0b35c0ff33b492a87eb1958/contracts/perun-funds-lockscript/src/lib.rs) · [Entry history](https://github.com/perun-network/perun-ckb-contract/commits/1effe30f6a1ce24dc0b35c0ff33b492a87eb1958/contracts/perun-funds-lockscript/src/lib.rs)

The reference follows the cross-chain changes at 079597b. The current pin also includes extension tests. Those tests are outside the isolated funds predicate.

The funds Lock accepts a 32-byte channel Type Script hash in its arguments. It scans all transaction inputs, skips untyped Cells and accepts a matching full Type hash. The paired harness runs the original Rust Lock and the CellScript Lock on the same nine scenario definitions.

The reference uses Rust, ckb-std, perun-common and C BLAKE2b bindings. The script build uses the pinned ckb-std libc headers in declaration-only mode. No upstream source edits are required.

## Experiment

Run `./scripts/check.sh` on Linux x86-64. The pinned compiler is `1f465296`, Rust is 1.97.1. Cargo.lock selects ckb-testtool 1.1.1, ckb-script 1.1.0 and ckb-vm 0.24.14. [The fixture](../tests/replay.rs) constructs deterministic cells, code dependencies and witnesses. It checks whole-transaction Script verification and independently replays the selected Lock group. Reports require equal scheduler and traced cycles and exits, and verify the exact executing ELF by SHA-256. Each group has one VM and a 100,000,000-cycle measurement ceiling.

[The original build](../scripts/reference.sh) uses upstream Cargo.lock and the upstream release Makefile with its default debug assertions and target features. This run used Clang and LLVM 23.1.5. The reference SHA-256 is `29279cb2b83daf37467de266004744576834fa05013aa79f2c8f609bbbc50fc4`. Remapping the Cargo home to `/cargo` stabilizes paths embedded by Rust. Code identities change across the paired transactions. Input types in the JSON use 0 for absent, 1 for the expected channel and 2 for a decoy. The first input carries the funds Lock. Other Locks and test Type scripts use ckb-testtool's always-success ELF.

[Recorded rows](measurements.json) contain 9 cases with 3 expected accepts and 6 expected rejections. The test checks all rows against the tracked results. The CellScript source has 15 physical lines excluding blanks and full-line comments. Source length does not measure development time.

| Program | ELF bytes | Code cell CKB | Accept cycles, sum | Reject cycles, sum | Peak stack bytes | Peak touched bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Original Rust | 36056 | 36117 | 162285 | 232204 | 1664 | 581632 |
| CellScript | 2464 | 2525 | 23765 | 19515 | 6768 | 16384 |

The stack measurement is maximum displacement after argv setup. Touched memory counts distinct 4 KiB guest pages including initialization and syscalls. Neither is host RSS or a worst-case bound. The code cell estimate uses CKB occupied capacity for the measured bytes, a Lock with 20 argument bytes and no Type. It excludes transaction fees and upgrade infrastructure. The measurements cover only the listed inputs. The two sides agree on verdicts, while rejection codes and stack usage differ. These build configurations do not isolate a pure compiler effect.

## Acceptance boundary

The nine isolated comparisons use a dummy Type. A [separate signed ledger run](SIGNED_NODE.md) exercises the real upstream channel Type and Lock during opening, second funding and cooperative close. Independent channel program translation, virtual channels, tokens, dispute deadlines and the remaining lifecycle paths stay open.

The independent checker admits structural artifact evidence. Strict ProofPlan issue counts are metadata checks. Review context reads, lifecycle effects and process effects in `target/artifacts/*.elf.meta.json`. No Developer or Architect ProtocolBundle acceptance, production authorization, audit or mainnet identity is claimed. A new ELF can change the code hash, Script group identity, dependency path and signing message. A synthetic script hash is fixture-specific. See the [handover checklist](HANDOVER.md).

## Reference reproducibility

[The first CI comparison](https://github.com/CellScript-Labs/cellscript-perun/actions/runs/48954390199) reproduced every verdict and cycle count, but failed the exact compare on the original ELF hash and derived Script hashes. The previous [local results](https://github.com/CellScript-Labs/cellscript-perun/blob/3d0c99ff6fc8cd076d021203e487379269e481e5/docs/measurements.json) used a Rust release with absolute Cargo paths embedded in panic locations. The reference build now adds a path remap to the upstream debug assertions. This changes the file length by 104 bytes and each reference measurement by 26 cycles. The CellScript data is unchanged. Both sides still require exact equality with the recorded hashes and costs.
