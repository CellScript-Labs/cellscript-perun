# Direct Lock argument result on Authoring v17

The [Funds candidate](src/funds.cell) receives a `FixedBytes32` value.
It distinguishes an empty argument (19) from another incorrect length
(13), then looks for the channel Type hash among the inputs. A missing
match returns 77. The [previous study](../checked-bytes-v17/README.md)
records the extra cost of putting the result inside a record.

The [profile](profile.patch) applies to the checked byte library in the
[pinned compiler](compiler.rev). It selects one canonical Lock Script,
checks its total size against the header and the header plus 32, and
performs one exact argument read on success. A total below the header
size cannot occur on the measured domain. This profile maps such a
total to the first failure just like the manual reader. Do not use it
to diagnose a malformed serialized Script. Transport failures remain
terminal. The general library and the default Lock are unchanged.

## Replay

From the repository root, prepare the existing reference binary with
`./scripts/reference.sh`. Use Node 22, TypeScript on PATH, the compiler pin
and ckb-sdk-rust v5.1.0.

```sh
./research/direct-result-v17/replay.sh ../CellScript ../ckb-sdk-rust
```

The [runner](replay.sh) retrieves the
[original drivers](https://github.com/CellScript-Labs/cellscript-perun/tree/def16a795c9cbc63ede5a590c43c55b8e59c4c94/research/checked-bytes-v17)
from Git. It uses their pinned host, upstream reference, nine original
cases, four additional cases, independent checker, generated TypeScript
checks and cost comparator. It additionally compares every byte of the
three independently checked programs and requires every measured field
of each case to match. The printed directory retains the generated
library, both admission modes, paired VM observations and cost report.

## Results

The [measurements](cost.json) matched on two runs and a rebuild from
the compiler archive. The manual, existing and direct readers had an
identical SHA-256 of
`9c6cfb7e31268a8bb199854dc80b8dc4e1570cd77a0bcd89f282551d5ba67a30`.
All 13 numeric exits agreed with the Rust control. For each image the
two SDK runs each passed three tests and skipped nine conditional cases.

| Reader | Cycles | Instructions | ECALLs | Peak stack bytes | ELF bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Manual | 53,526 | 7,210 | 66 | 544 | 2,464 |
| Existing | 53,526 | 7,210 | 66 | 544 | 2,464 |
| Direct | 53,526 | 7,210 | 66 | 544 | 2,464 |

On compiler `4fefc88c`, the same direct source cost 67,798 cycles,
13,566 instructions, 66 ECALLs, 880 peak stack bytes and 2,920 ELF
bytes. That run exceeded the existing limits in 27 places. The old
wrapped candidate and its failure report remain available independently.
The paired VM contexts use a synthetic code Cell identity. These results
do not attest a deployment or transfer existing signed receipts.
