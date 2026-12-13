# Authoring v16 transactions under both SDK modes

The checked Funds Lock reads its arguments directly from the first
group input. Its effect set includes that Lock read. The entry takes
no wallet-supplied argument. The three 1,063-byte transactions each
carry witness lengths of 299, 85, 0 and 0. The channel closed in the
first row. The swapped and underpaid controls keep channel exits 18
and 68. Both SDK modes preserve these bytes, including the failed
controls. The signed control study at its earlier pin remains separate.

Developer mode compiles the frozen source. Architect mode consumes the
independent artifact, metadata, lowering record and source map. Each
materialization must match the corresponding packed transaction. The
[local checks](binding.mjs) require the exact ELF digest, ProofPlan and
EffectFacts from [the entry manifest](../authoring-v16/entries.json)
in both modes. The generated TypeScript builders check the selected
witness contract. [The records](evidence.json) preserve the distinction
between the two assurance levels.

## Reproduce

Use Node 22.18 or newer. Prepare the pinned dependencies and reference
programs as in [the signed study](../authoring-v16/signed/). Set
`CELLC` to the absolute path of a binary built at [compiler.rev](compiler.rev).
The two arguments below are Git clones containing that revision and
[the SDK revision](../mixed-bundle/sdk.rev).

```sh
research/dual-sdk/replay.sh /path/to/CellScript /path/to/ckb-sdk-rust
```

The driver extracts [source.rev](source.rev), verifies the signed
receipt checksums and applies [the scoped changes](driver.patch) to
the earlier harness in a temporary tree. It runs the locked Rust
driver and generated SDK checks and compares the full output.


The selected deployment bytes match the [signed study](../authoring-v16/signed/).
These checks reuse the actual signatures. External scripts and message
construction retain their original verification boundaries. The results
do not establish whole-protocol equivalence.
