// SPDX-License-Identifier: MIT
//! Replay a two-input Funds Lock group beside the original Perun channel and wallet.
use cellscript::{
    package::{
        Lockfile, PackageManager, ResolutionOptions,
        frozen_interface::{EntrySelection, compile_module, compile_ordinary_module},
    },
    protocol_bundle::{
        check_compiled_protocol_bundle_file, check_protocol_bundle_file,
        recipe::{Recipe, RecipeRole},
    },
};
use cellscript_ckb_adapter::{materialize_compiled_protocol_bundle_report, materialize_protocol_bundle_report};
use ckb_types::{packed, prelude::*};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{fs, path::Path, process::Command};

fn hash(bytes: &[u8]) -> String {
    format!("0x{}", hex::encode(cellscript::ckb_blake2b256(bytes)))
}
fn decode(x: &Value) -> Vec<u8> {
    hex::decode(x.as_str().unwrap().strip_prefix("0x").unwrap()).unwrap()
}
fn number(x: &Value) -> u64 {
    u64::from_str_radix(x.as_str().unwrap().strip_prefix("0x").unwrap(), 16).unwrap()
}
fn point(x: &Value) -> Value {
    json!({"index":number(&x["index"]),"tx_hash":x["tx_hash"]})
}
fn write(path: &Path, data: &Value) {
    fs::write(path, serde_json::to_string_pretty(data).unwrap() + "\n").unwrap()
}
fn freeze(path: &Path, network: &Value) {
    fs::create_dir_all(path.join("src")).unwrap();
    fs::copy("research/failure-abi/control-source/src/funds.cell", path.join("src/main.cell")).unwrap();
    let genesis = network["genesis_hash"].as_str().unwrap();
    fs::write(
        path.join("Cell.toml"),
        format!(
            r#"[package]
name = "perun-funds"
version = "0.1.0"
edition = "2027"
cellscript_version = "=0.33.0-alpha.2"
entry = "src/main.cell"

[dependencies]

[build]
target = "riscv64-elf"
target_profile = "ckb"

[environments.dev]
chain_id = "ckb_integration_test"
genesis_hash = "{genesis}"
"#
        ),
    )
    .unwrap();
    let mut manager = PackageManager::new(path);
    let manifest = manager.read_manifest().unwrap();
    let options = ResolutionOptions { environment: Some("dev".into()), offline: true, ..Default::default() };
    manager.resolve_dependencies_with_options(&options).unwrap();
    let mut lock = Lockfile::new();
    lock.package.source_hash = Some(cellscript::package::registry::compute_source_hash(path).unwrap());
    lock.merge_resolution(&manager, &manifest, &options).unwrap();
    lock.write_to_root(path).unwrap();
}

