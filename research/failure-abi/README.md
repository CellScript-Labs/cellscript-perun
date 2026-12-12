# 0.40 Failure ABI trial · Perun Funds Lock

**9/9 verdicts and signed exit bytes match.** Of 6 rejected pairs, 0 matched the original exit on the control and 6 matched after the migration. These are observations for the archived inputs. Full protocol equivalence remains unproven.

The first group input supplies the Lock size. Empty args return 19, a nonempty payload of the wrong size returns 13, and absence of the required channel Type returns 77. The Type hash read is guarded by the presence test. An input without a Type must not abort the scan. The extra group Lock read appears in EffectFacts.

This [opt-in source](source/) tests [CellScript #143](https://github.com/CellScript-Labs/CellScript/issues/143) against [the baseline](https://github.com/CellScript-Labs/cellscript-perun/tree/59920252ff1dda38dc1dd757bfb5b2c1e85e821f). It retains the upstream reference `1effe30f6a1ce24dc0b35c0ff33b492a87eb1958`. New code is [MIT](../../LICENSE). See [attribution and authorship](../../NOTICE.md).

## Measurements

| Corpus | Arm | Accept | Reject | Accepted cycles | Rejected cycles | ELF B | Stack B | Touched B |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| measurements | upstream | 3 | 6 | 162285 | 232204 | 36056 | 1664 | 581632 |
| measurements | control | 3 | 6 | 23765 | 19515 | 2464 | 6768 | 16384 |
| measurements | mapped | 3 | 6 | 26252 | 24320 | 2632 | 1584 | 12288 |

Cycles sum the recorded CKB-VM group executions by outcome. ELF size, peak guest stack and maximum touched bytes describe the selected program. Touched pages are a memory proxy. Group cycles include executed dependencies. See the [control](control/), [candidate](candidate/) and [report](report.json) for per-input records, code-cell capacity in shannons, hashes and source sizes. The [locked project](../../Cargo.lock) fixes the VM dependencies. Deployment hashes and signatures may change between arms.

The selected ELF grows by 168 bytes and accepted cycles rise by 2,487 in aggregate. Peak stack falls by 5,184 bytes. The selected cost comparison misses the [no-increase target](BUDGETS.md).

| Entry | Physical lines | Error identities | Failure records | All proofs | EffectFacts |
| --- | ---: | ---: | ---: | ---: | --- |
| funds | 18 → 26 | 3 | 3 | 10 → 16 | Changed |

The compiler control `72c1bc7fa3f55c1218201bde1395682c7289fad6` and the development compiler `788968d6f1bdc04d3e7ba85af533309e0ecf8112` yielded byte-identical replay JSON for unannotated sources. The public baseline uses `1f465296582894c0269e890a6fd05c8f9fc1e1b8`. The mapped comparison includes extra protocol checks. It does not isolate the cost of a constant rejection instruction. Error identities belong to the module. A runtime failure may share an exit byte with a business error.

The [harness](harness.patch) runs the independent artifact checker against ELF, lowering record, source map and metadata. It compares the entry effect sets, error catalogue, proof counts and failure identities with the report and requires zero strict issues for the listed entries. EffectFacts retain context reads, lifecycle operations and process operations. First failure belongs to control flow. Only differential execution checks the observed upstream ordering.

## Signed node execution

The upstream channel Lock and Type remain active. Only the Funds Lock changes. The channel opens, receives a second contribution and closes cooperatively. There are six paired negative checks.

[signed.json](signed.json)

The [node checks](node.patch) use a disposable CKB 0.207.0 chain at [the pinned revision](../../node/ckb.rev). They compare the failing group and signed exit. These counts stay outside the VM sample totals. Each implementation has its own deployment identity. No production deployment is implied.

## Reproduce

Use a full clone including [the baseline commit](baseline.rev) with the [project prerequisites](../../README.md). The public workflow runs the historical program and [archive checks](../../tests/failure_abi_evidence.rs). The following commands also require clean local compiler checkouts. The development revisions were unpublished at measurement time. Use the pins in the report for exact reproduction. A newer checkout is a regression experiment and may fail the byte comparisons.

```sh
research/failure-abi/replay.sh /path/to/control --control
research/failure-abi/replay.sh /path/to/development --candidate
CKB_BIN=/path/to/ckb research/failure-abi/replay.sh /path/to/development --live
```

Each invocation extracts the recorded translation commit under `target/`, applies a checked patch and builds with a separate Cargo target. The control compares the unannotated measurements. The candidate also checks saved node receipts. The live mode collects and verifies new receipts using the mapped programs. Preserve the reported files before cleaning that trial directory.
