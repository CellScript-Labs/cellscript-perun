# CellScript feedback · Perun

## Funds Lock stack and diagnostics · Medium · Open

Reproduce with `./scripts/check.sh`, then compare the two measured groups for “late channel” in [the rows](docs/measurements.json). The original uses 1,664 observed stack bytes and the translation 6,768. A smaller ELF and lower cycles are compatible with a larger stack frame. Investigate generic argument loading and loop frame layout before claiming memory parity. The trace also shows exit 77 versus 5 on a missing channel and 19 versus 25 on empty args. A caller interpreting Rust error numbers must adapt. Keep both error vocabularies with the corresponding deployment.

## Evidence boundary · Medium · Open

Run `./scripts/check.sh` and examine the [9 selected cases](docs/measurements.json). The independent checker accepts this artifact. The acceptance target also requires the complete original ABI, paired transactions, both assurance modes and a signed node replay. The dummy matching Type script isolates the funds predicate. It proves no channel state transition or participant authorization. The channel and virtual-channel Type and Lock programs, token handling, dispute deadlines and signed lifecycle remain open.

Track these as integration gaps. No compiler defect is inferred from an unfinished protocol. Resolve them with generic role and witness bindings and compare against actual reference executions. Record each compiler change separately from the protocol revision.

## Native library feature selection · High · Open

**Compiler** [1f465296](https://github.com/CellScript-Labs/CellScript/commit/1f465296582894c0269e890a6fd05c8f9fc1e1b8), package 0.33.0-alpha.2, Rust 1.97.1, Linux x86-64.

A downstream Rust consumer enabling only `vm-runner` with default features disabled fails before compiling the protocol. An isolated empty consumer reproduced 246 compiler errors, including missing imports of base64, clap and colored. The expected outcome is either a working native library or one precise unsupported-feature diagnostic. This repository enables `cli` and `vm-runner` explicitly. CLI integration is a build dependency even when the consumer only needs compilation and VM execution.

See the [unfiled issue candidate and minimal reproducer](https://github.com/CellScript-Labs/cellscript-ickb/blob/main/docs/ISSUE_NATIVE_FEATURES.md). Test the supported library feature combinations in isolation and gate CLI-only imports consistently. The same build configuration is used by all ten initial projects.