fn main() {
    let arm = std::env::args().nth(1).unwrap();
    assert!(matches!(arm.as_str(), "control" | "candidate"));
    let saved: Value = serde_json::from_slice(&fs::read(format!("research/entry-frame/{arm}/signed.json")).unwrap()).unwrap();
    let network = json!({"chain_id":"ckb_integration_test","genesis_hash":saved["genesis"]});
    let work = &Path::new("target/mixed-bundle").join(&arm);
    let pkg = work.join("funds");
    freeze(&pkg, &network);
    let path = pkg.canonicalize().unwrap();
    let root = camino::Utf8Path::from_path(&path).unwrap();
    let entry = EntrySelection::Lock("unlock".into());
    let module = compile_ordinary_module(root, "dev", Default::default(), entry.clone()).unwrap();
    let independent = compile_module(root, "dev", Default::default(), entry).unwrap();
    let [elf, metadata, record, map] = independent.bundle();
    assert_eq!(hash(elf), saved["code_hashes"][3]);
    assert_eq!(module.artifact(), elf);
    let strict = cellscript::proof_plan::soundness::check_metadata(module.metadata(), true);
    assert_eq!(strict.issue_count, 0);
    assert_eq!(format!("0x{}", hex::encode(Sha256::digest(elf))), saved["sha256"][3]);
    fs::write(work.join("funds.elf"), elf).unwrap();
    fs::write(work.join("metadata.json"), metadata).unwrap();
    fs::write(work.join("record.json"), record).unwrap();
    fs::write(work.join("map.json"), map).unwrap();
    write(&work.join("ordinary.json"), &serde_json::to_value(module.metadata()).unwrap());
    let mut descriptors = vec![];
    for (name, file) in [("developer", "ordinary.json"), ("architect", "metadata.json")] {
        let status = Command::new(std::env::var("SDK_CLI").unwrap())
            .current_dir(work)
            .args(["gen-builder", "--metadata", file, "--target", "typescript", "--output", &format!("{name}-sdk")])
            .status()
            .unwrap();
        assert!(status.success());
        let mut item = json!({"id":"funds","package_coordinate":module.package_coordinate(),"lock_node_id":module.lock_node_identity(),
            "entry":{"kind":"lock","name":"unlock"},"script_role":"lock",
            "files":{"artifact":"funds.elf","metadata":file,"builder_manifest":format!("{name}-sdk/cellscript-builder-manifest.json")},
            "deployment":{"network":network,"artifact_hash":hex::encode(cellscript::ckb_blake2b256(elf)),"script":null,
            "code_cell_dep":{"out_point":{"tx_hash":null,"index":3},"dep_type":"code"}}});
        if name == "developer" {
            item["compiled_source"] = json!({"package":"funds","environment":"dev"});
        } else {
            item["files"]["lowering_record"] = json!("record.json");
            item["files"]["source_map"] = json!("map.json");
        }
        descriptors.push(item);
    }
    let leg = &saved["cellscript"];
    for key in ["id", "state_digest", "signatures"] {
        assert_eq!(leg[key], saved["original"][key]);
    }
    assert_eq!(leg["closed"]["status"]["status"], "committed");
    let records = [("close", &leg["closed"], 0), ("swapped", &leg["rejected"][4], 18), ("short", &leg["rejected"][5], 68)].map(
        |(name, receipt, code)| {
            if code != 0 {
                assert_eq!(receipt["result"]["status"], "rejected");
                assert_eq!(
                    receipt["result"]["expected"],
                    json!({"source":"Inputs[0].Type","data_hash":saved["code_hashes"][1],"error_code":code})
                );
            }
            review(work, &saved, &network, &descriptors, name, &receipt["tx"], code)
        },
    );
    assert_eq!(records[0]["transaction"], leg["closed"]["tx_hash"]);
    assert_eq!(records[0]["transaction"], records[1]["transaction"]);
    assert_ne!(records[0]["sha256"], records[1]["sha256"]);
    assert_ne!(records[0]["transaction"], records[2]["transaction"]);
    write(&work.join("evidence.json"), &json!(records));
}

fn cell(tx: &Value, i: usize) -> Value {
    let out = &tx["outputs"][i];
    let data = &tx["outputs_data"][i];
    let packed: packed::CellOutput = serde_json::from_value::<ckb_jsonrpc_types::CellOutput>(out.clone()).unwrap().into();
    let commitment = hash(&[packed.as_slice(), &decode(data)].concat());
    json!({"cell_commitment":commitment,"capacity":number(&out["capacity"]),"lock":out["lock"],"type":out["type"],"data":data})
}

