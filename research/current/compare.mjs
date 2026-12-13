// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { createHash } from 'node:crypto'
const json = path => JSON.parse(readFileSync(path))
const control = json(new URL('../mixed-bundle/candidate.json', import.meta.url))
const rows = json(new URL('evidence.json', import.meta.url))
const [dir] = process.argv.slice(2)
const elf = readFileSync(dir + '/funds.elf')
assert.equal(elf.length, 2136)
assert.equal(createHash('sha256').update(elf).digest('hex'), '5e1e5a2ff60b0285a737f8d4cd762efe47cb428c81f4c9a30b74891548b76311')
assert.equal(json(dir + '/metadata.json').runtime.proof_plan.length, 10)
assert.equal(rows.length, 3)
assert.equal(control.length, rows.length)
for (const [index, row] of rows.entries()) {
  const previous = control[index]
  assert.equal(row.developer, 'compiled-source')
  assert.equal(row.architect, 'independent')
  assert.notEqual(row.transaction, previous.transaction)
  assert.notEqual(row.sha256, previous.sha256)
  assert.deepEqual(Object.keys(row.recipe.actions), Object.keys(previous.recipe.actions))
  for (const field of Object.keys(previous)) {
    if (['recipe', 'sha256', 'transaction', 'bytes', 'witness_bytes'].includes(field)) continue
    assert.deepEqual(row[field], previous[field], row.step + '/' + field)
  }
  assert.deepEqual(previous.witness_bytes, [298, 85, 0, 0])
  assert.deepEqual(row.witness_bytes, [299, 85, 0, 0])
  assert.equal(row.bytes, previous.bytes + 1)
}
console.log('Verified both assurance modes and the current executable across ' + rows.length + ' projections.')
