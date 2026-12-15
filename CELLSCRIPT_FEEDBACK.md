# CellScript feedback · Perun

## Channel Types on 0.40

The [channel comparison](docs/CHANNELS.md) uses v17 SourceView helpers, a fixed witness header and a shared action enum. Dynamic Molecule allocation tables, signatures and deadline rules still need verifier code. The 211 additional Cell dependencies cost 7,807 bytes across 164 transactions. Keep verifier deployment and transaction costs visible alongside the parent ELF.

## Typed Lock arguments · #149 and #150

The [direct result](research/direct-result-v17/) matches the manual and
existing Funds programs byte for byte on compiler 26e10420. The 13
cases preserve the first failure and the successful payload. Returning
the same type inside a record still has a separate
[negative cost result](research/checked-bytes-v17/). The default source
and deployment evidence remain pinned independently.

## Default build on 0.40 · 2026-12-14

The [funds Lock](src/funds.cell) reads the Script size once. Empty arguments return 19, a wrong length returns 13 and a missing input channel returns 77. The VM checks all nine numeric exits. Both [signed ledger runs](docs/SIGNED_NODE.md) used the upstream channel programs and rejected the isolated funds spend with 77. The [compiler pin](compiler.rev) also supplies the byte access library. The check script compares the vendored module with the compiler source. Earlier studies below refer to their recorded revisions.

## Script argument cost on 0.40

At [522454a41](research/argument-cost/compiler.rev), the two size predicates compile to the same 2,632-byte ELF as the explicit guard sequence. All nine packed pairs match, including exits 19, 13 and 77. A full decoder is still appropriate when callers need distinct status values.
[Measurements and signed replays](research/argument-cost/) supersede the cost result below for this specific rewrite.

## Authoring v16 · Measured cost regression

9 paired VM cases retained every exit code. Total group cycles changed by 1.73%. The largest observed stack changed from 544 to 640 bytes. See the [pinned comparison and reproduction](research/authoring-v16/README.md). Keep the checked failure order while reducing decoder overhead before making any zero-cost claim.

## Distinguish assembly from external authorization · High · Verified boundary

Replay [the mixed bundle](research/mixed-bundle/) on `c4a998a86` and `a624ca121`. Swapping the two state signatures changes witness 0 while preserving the CKB raw transaction hash and the 85-byte wallet witness. Both admission modes reproduce all 1,062 bytes for each alternative when supplied with its own commitments. The upstream channel Type rejects the swap with exit 18. Paying Bob 249 CKB instead of 250 also packs successfully with a new wallet signature and fails with exit 68. Stale slot commitments fail before packing in all cases.

The behavior matches the funds Lock's limited scope. An interface that treats the bundle result as full external authorization would mislead callers. Surface the executing groups, require a separate check of external programs and bind any result to the exact signed bytes. Keep raw transport independent from native entry requirements. Do not add a synthetic entry to the funds placeholders.

## Script-only entry decoding · Medium · Candidate measured

[The fixed-source study](research/entry-frame/) compares `c4a998a86` with its direct child `a624ca121`. The 32-byte channel reference needs no witness payload. Peak observed stack falls from 6,768 to 2,672 bytes. All nine verdicts and numeric exits agree between compilers. The remaining difference against Rust still needs measurement. Reproduce with `research/entry-frame/replay.sh /path/to/CellScript`. Retain the mixed decoder and its backing storage when an entry also has witness fields. The public compiler pin remains unchanged.

## Shared build outputs · Medium · Reproduction procedure corrected

When switching identical-version compiler path dependencies in a shared Cargo target, an initial control build deployed the 2,136-byte candidate while the fixture measured the 2,464-byte control. This invalidates a compiler comparison. We discarded the run, isolated build directories by revision and checked the SHA-256 of every measured funds ELF against the corresponding deployment. Use the paired replay above for the replacement records. This finding concerns the host build procedure.

## Funds Lock stack and diagnostics · Medium · Open

Reproduce with `./scripts/check.sh`, then compare the two measured groups for “late channel” in [the rows](docs/measurements.json). The original uses 1,664 observed stack bytes and the translation 6,768. A smaller ELF and lower cycles are compatible with a larger stack frame. Investigate generic argument loading and loop frame layout before claiming memory parity. The trace also shows exit 77 versus 5 on a missing channel and 19 versus 25 on empty args. A caller interpreting Rust error numbers must adapt. Keep both error vocabularies with the corresponding deployment.

