// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict'
import fs from 'node:fs'
import { createHash } from 'node:crypto'

const sum = xs => xs.reduce((a, b) => a + b, 0)
const read = f => fs.readFileSync(f, 'utf8').trim()
function observe(slot) {
  const log = read(process.argv[2] + '/p-' + slot + '.log')
  assert.match(log, /test result: ok\. 2 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out;/)
  const rows = [], scenarios = []
  for (const line of log.split('\n')) {
    if (line.includes('CASE\t')) scenarios.push(line.split('CASE\t')[1])
    if (!line.startsWith('TX\t')) continue
    const [, action, bytes, deps, witnesses, payload, inputs, hash, signatures, result] = line.split('\t')
    assert.match(hash, /^[a-f0-9]{64}$/)
    const ok = result.match(/^ok (\d+)$/)
    const fail = result.match(/source: (.+?), cause: ValidationFailure: see error code (-?\d+) on page/)
    assert.ok(ok || fail, result)
    const stats = {
      raw_tx_hash: hash, tx_bytes: +bytes, cell_deps: +deps, witness_bytes: +witnesses,
      payload_bytes: +payload, der_lengths: JSON.parse(signatures),
      cycles: ok ? Number(ok[1]) : null
    }
    rows.push({scenario: scenarios.at(-1), action, inputs: +inputs,
      exit: fail ? Number(fail[2]) : 0, failed_group: fail?.[1] ?? null, stats})
  }
  if (slot !== 'base') {
    assert.equal(scenarios.length, 34)
    assert.equal(rows.length, 164)
    assert.deepEqual(rows.filter(r => r.failed_group).map(r => r.exit), [69,22,18,18,22,27,113,113])
  }
  return rows
}
observe('base')
const rust = observe('release'), native = observe('debug')
assert.deepEqual(rust, observe('release-1'))
assert.deepEqual(native, observe('debug-1'))
const rows = rust.map(({stats: original, ...ref}, i) => {
  const {stats: cellscript, ...actual} = native[i]
  assert.deepEqual(ref, actual)
  const deps = cellscript.cell_deps - original.cell_deps
  assert.ok(deps === 1 || deps === 2)
  assert.equal(cellscript.der_lengths.length, original.der_lengths.length)
  const delta = sum(cellscript.der_lengths) - sum(original.der_lengths)
  assert.equal(cellscript.payload_bytes - original.payload_bytes, delta)
  assert.equal(cellscript.witness_bytes - original.witness_bytes, delta)
  assert.equal(cellscript.tx_bytes - original.tx_bytes, 37 * deps + delta)
  return {...ref, original, cellscript}
})
function summarize(subset) {
  const totals = {count: subset.length}
  for (const arm of ['original','cellscript']) {
    totals[arm] = {}
    for (const field of ['cycles','tx_bytes','cell_deps','witness_bytes','payload_bytes']) {
      const values = subset.map(r => r[arm][field]).filter(x => x !== null)
      totals[arm][field] = values.length ? {count: values.length, sum: sum(values), peak: Math.max(...values)} : null
    }
  }
  return totals
}
function identity(file) {
  const bytes = fs.readFileSync('target/' + file + '.elf')
  return {bytes: bytes.length, sha256: createHash('sha256').update(bytes).digest('hex')}
}
const artifacts = {}
for (const [name, reference] of Object.entries({
  funds:'upstream', channel:'perun-channel-lockscript', virtual_channel:'perun-vchannel-lockscript',
  sample_udt:'sample-udt', ledger:'perun-channel-typescript', virtual:'perun-vchannel-typescript'
})) {
  const file = 'artifacts/' + name
  const meta = JSON.parse(read('target/' + file + '.elf.meta.json'))
  const program = artifacts[name] = {original: identity(reference), cellscript: identity(file),
    proof_records: meta.runtime.proof_plan?.length ?? 0}
  if (['ledger','virtual'].includes(name)) {
    const hash = read('types/'+ name +'/Cell.toml').match(/^code_hash = "([0-9a-f]{64})"$/m)[1]
    program.engine = {...identity(file + '-engine'), data_hash: hash}
  }
}
const report = {
  compiler: read('compiler.rev'), upstream: read('upstream.rev'),
  semantic_equivalence_claimed: false, scenarios: 34, artifacts,
  accepted: summarize(rows.filter(r => !r.failed_group)),
  rejected: summarize(rows.filter(r => r.failed_group)), all: summarize(rows), rows
}
fs.writeFileSync('target/channels.json', JSON.stringify(report, null, 2) + '\n')
console.log(report.all)
