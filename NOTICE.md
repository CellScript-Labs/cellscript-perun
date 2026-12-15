# Attribution

The [typed argument study](research/checked-bytes-v17/) includes the [CellScript byte library](https://github.com/CellScript-Labs/CellScript/blob/ecdb980f6aa275bb1df6ba03a6d614eec483c67f/examples/checked-bytes/checked.cell) and adapts the MIT-licensed [Spore comparison](https://github.com/CellScript-Labs/cellscript-spore/tree/67c431e050c429543cd15ff3dc3a52b2827d51fb/research/checked-bytes-v17/). See the [CellScript MIT notice](licenses/CellScript-MIT).

The new code in this repository is licensed under [MIT](LICENSE). Existing works and external dependencies retain their own notices and terms.

Perun is the work of Perun Network, including Norbert Dzikowski, Jan Bormet, ravi0131, Ilja von Hoessle and Sophia Koehler. See [the reference tree](https://github.com/perun-network/perun-ckb-contract/tree/1effe30f6a1ce24dc0b35c0ff33b492a87eb1958) and the [author history](https://github.com/perun-network/perun-ckb-contract/commits/1effe30f6a1ce24dc0b35c0ff33b492a87eb1958). The upstream README identifies Apache-2.0. The pin has no root LICENSE file.

The test harness imports the pinned compiler's measurement and memory observer code under the [CellScript Core Team MIT notice](licenses/CellScript-MIT). The original Rust build is fetched from its upstream repository and compiled locally.

The reference uses Rust, ckb-std, perun-common and C BLAKE2b bindings. The script build uses the pinned ckb-std libc headers in declaration-only mode. The reference binaries build unchanged. The [verifier extraction](scripts/engines.mjs) and [test observer](scripts/observe.mjs) modify only archived copies of Perun code for the two additional verifier binaries and paired host measurements.

The node harness adapts the programme's MIT-licensed Spore and Fiber integration helpers. See [Spore](https://github.com/CellScript-Labs/cellscript-spore) and [Fiber](https://github.com/CellScript-Labs/cellscript-fiber). It uses Perun's pinned Molecule, Solidity and signature support via Cargo, and reconstructs CKB genesis dependencies with ckb-system-scripts. All upstream dependencies retain their own terms.
