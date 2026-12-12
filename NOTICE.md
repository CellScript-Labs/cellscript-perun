# Attribution

The new code in this repository is licensed under [MIT](LICENSE). Existing works and external dependencies retain their own notices and terms.

Perun is the work of Perun Network, including Norbert Dzikowski, Jan Bormet, ravi0131, Ilja von Hoessle and Sophia Koehler. See [the reference tree](https://github.com/perun-network/perun-ckb-contract/tree/1effe30f6a1ce24dc0b35c0ff33b492a87eb1958) and the [author history](https://github.com/perun-network/perun-ckb-contract/commits/1effe30f6a1ce24dc0b35c0ff33b492a87eb1958). The upstream README identifies Apache-2.0. The pin has no root LICENSE file.

The test harness imports the pinned compiler's measurement and memory observer code under the [CellScript Core Team MIT notice](licenses/CellScript-MIT). The original Rust build is fetched from its upstream repository and compiled locally.

The reference uses Rust, ckb-std, perun-common and C BLAKE2b bindings. The script build uses the pinned ckb-std libc headers in declaration-only mode. No upstream source edits are required.
