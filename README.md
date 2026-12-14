# Perun in CellScript

[Direct typed Lock arguments](research/direct-result-v17/) match the existing Funds Lock ELF on all 13 VM cases. The [record wrapper](research/checked-bytes-v17/) exceeded the original cost limits.

[Signed replay on 0.40](research/checked-v17/) covers 2 entries and 32 proof records in each admission mode. Both modes passed 6 generated SDK tests. The report identifies the programs exercised on a fresh local chain.

**Default build at 3a591203** · The [funds Lock](src/funds.cell) reads the Script size once. Empty arguments return 19, a wrong length returns 13 and a missing input channel returns 77. The VM checks all nine numeric exits. Both [signed ledger runs](docs/SIGNED_NODE.md) used the upstream channel programs and rejected the isolated funds spend with 77.

[Funds Lock argument checks](research/argument-cost/) preserve all nine numeric exits and produce the same ELF as the manual checks. Two local deployments replay the signed channel lifecycle.

**[0.40 signed deployment](research/current/)** — The native Funds Lock closes the channel with the original Channel Type. Both SDKs also reconstruct the swapped and short-payment controls. Their Channel Type exits remain 18 and 68.

[Native reimplementation and interoperability](docs/NATIVE.md) · New deployments prioritize equivalent authority, business outcomes and asset flows. Existing clients and Cells retain their protocol-specific requirements.

**[Cooperative close with original channel scripts](research/mixed-bundle/)** · Both ProtocolBundle modes reproduce each 1,062-byte close. The original channel Type still rejects reversed signatures and a short payout.

**[Script argument cost study](research/entry-frame/)** · The same funds Lock uses 4,096 fewer stack bytes and a 328-byte smaller ELF on a development compiler.

**Experimental research.** The funds Lock has 9 paired Rust and CellScript CKB-VM cases. This is one component of Perun. Do not use these artifacts to control funds.

**[0.40 Failure ABI experiment](research/failure-abi/)** · 9/9 paired verdicts and numeric exits agree, including 6 rejections. The default replay now enforces the same exits.

| Reference | Identity |
| --- | --- |
| Original project | [perun-network/perun-ckb-contract](https://github.com/perun-network/perun-ckb-contract) at [`1effe30f6a1ce24dc0b35c0ff33b492a87eb1958`](https://github.com/perun-network/perun-ckb-contract/tree/1effe30f6a1ce24dc0b35c0ff33b492a87eb1958) |
| Original authors | Perun Network, including Norbert Dzikowski, Jan Bormet, ravi0131, Ilja von Hoessle and Sophia Koehler · [Full upstream history](https://github.com/perun-network/perun-ckb-contract/commits/1effe30f6a1ce24dc0b35c0ff33b492a87eb1958) |
| Upstream license | The upstream README identifies Apache-2.0. The pin has no root LICENSE file |
| New implementation | [MIT](LICENSE) · [Attribution and scope](NOTICE.md) |
| Compiler | [CellScript `3a591203`](https://github.com/CellScript-Labs/CellScript/commit/3a591203b1dd66e632439035bbca6881fe8bfe58), Edition 2027, authoring v16 |

## Maintainer Invitation

This repository is an independent CellScript implementation of the original protocol, developed as part of the CellScript Grand Translation Programme.

We warmly invite the original authors and maintainers to claim this implementation, contribute to its development, or take over its long-term maintenance. Should the original team wish to adopt the project, we would be happy to arrange maintainer access, hand over maintenance responsibilities and, where mutually agreed, transfer the repository to their preferred GitHub organisation.

We would also be happy to continue supporting the implementation through improvements to CellScript, its compiler and associated developer tools.

Until such an arrangement is established, this repository remains an independent research implementation. It does not imply endorsement by or affiliation with the original protocol team.

## What runs today

[Witness handling and review](docs/WITNESS.md) · [Recorded layouts](docs/witness.json)

The funds Lock accepts a 32-byte channel Type Script hash in its arguments. It scans all transaction inputs, skips untyped Cells and accepts a matching full Type hash. The paired harness runs the original Rust Lock and the CellScript Lock on the same nine scenario definitions.

[CellScript source](src/funds.cell) · [Original entry](https://github.com/perun-network/perun-ckb-contract/blob/1effe30f6a1ce24dc0b35c0ff33b492a87eb1958/contracts/perun-funds-lockscript/src/lib.rs) · [Evidence and limits](docs/EQUIVALENCE.md) · [CellScript feedback](CELLSCRIPT_FEEDBACK.md)

The nine isolated comparisons use a dummy Type. A [separate signed ledger run](docs/SIGNED_NODE.md) exercises the real upstream channel Type and Lock during opening, second funding and cooperative close. Independent channel program translation, virtual channels, tokens, dispute deadlines and the remaining lifecycle paths stay open.

## Reproduce

On Linux x86-64, install Git, Bash, Rust via rustup, a C toolchain and standard build tools, Clang 16+ and LLVM tools. The first run needs network access.

```bash
rustup toolchain install 1.97.1 --profile minimal
rustup toolchain install 1.92.0 --profile minimal --target riscv64imac-unknown-none-elf
rustup target add --toolchain 1.97.1 riscv64imac-unknown-none-elf
./scripts/check.sh
```

The script prepares pinned source dependencies locally and runs locked Cargo builds and tests. No sibling CellScript checkout is required. The build writes RISC-V ELF, metadata, lowering records and source maps to `target/artifacts` and passes all four to the independent checker. The replay writes `target/measurements.json` and checks it against the [recorded rows](docs/measurements.json). See [handover notes](docs/HANDOVER.md) before changing a pin.

The default check also replays six signed transactions and twelve negative controls offline. Use [the local node procedure](docs/SIGNED_NODE.md) to repeat the full ledger trial on a fresh chain.
