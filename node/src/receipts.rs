//! Exact Script replay of both sides using their actual deployed code and outpoints.
use super::*;
use ckb_testtool::context::Context as Vm;
use ckb_types::bytes::Bytes;
use perun_common::error::Error as ContractError;
use secp256k1::{
    ecdsa::Signature,
    ecdsa::{RecoverableSignature, RecoveryId},
};

const CEILING: u64 = 100_000_000;
const BASE: &str = "0xf45444cf5da12e571a468cb521b52ba1e0b79adfb1ca7b42ab925b0c5dc6fc7e";
const GENESIS: &str = "0xb1308c5915db1ae2ed1511f83daf95224bbdef11e226d7054b5720b9efee90d5";

fn insert(ctx: &mut Vm, receipt: &Value) -> Result<()> {
    let tx = packed_tx(&receipt["tx"])?;
    ensure!(receipt["status"]["status"] == "committed");
    let hash = tx.calc_tx_hash();
    ensure!(receipt["tx_hash"] == hex0x(hash.as_slice()));
    let raw = tx.raw();
    for (i, output) in raw.outputs().into_iter().enumerate() {
        let out = packed::OutPoint::new(hash.clone(), i as u32);
        ensure!(ctx.get_cell(&out).is_none());
        ctx.create_cell_with_out_point(out, output, raw.outputs_data().get(i).context("cell data")?.raw_data());
    }
    Ok(())
}

fn accept(ctx: &Vm, tx: &packed::Transaction, cycles: &Value) -> Result<()> {
    let expected = u64::from_str_radix(cycles.as_str().context("missing cycles")?.trim_start_matches("0x"), 16)?;
    let measured = ctx.verify_tx(&tx.clone().into_view(), CEILING)?;
    let payload: usize = tx.witnesses().into_iter().map(|w| w.raw_data().len()).sum();
    println!("cycles={measured} tx={} witnesses={} payload={payload}", tx.as_slice().len(), tx.witnesses().as_slice().len());
    ensure!(measured == expected, "observed {measured}, recorded {expected}");
    Ok(())
}

fn recover(bytes: &[u8], hash: [u8; 32], pk: PublicKey) -> Result<()> {
    ensure!(bytes.len() == 65);
    let sig = RecoverableSignature::from_compact(&bytes[..64], RecoveryId::from_i32(bytes[64] as i32)?)?;
    ensure!(Secp256k1::new().recover_ecdsa(&Message::from_digest(hash), &sig)? == pk);
    Ok(())
}

fn check_tx(tx: &Value, mut expected: Value, signer: Option<(usize, PublicKey)>) -> Result<()> {
    if let Some((index, key)) = signer {
        let raw = decode_hex(tx["witnesses"][index].as_str().context("secp witness")?)?;
        let args = packed::WitnessArgs::from_slice(&raw)?;
        let sig = args.lock().to_opt().context("secp lock")?.raw_data();
        recover(&sig, tx_digest(&expected)?, key)?;
        expected["witnesses"][index] = json!(hex0x(&signatures::witness(&sig)));
    }
    ensure!(*tx == expected, "unexpected body or witnesses");
    Ok(())
}

