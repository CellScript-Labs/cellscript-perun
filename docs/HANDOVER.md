# Maintaining Perun

1. Start from a clean clone. Run `./scripts/check.sh` at the repository root and retain the selected commit, Rust and LLVM versions, and test output. The compiler is fetched at [compiler.rev](../compiler.rev). The reference protocol is recorded in [upstream.rev](../upstream.rev).
2. For a change in reference behavior, inspect [the original entry](https://github.com/perun-network/perun-ckb-contract/blob/1effe30f6a1ce24dc0b35c0ff33b492a87eb1958/contracts/perun-funds-lockscript/src/lib.rs), its callers, serialization and linked dependencies. Record the new provenance separately. Keep the old commit and fixtures reachable. Rebuild the original and reproduce prior verdicts before attributing a delta to the compiler.
3. Review the generated metadata, EffectFacts, proof obligations, ELF hash and deployment identities. Put protocol improvements on a distinct change path with their own acceptance cases. Never silently regenerate expected results to pass CI.
4. Before any migration, check the exact deployed Lock and Type identities, data encoding, argument lengths, witness fields, code dependencies and live Cell selection. Require both Developer and Architect acceptance and signed transactions on a pinned local CKB node. Neither mainnet deployment nor replacement is authorized here.
5. Keep [feedback](../CELLSCRIPT_FEEDBACK.md), [evidence](EQUIVALENCE.md), original notices, author history and unresolved items with the repository. Any access grant, transfer or change in long-term ownership requires authorization from both parties.

## Composition to validate

The actual channel Type input discharges a required child of the funds spend. Link it to the complete Script hash in each funds Lock and reserve the channel state transition once. Require a separate payout assignment for each beneficiary.

This is a design constraint for future ProtocolBundle and Recipe replay. No signed bundle or cross-protocol composition is claimed.

## Signed reference lifecycle

Reproduce [the paired channel trial](SIGNED_NODE.md) before changing channel encodings, toolchains or the funds Script identity. Compare the two final state digests, six independent transaction signatures and all twelve rejected alternatives. Run the [two channel benches](CHANNELS.md) and compare the six program identities and two verifier hashes. Rebuild the verifiers from the exact archived source whenever the upstream pin changes. The direct transaction builder does not establish bundle acceptance.