## Evidence boundary · Medium · Open

Run `./scripts/check.sh` and examine the [9 selected cases](docs/measurements.json). The independent checker accepts this artifact. The [two-mode study](research/mixed-bundle/) covers the funds Lock on cooperative close. The nine isolated comparisons use a dummy Type. A [separate signed ledger run](docs/SIGNED_NODE.md) exercises the real upstream channel Type and Lock during opening, second funding and cooperative close. Independent channel program translation, virtual channels, tokens, dispute deadlines and the remaining lifecycle paths stay open.

Track these as integration gaps. No compiler defect is inferred from an unfinished protocol. Resolve them with generic role and witness bindings and compare against actual reference executions. Record each compiler change separately from the protocol revision.

## Native library feature selection · High · Open

**Compiler** [1f465296](https://github.com/CellScript-Labs/CellScript/commit/1f465296582894c0269e890a6fd05c8f9fc1e1b8), package 0.33.0-alpha.2, Rust 1.97.1, Linux x86-64.

A downstream Rust consumer enabling only `vm-runner` with default features disabled fails before compiling the protocol. An isolated empty consumer reproduced 246 compiler errors, including missing imports of base64, clap and colored. The expected outcome is either a working native library or one precise unsupported-feature diagnostic. This repository enables `cli` and `vm-runner` explicitly. CLI integration is a build dependency even when the consumer only needs compilation and VM execution.

See the [unfiled issue candidate and minimal reproducer](https://github.com/CellScript-Labs/cellscript-ickb/blob/main/docs/ISSUE_NATIVE_FEATURES.md). Test the supported library feature combinations in isolation and gate CLI-only imports consistently. The same build configuration is used by all ten initial projects.

### Compiler follow-up · 2026-12-12

The failure remains reproducible on this repository's compiler pin. Local compiler change `af72b53ec` separates the CLI from the native library and adds a standalone VM feature check. A separate Rust consumer with default features disabled compiled with `vm-runner` alone and could reference the compiled ProtocolBundle checker. The native feature matrix and the host build of the WASM feature passed. Recheck at a published revision before retiring the compatibility entry.

## Exit compatibility inventory · Medium · Open

Run `./scripts/check.sh` with compiler `1f465296` and the pinned dependencies. Inspect the [paired observations](docs/measurements.json) for the [translated entry](src/funds.cell). For example, `no types` returns 77 upstream and 5 in the translation. A client using the upstream numeric error table would need a stable way to distinguish these failures. All 9 verdicts agree, but 6 of 6 rejections have different numbers. The three malformed argument cases share the same translated entry error. A type hash miss has a different exit.

Rows below are one-based positions in the paired array. Only differing exits are shown. Preserve the observed number and check the failing condition using the trace and the matching artifact before assigning a business meaning. See the [cross-project SDK issue candidate](https://github.com/CellScript-Labs/cellscript-nervina-dex/blob/2b8dfef792685256ae507d7c6b1dfc1036c25c5c/docs/ISSUE_EXIT_DIAGNOSTICS.md).

| Row | Fixture | Upstream exit | Translated exit |
| ---: | --- | ---: | ---: |
| 4 | `no types` | 77 | 5 |
| 5 | `decoy` | 77 | 5 |
| 6 | `output only` | 77 | 5 |
| 7 | `empty args` | 19 | 25 |
| 8 | `short args` | 13 | 25 |
| 9 | `long args` | 13 | 25 |

### Signed ledger follow-up

Run `./scripts/node.sh` and inspect the fourth negative control of each arm in [the receipts](docs/signed.json). A funds spend without the associated channel rejects in both configurations. The original returns 77 and the translated Lock returns 5. The other five rejections match on the upstream channel programs. This confirms the diagnostic limitation on a live node. The channel build's Rust toolchain difference is an upstream build constraint.

## Witness layout and signing coverage · Integration review

With compiler `1f465296` and the [pinned reference](upstream.rev) run `cargo test --locked --test witness` after preparing the project. The [inventory](docs/witness.json) covers 6 application transactions and 14 slots, including 0 extras. The paired layouts, Lock and Type group positions and archived fingerprints pass. The branch-specific [witness policy](docs/WITNESS.md) lists signing and trust boundaries. The tests concern this corpus. Generic read coverage, conflicting writers and the signing order for new combinations still need review. Record any divergence with the exact upstream payload, reader, signing transcript and independent replay before assigning a compiler regression.

## ProtocolBundle witness encoding · High for SDK composition · 2026-12-12

With [the pinned compiler](compiler.rev) at `1f465296`, run `cargo test --locked --test witness committed_witness_layouts -- --exact` after dependency preparation. Inspect `/cellscript/closed/tx/witnesses/2` in [the signed receipt](docs/signed.json). Expect the builder to preserve the raw zero-byte slot. The two empty funds slots coexist with a channel redeemer and a separate Lock signature. Channel and transaction signers have different coverage.

The [SDK signing evidence](https://github.com/CellScript-Labs/CellScript/blob/1f465296582894c0269e890a6fd05c8f9fc1e1b8/crates/cellscript-ckb-adapter/src/protocol_bundle.rs#L1170) requires a canonical `WitnessArgs` at each position. In [the local corpus](docs/witness.json), 4 of 6 application transactions round-trip all slots through that codec. The [test](tests/witness.rs) verifies 10 standard tables, 4 raw empty slots and 0 other payloads outside the table codec. The decoder check measures representation only. The [signed study](docs/SIGNED_NODE.md) checks execution.

The [shared issue candidate](https://github.com/CellScript-Labs/cellscript-cobuild/blob/0575c0b5878ed6d2aad435c703999e1086f2e93c/docs/ISSUE_RAW_WITNESSES.md) proposes explicit encoding and byte ownership before signing. Keep the current checks on standard tables and require every unassigned byte to stay fixed. Do not infer a protocol from a decoding failure.

## 0.40 follow-up · observable rejection order

**High impact for protocol compatibility.** The public compiler `1f465296582894c0269e890a6fd05c8f9fc1e1b8` preserved the decision but lost the expected exit in 6 of 6 rejected cases. Replaying the unannotated source on the immediate control and development builds retained those failures. The [mapped trial](research/failure-abi/) on `788968d6f1bdc04d3e7ba85af533309e0ecf8112` restores all 9 selected exits. The upstream programs and fixtures remain pinned. This is an opt-in result for [CellScript #143](https://github.com/CellScript-Labs/CellScript/issues/143).

Pass empty args, a truncated channel hash and a full hash with no matching Type to the Funds Lock. Keep the size checks ahead of fixed-width decoding. A checked fixed-width accessor with a caller-selected rejection could avoid the second read.

**Performance and maintenance.** The selected ELF grows by 168 bytes and accepted cycles rise by 2,487 in aggregate. Peak stack falls by 5,184 bytes. The strict no-increase target remains open. Measure each new precondition separately before claiming zero overhead. Use the [commands and raw data](research/failure-abi/README.md) to repeat the comparison. The ordinary build cannot run the development comparison until its compiler is available independently.

## 0.40 deployment identity · high migration impact

Reproduce with [the signed replay](research/current/) at `b52e7e278`. The previous signed records bind a different executable. Keep their deployment identities and issue fresh signatures for the new deployment. The first Witness grew from 298 to 299 bytes. The channel close carries two DER signatures. Their lengths were 71 and 70 bytes in the control and 71 and 71 here. The 85-byte wallet slot and two empty Funds slots are unchanged. The node replay verifies both signatures. Keep these exact lengths local to each fixture.

## Fixed-width follow-up

The [fixed-width replay](research/authoring-v16/fixed/README.md) matches per-case VM costs on this entry. The general helper still needs separate cost work. The pinned authoring v16 results above remain available for comparison.

## Dual-mode admission · compiler 48f9aa41b

The [paired SDK replay](research/dual-sdk/) checks the same frozen
transactions against compiled-source and independent admission. Earlier
driver assumptions must follow the measured entry and receipt pin.
The new replay checks both complete proof and effect digests and
preserves the native and external witness boundaries.