fn review(work: &Path, saved: &Value, network: &Value, items: &[Value], name: &str, tx: &Value, exit: i32) -> Value {
    let stage = "close";
    let leg = &saved["cellscript"];
    let original: packed::Transaction = serde_json::from_value::<ckb_jsonrpc_types::Transaction>(tx.clone()).unwrap().into();
    let id = format!("0x{}", hex::encode(original.calc_tx_hash().as_slice()));
    let parents = [("funded", 0), ("opened", 2), ("opened", 1), ("funded", 1)];
    let ins = vec!["channel", "wallet", "first", "second"];
    let outs = vec!["alice", "bob"];
    let head = 2;
    let mut inputs = vec![];
    assert_eq!(original.raw().inputs().len(), parents.len());
    for (i, (parent, index)) in parents.iter().enumerate() {
        let input = &tx["inputs"][i];
        assert_eq!(leg[*parent]["status"]["status"], "committed");
        let parent_tx: packed::Transaction =
            serde_json::from_value::<ckb_jsonrpc_types::Transaction>(leg[*parent]["tx"].clone()).unwrap().into();
        assert_eq!(parent_tx.calc_tx_hash().as_slice(), decode(&leg[*parent]["tx_hash"]));
        let prev = point(&input["previous_output"]);
        assert_eq!(prev["tx_hash"], leg[*parent]["tx_hash"]);
        assert_eq!(prev["index"], *index);
        let mut v = cell(&leg[*parent]["tx"], *index);
        v["out_point"] = prev;
        v["since"] = json!(number(&input["since"]));
        inputs.push(v);
    }
    let outputs: Vec<_> = (0..original.raw().outputs().len()).map(|i| cell(tx, i)).collect();
    let deps: Vec<_> = tx["cell_deps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| json!({"out_point":point(&d["out_point"]),"dep_type":d["dep_type"]}))
        .collect();
    let script = inputs[head]["lock"].clone();
    assert_eq!(script["code_hash"], saved["code_hashes"][3]);
    assert_eq!(script["hash_type"], "data2");
    assert_eq!(inputs[0]["lock"]["code_hash"], saved["code_hashes"][0]);
    assert_eq!(inputs[0]["type"]["code_hash"], saved["code_hashes"][1]);
    let channel: packed::Script = serde_json::from_value::<ckb_jsonrpc_types::Script>(inputs[0]["type"].clone()).unwrap().into();
    assert_eq!(decode(&script["args"]), channel.calc_script_hash().as_slice());
    assert_eq!(inputs.iter().filter(|c| c["lock"] == script).count(), 2);
    for i in [2, 3] {
        assert_eq!(inputs[i]["lock"], script);
        assert_eq!(inputs[i]["capacity"], 200u64 * 100_000_000);
    }
    let bob = if exit == 68 { 249u64 } else { 250 };
    assert_eq!(outputs[0]["capacity"], (1700 - bob) * 100_000_000);
    assert_eq!(outputs[1]["capacity"], bob * 100_000_000);
    assert_eq!(outputs[0]["lock"], inputs[1]["lock"]);
    assert_eq!(outputs[1]["lock"], leg["funded"]["tx"]["outputs"][2]["lock"]);
    let recipe = json!({"roots":[stage],"actions":{(stage):{"inputs":ins,"outputs":outs,
        "entry":{"entry":items[0]["entry"],"location":"input","port":"first","script_role":"lock","script":script}}}});
    let plan = serde_json::from_value::<Recipe>(recipe.clone()).unwrap().plan().unwrap();
    let roles = |ports: &Vec<&str>, cells: &Vec<Value>| {
        assert_eq!(ports.len(), cells.len());
        ports.iter().zip(cells).map(|(port, v)| (RecipeRole::new(stage, *port), v.clone())).collect()
    };
    let inputs = plan.bind_inputs(roles(&ins, &inputs)).unwrap();
    let outputs = plan.bind_outputs(roles(&outs, &outputs)).unwrap();
    let mut slots = vec![];
    let mut claims = vec![];
    assert_eq!(original.witnesses().len(), ins.len());
    for (index, w) in original.witnesses().into_iter().enumerate() {
        let bytes = w.raw_data();
        let (schema, domain) = match index {
            0 => {
                let table = packed::WitnessArgs::from_slice(&bytes).unwrap();
                assert!(table.lock().is_none() && table.output_type().is_none());
                assert!(table.input_type().is_some());
                ("WitnessArgs(none,PerunChannelClose,none)", "perun-channel-state")
            }
            1 => {
                let table = packed::WitnessArgs::from_slice(&bytes).unwrap();
                assert_eq!(table.lock().to_opt().unwrap().raw_data().len(), 65);
                assert!(table.input_type().is_none() && table.output_type().is_none());
                ("WitnessArgs(lock:secp256k1,none,none)", "secp256k1-sighash-all")
            }
            _ => {
                assert!(bytes.is_empty());
                ("empty", "empty-funds-slot")
            }
        };
        let abi = hash(schema.as_bytes());
        let digest = hash(&bytes);
        slots.push(json!({"raw":{"bytes":tx["witnesses"][index],"schema_hash":abi,"commitment":digest}}));
        claims.push(json!({"name":format!("pack-{index}"),"artifact":"funds","field":"raw","index":index,
            "ownership":"exclusive-write","abi":abi,"value_commitment":digest,"signing_domain":domain}));
    }
    let mut data = json!({"schema":"cellscript-protocol-bundle-input-v1","network":network,
        "transaction":{"version":0,"inputs":inputs,"outputs":outputs,"cell_deps":deps,"header_deps":[],"witnesses":slots,
            "fee_policy_hash":hash(b"one-ckb-fee"),"change_policy_hash":hash(b"exact-outputs")},
        "roles":[{"name":"alice-funds","artifact":"funds","location":"input","index":head,"ownership":"shared-read","expected_lock":script},
                 {"name":"bob-funds","artifact":"funds","location":"input","index":3,"ownership":"shared-read","expected_lock":script}],
        "witnesses":claims});
    for (mode, item) in ["developer", "architect"].into_iter().zip(items) {
        let mut bound = item.clone();
        bound["deployment"]["script"] = script.clone();
        bound["deployment"]["code_cell_dep"]["out_point"]["tx_hash"] = saved["deployment"]["tx_hash"].clone();
        data["artifacts"] = json!([bound]);
        write(&work.join(format!("{name}-{mode}.json")), &data);
        for index in 0..ins.len() {
            let mut changed = data.clone();
            let raw = &mut changed["transaction"]["witnesses"][index]["raw"]["bytes"];
            *raw = json!(format!("{}00", raw.as_str().unwrap()));
            let probe = work.join("changed.json");
            write(&probe, &changed);
            let error = if mode == "developer" {
                check_compiled_protocol_bundle_file(&probe).err().unwrap()
            } else {
                check_protocol_bundle_file(&probe).err().unwrap()
            };
            assert!(error.message.contains(&format!("witness[{index}].raw_bytes does not match")), "{error:?}");
        }
    }
    let developer = check_compiled_protocol_bundle_file(&work.join(format!("{name}-developer.json"))).unwrap();
    let architect = check_protocol_bundle_file(&work.join(format!("{name}-architect.json"))).unwrap();
    assert_eq!(developer.status, "ok", "{:?}", developer.conflicts);
    assert_eq!(architect.status, "ok", "{:?}", architect.conflicts);
    plan.check_compiled_projection(&developer.bundle).unwrap();
    plan.check_bundle(&architect.bundle).unwrap();
    let dev = serde_json::to_vec(&developer).unwrap();
    let arch = serde_json::to_vec(&architect).unwrap();
    assert!(materialize_protocol_bundle_report(&dev).is_err());
    assert!(materialize_compiled_protocol_bundle_report(&dev, &architect.bundle_hash).is_err());
    let (a, da) = materialize_compiled_protocol_bundle_report(&dev, &developer.bundle_hash).unwrap();
    let (b, db) = materialize_protocol_bundle_report(&arch).unwrap();
    assert_eq!(a.data().as_slice(), original.as_slice());
    assert_eq!(b.data().as_slice(), original.as_slice());
    assert_eq!(da.fee_shannons, 100_000_000);
    assert_eq!(db.fee_shannons, 100_000_000);
    assert_eq!(da.raw_transaction_hash, id);
    assert_eq!(db.raw_transaction_hash, id);
    let mut wrong = recipe.clone();
    wrong["actions"][stage]["entry"]["port"] = json!("wallet");
    let incorrect = serde_json::from_value::<Recipe>(wrong).unwrap().plan().unwrap();
    assert!(incorrect.check_compiled_projection(&developer.bundle).is_err());
    assert!(incorrect.check_bundle(&architect.bundle).is_err());
    json!({"step":name,"transaction":id,"bytes":original.as_slice().len(),
        "sha256":hex::encode(Sha256::digest(original.as_slice())),"recipe":recipe,"developer":da.artifact_assurance,
        "architect":db.artifact_assurance,"recorded_channel_type_exit":exit,"native_inputs":[head,3],"witness_bytes":original.witnesses().into_iter().map(|s|s.raw_data().len()).collect::<Vec<_>>(),
        "changed_slots_rejected_per_mode":ins.len(),"wrong_wallet_port_rejected_in_both_modes":true,"compiler_artifacts":1})
}
