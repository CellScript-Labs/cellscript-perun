# Typed Lock arguments on Authoring v17

**Pending execution.** This candidate changes only the [Funds Lock reader](src/funds.cell).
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

## Reproduction

Use a full checkout, the repository's reference build in
`target/upstream.elf`, Node 22 and TypeScript on PATH. From the repository
root run `./research/checked-bytes-v17/replay.sh /path/to/CellScript`.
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
The [cost comparison](compare.mjs) requires the same syscall histogram
and flags each increase in cycles, instructions, ECALLs, stack, touched
memory or code size against either CellScript control. The candidate has
no signed deployment evidence. Previous signed receipts apply only to
the programs they identify.
