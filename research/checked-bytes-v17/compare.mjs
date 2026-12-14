// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'

const dir = process.argv[2]
const read = name => JSON.parse(readFileSync(join(dir, name + '.json')))
const rows = read('pairs')
const builds = read('admission')
assert.equal(rows.length, 13)
assert.equal(new Set(rows.map(r => r.name)).size, rows.length)
assert.equal(builds.length, 6)
const exits = [0, 0, 0, 77, 77, 77, 19, 13, 13, 19, 13, 13, 13]
const increases = []
const metrics = ['group_cycles', 'instructions', 'ecalls', 'stack_bytes', 'touched_bytes', 'elf_bytes']
for (const [index, row] of rows.entries()) {
  assert.equal(row.expected, exits[index])
  assert.equal(row.upstream.exit, row.expected)
  for (const side of ['manual', 'before', 'after']) {
    const record = row[side]
    assert.equal(record.packed, row.upstream.packed)
    assert.deepEqual(record.inputs, row.upstream.inputs)
    assert.equal(record.exit, row.expected)
    const matches = builds.filter(b => b.name === 'unlock' && b.side === side)
    assert.deepEqual(matches.map(b => b.mode), ['compiled', 'independent'])
    for (const build of matches) {
      assert.equal(record.elf_sha256, build.elf)
      assert.equal(record.elf_bytes, build.bytes)
      const cases = build.failure.assignments.filter(a => a.declaration === 'FundsError')
      assert.equal(cases.length, 3)
      assert.deepEqual(Object.fromEntries(cases.map(a => [a.variant, a.exit])),
        { NoArgs: 19, TotalSizeNotMatch: 13, PctsNotFound: 77 })
    }
    assert.deepEqual(record.syscalls, row.manual.syscalls)
    for (const key of metrics) {
      assert.ok(Number.isSafeInteger(record[key]) && record[key] > 0)
      if (side !== 'after' && row.after[key] > record[key]) {
        increases.push({ name: row.name, key, control: side, baseline: record[key], candidate: row.after[key] })
      }
    }
  }
}
const cost = side => ({
  cycles: rows.reduce((sum, row) => sum + row[side].group_cycles, 0),
  instructions: rows.reduce((sum, row) => sum + row[side].instructions, 0),
  ecalls: rows.reduce((sum, row) => sum + row[side].ecalls, 0),
  stack: Math.max(...rows.map(row => row[side].stack_bytes)),
  elf: rows[0][side].elf_bytes
})
const summary = { upstream: cost('upstream'), manual: cost('manual'), before: cost('before'), after: cost('after'), increases }
writeFileSync(join(dir, 'cost.json'), JSON.stringify(summary, null, 2) + '\n')
console.log(summary)
assert.equal(increases.length, 0, 'Review per-path costs before adopting the decoder')