fn verify_leg(ctx: &mut Vm, trial: &Trial<'_>, run: &Value, translated: bool) -> Result<()> {
    let a = trial.arm(translated)?;
    let digest = a.ledger.digest();
    ensure!(run["id"] == hex0x(&a.ledger.id) && run["state_digest"] == hex0x(&digest));
    let [alice, bob, outsider] = trial.participants;
    let mut signatures = Vec::new();
    for (key, raw) in [alice, bob].iter().zip(run["signatures"].as_array().context("DER signatures")?) {
        let bytes = decode_hex(raw.as_str().context("signature")?)?;
        let signature = Signature::from_der(&bytes)?;
        ensure!(signature.serialize_der().as_ref() == bytes.as_slice());
        Secp256k1::new().verify_ecdsa(&Message::from_digest(digest), &signature, key)?;
        signatures.push(bytes);
    }
    ensure!(run["signatures"].as_array().context("signatures")?.len() == 2);
    let sigs: [Vec<u8>; 2] = signatures.try_into().map_err(|_| anyhow::anyhow!("two state signatures required"))?;
    let opened = &run["opened"];
    let funded = &run["funded"];
    for (step, expected, signer) in [
        (opened, a.open(0)?, (0, alice)),
        (funded, a.fund(opened, 1, 200)?, (1, bob)),
        (&run["closed"], a.close(opened, funded, &sigs, 250)?, (1, alice)),
    ] {
        check_tx(&step["tx"], expected, Some(signer))?;
        accept(ctx, &packed_tx(&step["tx"])?, &step["cycles"])?;
        insert(ctx, step)?;
    }

    use ContractError::*;
    let swapped = [sigs[1].clone(), sigs[0].clone()];
    let cases = [
        ("nonzero start version", a.open(1)?, Some((0, alice)), "Outputs[0].Type", a.type_index, StartWithNonZeroVersion as i64),
        (
            "short second funding",
            a.fund(opened, 1, 199)?,
            Some((1, bob)),
            "Inputs[0].Type",
            a.type_index,
            OwnFundingNotInOutputs as i64,
        ),
        ("nonparticipant", a.fund(opened, 2, 200)?, Some((1, outsider)), "Inputs[0].Lock", a.channel_index, NotParticipant as i64),
        ("funds without channel", a.alone(opened)?, None, "Inputs[0].Lock", a.funds_index, PCTSNotFound as i64),
        (
            "reversed state signatures",
            a.close(opened, funded, &swapped, 250)?,
            Some((1, alice)),
            "Inputs[0].Type",
            a.type_index,
            SignatureVerificationError as i64,
        ),
        (
            "short settlement",
            a.close(opened, funded, &sigs, 249)?,
            Some((1, alice)),
            "Inputs[0].Type",
            a.type_index,
            NotAllPaid as i64,
        ),
    ];
    let rows = run["rejected"].as_array().context("control records")?;
    ensure!(rows.len() == cases.len());
    for (row, (label, expected, signer, source, id, exit)) in rows.iter().zip(cases) {
        let code = &trial.codes[id];
        let result = &row["result"];
        ensure!(result["label"] == label && result["matched_expected"] == true && result["status"] == "rejected");
        ensure!(result["expected"] == json!({"source":source,"data_hash":code,"error_code":exit}));
        let tx = &row["tx"];
        check_tx(tx, expected, signer)?;
        let error = ctx.verify_tx(&packed_tx(tx)?.into_view(), CEILING).err().context("unexpected success")?.to_string();
        for reason in [error.as_str(), result["reason"].as_str().context("node rejection")?] {
            ensure!(
                reason.contains(source) && reason.contains(&code[2..]) && reason.contains(&format!("error code {exit} ")),
                "{reason}"
            );
        }
    }
    Ok(())
}

