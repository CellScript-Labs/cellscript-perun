# Funds Lock entry cost

A single `lock_args channel_type: Hash` parameter reads the executing Script. The candidate compiler omits the 4,096-byte entry witness buffer for this profile. It keeps the Script load bound and requires the exact 32-byte argument. The [source](../../src/funds.cell) is identical in both runs.

| Metric | [Control](control/measurements.json) | [Candidate](candidate/measurements.json) |
| --- | ---: | ---: |
| CKB-VM group cycles, nine cases summed | 43,280 | 41,861 |
| Deployed ELF bytes | 2,464 | 2,136 |
| Minimum code capacity, CKB | 2,525 | 2,197 |
| Maximum observed stack bytes | 6,768 | 2,672 |
| Maximum touched page bytes | 16,384 | 12,288 |
| Late channel, group cycles | 8,939 | 8,774 |
| Long argument, group cycles | 1,803 | 1,643 |

The two runs match on all three successes and six rejections, including numeric exits. The three short, empty or long argument cases return 25 and reach only the entry frame. The other six enter the Lock and reach the larger stack maximum. All nine use 4,096 fewer stack bytes. The original Rust Lock still uses less stack in the late-channel case at 1,664 bytes. Both compiler runs emit ten ProofPlan records and report zero strict issues. The independent artifact check makes no semantic equivalence claim.

Each [control](control/signed.json) and [candidate](candidate/signed.json) node run opens, funds and cooperatively closes one original channel and one channel using the translated funds Lock. The two legs within a run share the channel state digest, participant signatures and final allocation. Both retain the original channel Lock and Type. Each leg includes six rejected controls. The [receipt tests](../../node/src/receipts.rs) bind the actual deployed funds ELF and replay the transactions. The table reports the separate fixed nine-case corpus. The live channel closures contain other programs and fresh signatures.

An initial shared-target trial paired the 2,136-byte deployment with a 2,464-byte observation. We excluded that trial and rebuilt both arms in isolated targets before collecting these records.

## Reproduce

The ordinary build continues to use [its public compiler](../../compiler.rev). CI also runs [the record comparison](compare.mjs). It checks saved values and relationships. A full replay requires a Git checkout containing both development commits. They may be unavailable from the public compiler remote.

Use the [project prerequisites](../../README.md#reproduce), Node 22.18 or later and a full clone of this repository. The script extracts [the study revision](baseline.rev) and each compiler revision under `target/entry-frame`, applies the same small [lockfile patch](deps.patch) for the checker's base64 dependency, and runs the unchanged project tests against the matching saved records. No public reference is overwritten. The [control](control.rev) is the immediate parent of the [candidate](candidate.rev). Both select the same upstream revision, host dependencies, toolchain and compiler defaults.

```bash
./scripts/reference.sh
node research/entry-frame/compare.mjs
research/entry-frame/replay.sh /path/to/CellScript
CKB_BIN=/path/to/ckb research/entry-frame/replay.sh /path/to/CellScript --live
```

The last command also creates two isolated CKB 0.207.0 nodes using [the project pin](../../node/ckb.rev). Fresh keys, hashes and wallet cycles can change. The saved comparison checks group costs separately. Use a distinct Cargo target directory for each compiler tree. Reusing build outputs across same-version path dependencies can select the wrong compiler. Verify the same program SHA-256 in the measured group, deployed code and signed replay.

These fixtures are finite execution evidence. Stack is the observed guest high-water mark. Touched guest pages are a separate measure. Code capacity assumes the test Lock with 61 bytes of overhead. New ELF bytes require a new deployment identity. Existing Cells continue to execute their own referenced programs.
