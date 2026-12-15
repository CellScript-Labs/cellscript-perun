//! Disposable, local-only replay. Never opens a wallet or a remote RPC endpoint.
use anyhow::{Context, Result, bail, ensure};
use cellscript_tools::ckb_devnet::*;
use ckb_types::{packed, prelude::*};
use secp256k1::{Message, Secp256k1, SecretKey};
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command, thread, time::Duration};

mod chain;

mod abi;
mod ledger;
#[cfg(test)]
mod receipts;
mod signatures;
use chain::*;
use ledger::*;
use secp256k1::PublicKey;
use signatures::*;

const FILES: [&str; 7] = [
    "target/perun-channel-lockscript.elf",
    "target/perun-channel-typescript.elf",
    "target/upstream.elf",
    "target/artifacts/funds.elf",
    "target/artifacts/channel.elf",
    "target/artifacts/ledger.elf",
    "target/artifacts/ledger-engine.elf",
];
const ENGINE: usize = FILES.len() - 1;
const SECP: &str = "0x709f3fda12f561cfacf92273c57a98fede188a3f1a59b1f888d113f9cce08649";

fn key() -> Result<SecretKey> {
    let mut buf = [0; 32];
    getrandom::fill(&mut buf)?;
    Ok(SecretKey::from_slice(&buf)?)
}
fn owner(pk: &PublicKey) -> Value {
    json!({"code_hash":SECP,"hash_type":"data","args":hex0x(&ckb_hash(&pk.serialize())[..20])})
}
fn dep(hash: &str, index: u64) -> Value {
    json!({"out_point":out_point(hash,index),"dep_type":"code"})
}

fn load_files(root: &Path) -> Result<Vec<Vec<u8>>> {
    Ok(FILES.iter().map(|name| fs::read(root.join(name))).collect::<std::io::Result<_>>()?)
}
fn deploy(net: &mut CkbDevnet, base: &str, files: &[Vec<u8>], owners: &[Value; 3]) -> Result<(Value, Value)> {
    let mut outputs = vec![];
    let mut data = vec![];
    let mut capacity = 0;
    let miner = always_success_lock("0x");
    for code in &files[..ENGINE] {
        let cap = (code.len() as u64 + 100) * SHANNONS;
        outputs.push(output(cap, &miner));
        data.push(hex0x(code));
        capacity += cap;
    }

    for _ in 0..2 {
        for (owner, amount) in owners.iter().zip(START) {
            outputs.push(output(amount * SHANNONS, owner));
            data.push("0x".into());
            capacity += amount * SHANNONS;
        }
    }
    // The verifier and six other programs exceed the pool's per-tx byte
    // limit together. Spend only the verifier deployment's change on setup.
    let guest = &files[ENGINE];
    let guest_capacity = (guest.len() as u64 + 100) * SHANNONS;
    let funding = net.collect_spendable(capacity + guest_capacity + 1000 * SHANNONS)?;
    let inputs = funding_cells(&funding);
    let change = funding["total_capacity"].as_u64().context("total")? - guest_capacity;
    let prepare = transaction(
        inputs,
        vec![output(guest_capacity, &miner), output(change, &miner)],
        vec![hex0x(guest), "0x".into()],
        vec![always_success_dep(base)],
        vec!["0x".into(); inputs.len()],
        vec![],
    )?;
    let engine = commit(net, &prepare, "deploy ledger verifier")?;
    outputs.push(output(change - capacity, &miner));
    data.push("0x".into());
    let setup = transaction(&[input(&engine, 1)], outputs, data, vec![always_success_dep(base)], vec!["0x".into()], vec![])?;
    Ok((engine, commit(net, &setup, "deploy and fund both legs")?))
}

fn main() -> Result<()> {
    let repo = Path::new(".deps/ckb").canonicalize()?;
    let binary = Path::new(&std::env::var("CKB_BIN")?).canonicalize()?;
    let version = String::from_utf8(Command::new(&binary).arg("--version").output()?.stdout)?;
    let revision = include_str!("../ckb.rev").trim();
    ensure!(version.starts_with(&format!("ckb 0.207.0 ({} ", &revision[..7])), "unexpected CKB version {version}");
    let dir = fs::canonicalize(std::env::var("RUN_DIR")?)?;
    let files = load_files(Path::new("."))?;
    let mut net = CkbDevnet::new(repo, binary.clone(), dir.clone())?;
    net.start()?;
    let genesis = net.get_block_by_number(0)?;
    let cellbase = &genesis["transactions"][0];
    let base = cellbase["hash"].as_str().context("genesis cellbase hash")?;

    ensure!(ckb_hash_hex(&decode_hex(cellbase["outputs_data"][1].as_str().context("secp")?)?) == SECP);

    let keys = [key()?, key()?, key()?];
    let participants = keys.map(|k| k.public_key(&Secp256k1::new()));
    let owners = participants.map(|p| owner(&p));
    let mut nonce = [0u8; 32];
    getrandom::fill(&mut nonce)?;
    let (mut engine, mut deployment) = deploy(&mut net, base, &files, &owners)?;
    let codes: Vec<_> = files.iter().map(|f| ckb_hash_hex(f)).collect();
    let trial = Trial { engine: &engine, deployment: &deployment, base, codes: &codes, participants, owners, nonce };
    let original = trial.run(&net, &keys, false)?;
    let translated = trial.run(&net, &keys, true)?;
    engine["tx"]["outputs_data"][0] = Value::Null;
    for i in 0..ENGINE {
        deployment["tx"]["outputs_data"][i] = Value::Null;
    }
    let report = json!({"revision":revision,"ckb":version.trim(),"binary_sha256":sha256_hex(&fs::read(binary)?),
        "genesis":genesis["header"]["hash"],"cellbase":base,"participants":participants.map(|p|hex0x(&p.serialize())),"nonce":hex0x(&nonce),
        "files":FILES,"code_hashes":codes,"sha256":files.iter().map(|f|sha256_hex(f)).collect::<Vec<_>>(),
        "engine":engine,"deployment":deployment,"original":original,"cellscript":translated});
    fs::write(dir.join("signed.json"), serde_json::to_string_pretty(&report)? + "\n")?;
    Ok(())
}
