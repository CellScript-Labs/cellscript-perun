// SPDX-License-Identifier: MIT
// Pin line selections to upstream.rev in the build script. Extract the
// variable allocation, cryptographic and header checks in a scratch copy.
import fs from 'node:fs'
function build(name, parts) {
  const file = 'contracts/perun-' + name + '-typescript/src/lib.rs'
  const src = fs.readFileSync(file, 'utf8').split('\n')
  let prev = 0
  const out = []
  for (const p of parts) {
    if (typeof p === 'string') { out.push(p); continue }
    const [a,b=src.length] = p
    if (a<=prev || b>src.length) throw Error(name+' '+p)
    out.push(...src.slice(a-1,b))
    prev = b
  }
  fs.writeFileSync(file, out.join('\n'))
}
build('channel', [
  [1,57], [69,70], [80,122],
  // The native parent has checked the thread token.
  [127,189], [202,207], [215,368], [374,427], [434,800],
  // Keep status helpers used by the remaining settlement paths.
  [801,815], [825,837], [848,924], [945,1131], [1139]
])
build('vchannel', [
  [1,45], [49,50], [60,166], [176,187], [192,238],
  // Only decoding and parent selection are needed for closes. The
  // two close phases and final rent payout run in CellScript.
  [239,243], '    Ok(())', '}',
  [267,271], '    Ok(())', '}',
  [324,395], [428,484], [501,539], [553]
])