fn replay(mut saved: Value) -> Result<()> {
    ensure!(saved["revision"] == include_str!("../ckb.rev").trim() && saved["cellbase"] == BASE && saved["genesis"] == GENESIS);
    ensure!(saved["ckb"].as_str().is_some_and(|v| v.starts_with("ckb 0.207.0 (f7fa443 ")));
    ensure!(decode_hex(saved["binary_sha256"].as_str().context("binary hash")?)?.len() == 32);
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let files = load_files(root)?;
    let codes: Vec<_> = files.iter().map(|f| ckb_hash_hex(f)).collect();
    ensure!(saved["files"] == json!(FILES) && saved["code_hashes"] == json!(codes));
    for (i, file) in files.iter().enumerate() {
        ensure!(saved["sha256"][i] == sha256_hex(file));
        let (receipt, i) = if i == ENGINE { ("engine", 0) } else { ("deployment", i) };
        let setup = &mut saved[receipt]["tx"];
        ensure!(setup["outputs"][i] == output((file.len() as u64 + 100) * SHANNONS, &always_success_lock("0x")));
        ensure!(setup["outputs_data"][i].is_null());
        setup["outputs_data"][i] = json!(hex0x(file));
    }

    let mut ctx = Vm::new_with_deterministic_rng();
    let genesis = packed::Byte32::from_slice(&decode_hex(BASE)?)?;
    for (i, name) in [(1, "secp256k1_blake160_sighash_all"), (3, "secp256k1_data")] {
        let bytes = ckb_system_scripts::BUNDLED_CELL.get(&format!("specs/cells/{name}"))?.into_owned();
        if i == 1 {
            ensure!(ckb_hash_hex(&bytes) == SECP);
        }
        ctx.create_cell_with_out_point(packed::OutPoint::new(genesis.clone(), i), packed::CellOutput::default(), Bytes::from(bytes));
    }
    insert(&mut ctx, &saved["engine"])?;
    ensure!(saved["engine"]["tx"]["outputs"].as_array().context("verifier outputs")?.len() == 2);
    ensure!(
        saved["deployment"]["tx"]["inputs"]
            == json!([{"previous_output":out_point(committed_transaction_hash(&saved["engine"])?,1),"since":"0x0"}])
    );
    insert(&mut ctx, &saved["deployment"])?;
    let mut participants = Vec::new();
    for key in saved["participants"].as_array().context("participants")? {
        participants.push(PublicKey::from_slice(&decode_hex(key.as_str().context("key")?)?)?);
    }
    let participants: [PublicKey; 3] =
        participants.try_into().map_err(|_| anyhow::anyhow!("two participants and a control key required"))?;
    let [a, b, c] = participants;
    ensure!(a != b && b != c && a != c);
    let owners = participants.map(|k| owner(&k));
    let setup = &saved["deployment"]["tx"];
    ensure!(setup["outputs"].as_array().context("setup outputs")?.len() == ENGINE + 7);
    ensure!(setup["outputs_data"].as_array().context("setup data")?.len() == ENGINE + 7);
    for (i, (owner, amount)) in owners.iter().zip(START).cycle().take(6).enumerate() {
        ensure!(setup["outputs"][ENGINE + i] == output(amount * SHANNONS, owner));
        ensure!(setup["outputs_data"][ENGINE + i] == "0x");
    }
    let nonce = decode_hex(saved["nonce"].as_str().context("nonce")?)?.try_into().map_err(|_| anyhow::anyhow!("nonce width"))?;
    let trial =
        Trial { engine: &saved["engine"], deployment: &saved["deployment"], base: BASE, codes: &codes, participants, owners, nonce };
    // Matching parameters and final allocations imply a common state message.
    for key in ["id", "state_digest", "signatures"] {
        ensure!(saved["original"][key] == saved["cellscript"][key]);
    }
    ensure!(saved["original"]["opened"]["tx_hash"] != saved["cellscript"]["opened"]["tx_hash"]);
    verify_leg(&mut ctx, &trial, &saved["original"], false)?;
    verify_leg(&mut ctx, &trial, &saved["cellscript"], true)?;
    Ok(())
}
#[test]
fn replay_signed_steps_and_controls() -> Result<()> {
    replay(serde_json::from_str(include_str!("../../docs/signed.json"))?)
}

#[test]
#[ignore = "requires receipts from scripts/node.sh"]
fn replay_fresh_chain() -> Result<()> {
    let file = Path::new(&std::env::var("RUN_DIR")?).join("signed.json");
    replay(serde_json::from_slice(&fs::read(file)?)?)
}

#[test]
fn evidence_changes_are_rejected() -> Result<()> {
    let saved: Value = serde_json::from_str(include_str!("../../docs/signed.json"))?;
    let mut changed = saved.clone();
    changed["sha256"][ENGINE] = saved["sha256"][0].clone();
    ensure!(replay(changed).is_err());
    let mut changed = saved.clone();
    changed["deployment"]["tx"]["inputs"][0]["previous_output"]["index"] = json!("0x0");
    ensure!(replay(changed).is_err());
    let mut changed = saved.clone();
    changed["code_hashes"][2] = saved["code_hashes"][3].clone();
    ensure!(replay(changed).is_err());
    let mut changed = saved.clone();
    changed["original"]["signatures"].as_array_mut().unwrap().swap(0, 1);
    ensure!(replay(changed).is_err());
    let mut changed = saved.clone();
    changed["original"]["opened"]["tx"]["witnesses"] = saved["cellscript"]["opened"]["tx"]["witnesses"].clone();
    ensure!(replay(changed).is_err());
    let mut changed = saved.clone();
    changed["original"]["rejected"][3]["result"]["expected"]["error_code"] = json!(5);
    ensure!(replay(changed).is_err());
    let mut changed = saved;
    changed["cellscript"]["rejected"].as_array_mut().unwrap().pop();
    ensure!(replay(changed).is_err());
    Ok(())
}
