# Perun in CellScript

The default 0.40 build uses Authoring v17. It produces six independently checked programs and compares 44 isolated cases and 164 whole transactions in CKB-VM with the pinned Rust implementations.

| Program | Paired cases | Scope |
| --- | ---: | --- |
| [Funds Lock](src/funds.cell) | [9](docs/measurements.json) | Typed argument result and exact channel Type identity |
| [Channel Lock](src/channel.cell) | [22](docs/channel.json) | Molecule validation and participant authorization on every grouped input |
| [Virtual channel Lock](src/virtual_channel.cell) | [2](docs/virtual.json) | Unconditional approval as in upstream. This alone provides no authorization |
| [Sample UDT](src/sample_udt.cell) | [11](docs/token.json) | Owner issuance, conservation, amount encoding and overflow |
| [Channel Type](types/ledger/src/main.cell) | [shared replay](docs/channels.json) | Channel lifecycle, state flags and thread token |
| [Virtual channel Type](types/virtual/src/main.cell) | [shared replay](docs/channels.json) | Parent linkage, progression, closing phases and rent |

The two Type entries share [34 upstream scenarios](docs/CHANNELS.md) with the Locks and UDT. Each Type retains a pinned Rust verifier for part of its checks. The [signed local chain](docs/SIGNED_NODE.md) executes both translated ledger Locks and the translated Channel Type together. Experimental software only.

## Earlier experiments

[Direct typed Lock arguments](research/direct-result-v17/) match the existing Funds Lock ELF on all 13 VM cases. The [record wrapper](research/checked-bytes-v17/) exceeded the original cost limits.

[Signed replay on 0.40](research/checked-v17/) covers 2 entries and 32 proof records in each admission mode. Both modes passed 6 generated SDK tests. The report identifies the programs exercised on a fresh local chain.

The old [Funds Lock baseline](https://github.com/CellScript-Labs/cellscript-perun/tree/3e4a65ea4e4f0db45b027c2d676ef3ecdec8bf73) used the upstream channel programs.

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
| Compiler | [CellScript ff66ab05](https://github.com/CellScript-Labs/CellScript/commit/ff66ab053e07440c522b0b68929be8cb2570d69d), Edition 2027, Authoring v17 |

## Maintainer Invitation

This repository is an independent CellScript implementation of the original protocol, developed as part of the CellScript Grand Translation Programme.

We warmly invite the original authors and maintainers to claim this implementation, contribute to its development, or take over its long-term maintenance. Should the original team wish to adopt the project, we would be happy to arrange maintainer access, hand over maintenance responsibilities and, where mutually agreed, transfer the repository to their preferred GitHub organisation.

We would also be happy to continue supporting the implementation through improvements to CellScript, its compiler and associated developer tools.

Until such an arrangement is established, this repository remains an independent research implementation. It does not imply endorsement by or affiliation with the original protocol team.

## What runs today

[Witness handling and review](docs/WITNESS.md) · [Recorded layouts](docs/witness.json)

The funds Lock accepts a 32-byte channel Type Script hash in its arguments. It scans all transaction inputs, skips untyped Cells and accepts a matching full Type hash. The paired harness runs the original Rust Lock and the CellScript Lock on the same nine scenario definitions.

[CellScript source](src/funds.cell) · [Original entry](https://github.com/perun-network/perun-ckb-contract/blob/1effe30f6a1ce24dc0b35c0ff33b492a87eb1958/contracts/perun-funds-lockscript/src/lib.rs) · [Evidence and limits](docs/EQUIVALENCE.md) · [CellScript feedback](CELLSCRIPT_FEEDBACK.md)

The nine isolated Funds Lock cases use a dummy Type. The signed ledger builds each arm with its own channel Type.

## Reproduce

On Linux x86-64, install Git, Bash, Node.js 22, Rust via rustup, a C toolchain and standard build tools, Clang 16+ and LLVM tools. The first run needs network access.

```bash
rustup toolchain install 1.97.1 --profile minimal
rustup toolchain install 1.92.0 --profile minimal --target riscv64imac-unknown-none-elf
rustup target add --toolchain 1.97.1 riscv64imac-unknown-none-elf
./scripts/check.sh
./scripts/channels.sh
```

The first script prepares pinned source dependencies locally and runs locked Cargo builds and tests. No sibling CellScript checkout is required. The build writes RISC-V ELF, metadata, lowering records and source maps to `target/artifacts` and passes all four to the independent checker. The replay writes `target/measurements.json` and checks it against the [recorded rows](docs/measurements.json). See [handover notes](docs/HANDOVER.md) before changing a pin.

The default check also replays six signed transactions and twelve negative controls offline. Use [the local node procedure](docs/SIGNED_NODE.md) to repeat the full ledger trial on a fresh chain.
