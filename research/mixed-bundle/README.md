# Perun cooperative closure with the original channel programs

The two state signatures belong to the original channel Type. The wallet authorizes its own input. The [CellScript funds Lock](../../src/funds.cell) requires an input with the specified Type script hash. Its only parameter comes from Script arguments. Neither funds Cell requires an entry witness.

The [control](control.json) and [candidate](candidate.json) record the same three requests on [two separate deployments](../entry-frame/). Each uses its own signed transactions. The original channel Lock, channel Type and wallet remain external on both. The two compiler pins are `c4a998a86` and `a624ca121`. Results below hold separately for each deployment.

| Serialized transaction | Bob receives | Wallet signature compared to the valid close | Both modes reproduce all bytes | Full execution |
| --- | ---: | --- | ---: | --- |
| Cooperative close | 250 CKB | Same | 1,062 | Committed |
| Reversed state signatures | 250 CKB | Same | 1,062 | Original Type rejects with 18 |
| Short settlement | 249 CKB | Different | 1,062 | Original Type rejects with 68 |

### What to check before presenting a result to the wallet

1. Resolve the channel, wallet and two funds inputs from their actual parents. Recipe binds the first funds input at 2. The same Lock also protects input 3. Both full arguments must equal the hash of the channel Type at 0. Moving the entry to the wallet fails in both modes. Creating the funds outputs at opening and funding does not execute the funds Lock.
2. Keep all four witnesses in order. The channel table uses 298 bytes, the wallet table 85 and both funds placeholders zero. The [SDK checks](check.mjs) confirm that the generated entry encoder produces zero bytes. The two input context reads in EffectFacts cover the count and Type scripts. The [strict check](src/main.rs) covers the funds program. External reads and signatures need separate checks.
3. Freeze the complete bytes. Each mode rejects four edits per transaction with stale commitments. The reversed state signatures change only witness 0. They leave the CKB raw transaction hash and wallet signature unchanged. The [wallet digest](../../node/src/signatures.rs) covers its own group in these fixtures with no extras. Retain a digest of the complete signed bytes as well as the raw transaction hash. The SHA-256 in each record identifies evidence only.
4. Require the actual external checks. A matching projection of either negative case is expected. A packer can preserve a transaction that a channel participant did not authorize. The [receipt test](../../node/src/receipts.rs) reconstructs the ledger, checks both participants and the wallet, executes the actual programs, and matches the rejection group, deployed code and exit. A wallet must withhold success on either refusal.

Developer uses the compiled source and Architect checks the lowering record, metadata, map and ELF independently. The [harness](src/main.rs) binds each ELF to both deployment hashes and checks that evidence cannot be exchanged across modes. These reports cover one executable CellScript artifact. A whole-slot packing declaration records existing bytes and grants no authority to sign. The recorded external exit comes from the original node receipt and its VM replay.

## Reproduce

Use the [project prerequisites](../../README.md#reproduce), Node 22.18 or later, a Git checkout containing both [development compiler commits](../entry-frame/) and the [SDK revision](sdk.rev). These development commits may be unavailable on the public remote. The first two commands replay the actual Script executions. The third independently rebuilds the two sets of SDKs and materializes the same transactions offline. Compiler trees and build directories remain separate.

```bash
./scripts/reference.sh
research/entry-frame/replay.sh /path/to/CellScript
research/mixed-bundle/replay.sh /path/to/CellScript /path/to/ckb-sdk-rust
```

Public CI checks the saved relationships with `node research/mixed-bundle/check.mjs --records-only` and runs the [public reference study](../../docs/SIGNED_NODE.md). The projections reuse the channel corpus. They add no transactions to its verdict count. Token allocations, disputes and unilateral closure require further evidence.
