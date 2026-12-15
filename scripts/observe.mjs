// SPDX-License-Identifier: MIT
// Apply to an archived upstream.rev checkout only. Keep both bench lists,
// transaction builders and their original acceptance assertions.
import fs from 'node:fs'
const dir = 'tests/src/'
function edit(file, f) {
  const old = fs.readFileSync(dir + file,'utf8')
  const next = f(old)
  if (old === next) throw Error(file)
  fs.writeFileSync(dir + file, next)
}
edit('tests.rs', s => s.replaceAll('Context::default()', 'Context::new_with_deterministic_rng()')
  .replace(/let res = \[([\s\S]*?)\]\s*\.iter\(\)\s*\.map\(\|test\| \{/g, (_, body) => {
    const names = body.match(/^[ ]+test_\w+(?=,)/gm).map(x=>x.trim())
    return 'let res = [' + body + '].iter().enumerate().map(|(i, test)| {\n' +
      'println!("CASE\\t{}", ' + JSON.stringify(names) + '[i]);'
  }))
edit('perun/random.rs', s => s.replace(/    let mut rng =[\s\S]+?\n    nonce\n/, '    crate::fixture()\n'))
edit('perun/account.rs', s => s.replace('SigningKey::random(&mut OsRng)', 'SigningKey::from_slice(&crate::fixture()).unwrap()'))
edit('perun/harness.rs', s => s.replaceAll('context.create_cell(', 'fixture_cell(context, ') + `
fn fixture_cell(ctx: &mut Context, output: CellOutput, data: Bytes) -> OutPoint {
    let point = OutPoint::new_builder().tx_hash(crate::fixture().pack()).build();
    ctx.create_cell_with_out_point(point.clone(), output, data);
    point
}
`)
const tx = 'perun/test/transaction/'
for (const f of fs.readdirSync(dir + tx)) {
  if (!f.endsWith('.rs') || !fs.readFileSync(dir+tx+f,'utf8').includes('ctx.complete_tx(rtx)')) continue
  edit(tx+f, s=>s.replaceAll('let headers: Vec<_> = ctx.headers.keys().cloned().collect();',
    'let mut headers: Vec<_> = ctx.headers.keys().cloned().collect(); headers.sort();')
    .replaceAll('ctx.complete_tx(rtx)', 'crate::complete(ctx, rtx)'))
}
edit('perun/test/client.rs', s=>s
  // The original header iterator is a randomized map. Retain every header.
  .replaceAll('let hs = ctx.headers.keys().cloned().collect();',
    'let mut hs: Vec<_> = ctx.headers.keys().cloned().collect(); hs.sort();')
  .replace(/ctx\.verify_tx\(&([a-z0-9_]+)\.tx, env\.max_cycles\)/g,
  'crate::measure(ctx, &$1.tx, env.max_cycles, "$1")'))
edit('lib.rs', s => s + `
use ckb_testtool::ckb_types::{packed::{CellDep, CellOutput}, prelude::*};

// Public synthetic fixtures only. Each Rust bench runs on a new thread.
fn fixture() -> [u8;32] {
    use rand::{RngCore, SeedableRng};
    thread_local! {
        static STREAM: std::cell::RefCell<rand::rngs::StdRng> =
            std::cell::RefCell::new(rand::rngs::StdRng::seed_from_u64(0x504552554e));
    }
    let mut b = [0;32];
    STREAM.with(|r|r.borrow_mut().fill_bytes(&mut b));
    b
}

fn complete(ctx: &mut Context, tx: TransactionView) -> TransactionView {
    let tx = ctx.complete_tx(tx);
    let loader = Loader::default();
    let mut builder = tx.as_advanced_builder();
    for parent in ["perun-channel-typescript", "perun-vchannel-typescript"] {
        let path = loader.0.join(format!("{parent}-engine"));
        if !path.is_file() { continue; }
        let digest = CellOutput::calc_data_hash(&loader.load_binary(parent));
        let point = ctx.get_cell_by_data_hash(&digest).unwrap();
        if tx.cell_deps().into_iter().any(|d| d.out_point() == point) {
            let out = ctx.deploy_cell(fs::read(path).unwrap().into());
            builder = builder.cell_dep(CellDep::new_builder().out_point(out).build());
        }
    }
    builder.build()
}

fn signature_lengths(tx: &TransactionView) -> Vec<usize> {
    use perun_common::perun_types::{ChannelWitness, ChannelWitnessUnion};
    let mut result = Vec::new();
    for field in tx.witnesses().into_iter() {
        if field.raw_data().is_empty() { continue; }
        let args = ckb_testtool::ckb_types::packed::WitnessArgs::from_slice(&field.raw_data()).unwrap();
        if let Some(body) = args.input_type().to_opt() {
            let item = ChannelWitness::from_slice(&body.raw_data()).unwrap();
            macro_rules! signatures {
                ($v:expr) => {{
                    result.push($v.sig_a().raw_data().len());
                    result.push($v.sig_b().raw_data().len());
                }};
            }
            match item.to_enum() {
                ChannelWitnessUnion::Close(c) => signatures!(c),
                ChannelWitnessUnion::Dispute(d) => signatures!(d),
                ChannelWitnessUnion::VCDispute(d) => {
                    signatures!(d);
                    signatures!(d.parent_state_sigs());
                }
                _ => {}
            }
        }
    }
    result
}

fn measure(ctx: &Context, tx: &TransactionView, max: u64, action: &str) -> Result<Cycle, Error> {
    let result = ctx.verify_tx(tx, max);
    let payload = tx.witnesses().into_iter().map(|w|w.raw_data().len()).sum::<usize>();
    println!("TX\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{:x}\\t{:?}\\t{}", action, tx.data().as_slice().len(),
        tx.cell_deps().len(), tx.witnesses().as_slice().len(), payload, tx.inputs().len(),
        tx.hash(), signature_lengths(tx), match &result { Ok(n) => format!("ok {}",n), Err(e) => e.to_string() });
    result
}
`)
