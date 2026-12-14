# Typed Lock arguments on Authoring v17

**Cost gate failed.** This candidate changes only the [Funds Lock reader](src/funds.cell).
The [reference](../../upstream.rev) checks for an empty argument, parses a
Byte32, then looks for that Type hash among inputs. The candidate binds the
payload from a tagged result before interpreting it as a hash. It never
reads a payload after a length failure. The [module](src/checked.cell) comes
from the [compiler pin](compiler.rev).

| Condition | Required exit |
| --- | ---: |
| Empty Lock arguments | 19 |
| Nonempty arguments shorter or longer than 32 bytes | 13 |
| Complete argument, no matching input Type | 77 |
| Complete argument, matching input Type | 0 |

The [host](source.rev) supplies the original nine fixtures, their expected
exits and the upstream program digest. Four additional transactions have a
decoy input and a matching output, with argument lengths 0, 1, 31 and 33.
These must fail on the argument before the channel lookup.

## Results

With [1cc0aca7](https://github.com/CellScript-Labs/CellScript/commit/1cc0aca72963cfc32ae3f50d6d7341f0986e9873)
the three builds matched the upstream exits, packed transactions and
resolved inputs on all 13 cases. Each build passed both admission modes
and three generated SDK checks per mode, with nine conditional skips.
Two runs produced byte-identical admission, pair and cost files. The manual
and existing readers have the same ELF digest and the same observations on
each input. The [comparison](cost.json) checks that equality before using
the common control once. Each of the 13 cases costs more cycles and stack.
The deployed image grows once, giving 27 blocking increases. The instruction
count rises on all 13 paths. The syscall histograms match and touched
memory stays within the control.

| Measure | Manual | Existing | Typed |
| --- | ---: | ---: | ---: |
| Total group cycles | 53,526 | 53,526 | 86,461 |
| Instructions | 7,210 | 7,210 | 22,411 |
| ECALLs | 66 | 66 | 66 |
| Peak stack bytes | 544 | 544 | 1,088 |
| ELF bytes | 2,464 | 2,464 | 3,256 |

The default reader stays in place. Its named guards have zero measured
overhead against the explicit size checks on these transactions.

## Reproduction

Use a full checkout, the repository's reference build in
`target/upstream.elf`, Node 22 and TypeScript on PATH. From the repository
root run
`./research/checked-bytes-v17/replay.sh /path/to/CellScript /path/to/ckb-sdk-rust`.
The compiler workspace uses the archived CKB Rust SDK v5.1.0.
Keep the pinned compiler object available in that checkout. The archived
host's own dependency lock is used only for the measurement harness.

The [build driver](compile.mjs) compares manual guards, the existing size
predicates and the typed reader on one compiler. Both admission modes
must agree on guest bytes, failure assignments, effects and proof records.
The driver also checks the generated TypeScript builders.

The [VM comparison](checked_pairs.rs) uses separate test contexts and one
synthetic program Type and OutPoint. Each run checks the executing ELF
digest and compares packed transactions, resolved inputs, Script hashes
and numeric exits with the Rust reference. The program dependency bytes
vary by design. These coordinates carry no deployment claim.

The trial directory retains admission.json, pairs.json and cost.json.
The [cost comparison](compare.mjs) rejects a per-path increase in group
cycles, stack or touched memory and checks deployed size once per distinct
control image. Instructions and ECALLs remain diagnostic counters. Each
histogram must account for every ECALL. The candidate has
no signed deployment evidence. Previous signed receipts apply only to
the programs they identify.
