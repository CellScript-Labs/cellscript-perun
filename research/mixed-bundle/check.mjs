// SPDX-License-Identifier: MIT
import { readFileSync } from 'node:fs'
import assert from 'node:assert/strict'

const json = path => JSON.parse(readFileSync(path, 'utf8'))
const [option] = process.argv.slice(2)
assert.ok([undefined, '--records-only'].includes(option))

for (const arm of ['control', 'candidate']) {
  const base = `target/mixed-bundle/${arm}`
  const signed = json(`research/entry-frame/${arm}/signed.json`)
  const { closed, rejected, funded, opened } = signed.cellscript
  const evidence = json(`research/mixed-bundle/${arm}.json`)
  const trials = [closed, rejected[4], rejected[5]]
  assert.equal(evidence.length, 3)
  assert.deepEqual(evidence.map(e => e.step), ['close', 'swapped', 'short'])
  assert.deepEqual(evidence.map(e => e.recorded_channel_type_exit), [0, 18, 68])
  assert.deepEqual(evidence.map(e => e.transaction === closed.tx_hash), [true, true, false])
  assert.equal(new Set(evidence.map(e => e.sha256)).size, 3)
  assert.equal(closed.status.status, 'committed')
  const {witnesses, ...raw} = closed.tx
  const {witnesses: swapped, ...sameRaw} = trials[1].tx
  assert.deepEqual(sameRaw, raw)
  assert.notEqual(swapped[0], witnesses[0])
  assert.deepEqual(swapped.slice(1), witnesses.slice(1))
  assert.equal(trials[2].tx.witnesses[0], witnesses[0])
  assert.notEqual(trials[2].tx.witnesses[1], witnesses[1])
  assert.deepEqual(funded.tx.outputs[1].lock, opened.tx.outputs[1].lock)
  assert.equal(funded.tx.outputs[1].lock.code_hash, signed.code_hashes[3])
  for (const [i, r] of evidence.entries()) {
    const {tx, result} = trials[i]
    assert.equal(r.developer, 'compiled-source')
    assert.equal(r.architect, 'independent')
    assert.equal(r.compiler_artifacts, 1)
    assert.equal(r.bytes, 1062)
    assert.deepEqual(r.native_inputs, [2, 3])
    assert.deepEqual(r.witness_bytes, [298, 85, 0, 0])
    assert.deepEqual(tx.witnesses.map(w => (w.length - 2) / 2), r.witness_bytes)
    assert.equal(r.changed_slots_rejected_per_mode, 4)
    assert.equal(r.wrong_wallet_port_rejected_in_both_modes, true)
    assert.deepEqual(r.recipe.actions.close.entry.script, funded.tx.outputs[1].lock)
    assert.equal(Number(BigInt(tx.outputs[1].capacity)), (i === 2 ? 249 : 250) * 1e8)
    if (i !== 0) {
      assert.equal(result.status, 'rejected')
      assert.deepEqual(result.expected, {
        source: 'Inputs[0].Type', data_hash: signed.code_hashes[1], error_code: r.recorded_channel_type_exit
      })
    }
  }
  if (option === '--records-only') continue
  const effects = json(`${base}/metadata.json`).typed_semantics.entries[0].effects
  assert.deepEqual(effects.context_reads, [
    { source: {kind: 'input'}, access: 'cardinality' },
    { source: {kind: 'input'}, access: 'type-script' }
  ])
  assert.deepEqual(effects.lifecycle_ops, [])
  assert.deepEqual(effects.process_ops, [])
  for (const mode of ['developer', 'architect']) {
    const sdk = await import(`../../${base}/${mode}-sdk/src/index.ts`)
    const [entry] = sdk.entryWitnessContracts.entries
    assert.equal(entry.kind, 'lock')
    assert.deepEqual(entry.params.map(p => [p.name, p.type, p.encoding]), [['channel_type','Hash','runtime']])
    assert.equal(sdk.encodeLockEntryWitness('unlock', []).length, 0)
    assert.throws(() => sdk.encodeLockEntryWitness('unlock', [1]))
    for (const [i, r] of evidence.entries()) {
      const input = json(`${base}/${r.step}-${mode}.json`)
      assert.deepEqual(input.roles.map(role => role.index), [2,3])
      assert.deepEqual(input.transaction.witnesses.map(w => w.raw.bytes), trials[i].tx.witnesses)
      assert.deepEqual(input.artifacts[0].deployment.script, funded.tx.outputs[1].lock)
      assert.equal(input.artifacts.length, 1)
    }
  }
}
console.log(option ? 'Checked six saved projections.' : 'Both SDKs preserved the channel, wallet and empty funds slots.')
