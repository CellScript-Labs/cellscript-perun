import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
const read = name => JSON.parse(readFileSync(new URL(name, import.meta.url), 'utf8'));
const first = read('signed.json');
const second = read('repeat.json');
assert.equal(first.revision, second.revision);
assert.equal(first.binary_sha256, second.binary_sha256);
const cases = [59, 46, 26, 77, 18, 68];
assert.notEqual(first.deployment.tx_hash, second.deployment.tx_hash);
assert.equal(new Set([...first.participants, ...second.participants]).size, 6);
assert.deepEqual(first.code_hashes, second.code_hashes);
for (const trial of [first, second]) {
  assert.equal(trial.deployment.status.status, 'committed');
  assert.equal(trial.cellscript.id, trial.original.id);
  assert.equal(trial.cellscript.state_digest, trial.original.state_digest);
  for (const leg of [trial.original, trial.cellscript]) {
    for (const phase of ['opened', 'funded', 'closed']) assert.equal(leg[phase].status.status, 'committed');
    assert.deepEqual(leg.rejected.map(r => r.result.expected.error_code), cases);
    assert(leg.rejected.every(r => r.result.matched_expected));
    console.log(leg.closed.tx_hash, Number(leg.closed.cycles));
  }
}
