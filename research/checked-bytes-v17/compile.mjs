// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'

const [compiler, manual, before, after, output] = process.argv.slice(2)
const read = path => JSON.parse(readFileSync(path))
const sha = bytes => createHash('sha256').update(bytes).digest('hex')
const entries = [{file: './src/funds.cell', name: 'unlock', kind: 'lock'}]
const records = []
for (const { file, name, kind } of entries) {
  const sides = []
  for (const [side, source] of [['manual', manual], ['before', before], ['after', after]]) {
    const folder = join(output, side, name)
    mkdirSync(folder, { recursive: true })
    const run = (...args) => execFileSync(compiler, args, { cwd: source, stdio: ['ignore', 'pipe', 'inherit'] })
    const modes = []
    for (const mode of ['compiled', 'independent']) {
      const elf = join(folder, mode + '.elf')
      const sdk = join(folder, mode)
      run(file, '--entry-' + kind, name, '--target', 'riscv64-elf', '--target-profile', 'ckb',
        '--artifact-assurance', mode, '-o', elf)
      run('verify-artifact', elf, '--expect-target-profile', 'ckb', '--deny-fail-closed',
        '--verify-sources', '--artifact-assurance', mode)
      const meta = read(elf + '.meta.json')
      const plans = meta.runtime.proof_plan
      assert.ok(plans.length > 0)
      assert.equal(meta.runtime.proof_plan_soundness.issue_count, 0)
      assert.equal(meta.runtime.proof_plan_soundness.checked_records, plans.length)
      assert.deepEqual(meta.runtime.fail_closed_runtime_features ?? [], [])
      const endpoints = meta[kind + 's'].filter(row => row.name === name)
      assert.equal(endpoints.length, 1)
      const [entry] = endpoints
      run('gen-builder', '--target', 'typescript', '--metadata', elf + '.meta.json', '-o', sdk)
      const manifest = read(join(sdk, 'cellscript-builder-manifest.json'))
      assert.equal(manifest.artifact_hash, meta.artifact_hash)
      assert.equal(manifest.verified_bundle_id, meta.verified_artifact.verified_bundle_id ?? null)
      const generated = manifest[kind + 's'].filter(row => row.name === name)
      assert.equal(generated.length, 1)
      if (kind === 'lock') assert.deepEqual(generated[0].effects, entry.effects)
      else assert.deepEqual(generated[0].runtime_accesses, entry.ckb_runtime_accesses)
      const log = execFileSync('npm', ['test'], { cwd: sdk, encoding: 'utf8' })
      const count = key => Number(log.match(new RegExp('^# ' + key + ' ([0-9]+)$', 'm'))?.[1])
      assert.ok(count('pass') > 0 && count('fail') === 0 && count('skipped') >= 0)
      const code = readFileSync(elf)
      const record = {
        elf: sha(code), bytes: code.length, proofs: plans.length, effects: entry.effects,
        accesses: entry.ckb_runtime_accesses, failure: meta.typed_semantics.failure_abi,
        passed: count('pass'), skipped: count('skipped')
      }
      assert.ok(record.failure.assignments.length > 0)
      modes.push({ record, plans })
      records.push({ name, side, mode, ...record })
    }
    assert.deepEqual(modes[0], modes[1])
    assert.deepEqual(readFileSync(join(folder, 'compiled.elf')), readFileSync(join(folder, 'independent.elf')))
    sides.push(modes[0].record)
  }
  for (const candidate of sides.slice(1)) {
    assert.deepEqual(sides[0].failure, candidate.failure)
    assert.ok(candidate.effects)
    assert.deepEqual(sides[0].effects, candidate.effects)
  }
}
writeFileSync(join(output, 'admission.json'), JSON.stringify(records, null, 2) + '\n')
