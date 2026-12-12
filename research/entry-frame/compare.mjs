// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'

function read(arm, name) {
  return JSON.parse(readFileSync(new URL(`./${arm}/${name}.json`, import.meta.url)))
}

const previous = read('control', 'measurements')
const deployed = read('control', 'signed')
for (const [arm, cycles, size, peak, pages] of [
  ['control', 43280, 2464, 6768, 16384],
  ['candidate', 41861, 2136, 2672, 12288]
]) {
  const rows = read(arm, 'measurements')
  const signed = read(arm, 'signed')
  assert.equal(signed.revision, readFileSync(new URL('../../node/ckb.rev', import.meta.url), 'utf8').trim())
  assert.equal(signed.sha256.length, 4)
  assert.deepEqual(signed.sha256.slice(0, 3), deployed.sha256.slice(0, 3))
  assert.equal(rows.length, 9)
  assert.equal(rows.filter(r => r.accept).length, 3)
  for (const [i, {cellscript: current, ...fixture}] of rows.entries()) {
    const {cellscript: before, ...reference} = previous[i]
    assert.deepEqual(fixture, reference)
    assert.equal(current.elf_bytes, size)
    assert.equal('0x' + current.elf_sha256, signed.sha256[3])
    assert.equal('0x' + fixture.upstream.elf_sha256, signed.sha256[2])
    assert.equal(current.code_cell_shannons, (size + 61) * 1e8)
    assert.equal(current.tx_bytes, before.tx_bytes)
    assert.equal(current.exit, before.exit)
    assert.equal(current.exit === 0, fixture.accept)
    if (arm === 'candidate') {
      assert.equal(before.stack_bytes - current.stack_bytes, 4096)
      assert.ok(current.group_cycles < before.group_cycles)
    }
  }
  assert.equal(rows.reduce((sum, x) => sum + x.cellscript.group_cycles, 0), cycles)
  assert.equal(Math.max(...rows.map(x => x.cellscript.stack_bytes)), peak)
  assert.equal(Math.max(...rows.map(x => x.cellscript.touched_bytes)), pages)
  for (const key of ['id', 'state_digest', 'signatures']) {
    assert.deepEqual(signed.original[key], signed.cellscript[key])
  }
  for (const profile of [signed.original, signed.cellscript]) {
    for (const step of ['opened', 'funded', 'closed']) {
      assert.equal(profile[step].status.status, 'committed')
    }
    assert.equal(profile.rejected.length, 6)
    for (const {result} of profile.rejected) {
      assert.equal(result.status, 'rejected')
      assert.equal(result.matched_expected, true)
    }
  }
  console.log(arm, {cycles, size, peak, pages})
}
