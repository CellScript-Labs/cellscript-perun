#[allow(dead_code)]
#[path = "../.deps/cellscript/tests/support/cost_measurement.rs"]
mod cost_measurement;
#[path = "../.deps/cellscript/tests/support/cost_trace.rs"]
mod cost_trace;

use ckb_testtool::{
    builtin::ALWAYS_SUCCESS,
    ckb_script::ScriptGroupType,
    ckb_types::{
        bytes::Bytes,
        core::{TransactionBuilder, TransactionView},
        packed,
        prelude::*,
    },
    context::Context,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

fn observe(
    context: &Context,
    tx: &TransactionView,
    script: &packed::Script,
    role: ScriptGroupType,
    elf: &[u8],
    expected: bool,
) -> Value {
    let max = 100_000_000;
    let verdict = context.verify_tx(tx, max);
    let observed = cost_trace::measure(context, tx, script, role, max);
    assert_eq!(observed.status, "measured", "{:?}", observed.unavailable_reason);
    assert_eq!(verdict.is_ok(), expected, "whole transaction: {verdict:?}");
    assert_eq!(observed.exit_code == Some(0), expected, "group: {:?}", observed.exit_code);
    let [vm] = observed.vms.as_slice() else { panic!("expected exactly one VM") };
    assert_eq!(vm.program_sha256, hex::encode(Sha256::digest(elf)));
    assert!(observed.authoritative_cycles.unwrap() > 0);
    let lock = packed::Script::new_builder().args(Bytes::from(vec![0; 20]).pack()).build();
    let code = packed::CellOutput::new_builder().lock(lock).build();
    let occupied = code.occupied_capacity(ckb_testtool::ckb_types::core::Capacity::bytes(elf.len()).unwrap()).unwrap();
    assert_eq!(occupied.as_u64(), (elf.len() as u64 + 61) * 100_000_000);
    json!({
        "code_cell_shannons": occupied.as_u64(),
        "elf_sha256": vm.program_sha256, "elf_bytes": elf.len(),
        "exit": observed.exit_code, "group_cycles": observed.authoritative_cycles,
        "stack_bytes": vm.observed_stack_bytes, "touched_bytes": vm.touched_guest_page_bytes,
        "instructions": vm.instructions.values().sum::<u64>(), "syscalls": vm.syscalls.values().sum::<u64>(),
        "witness_payload_bytes": tx.witnesses().into_iter().map(|v| v.raw_data().len()).sum::<usize>(),
        "tx_bytes": tx.data().as_slice().len(), "script_hash": hex::encode(script.calc_script_hash().as_slice()),
    })
}

fn save(rows: Vec<Value>) {
    let summary = serde_json::to_string_pretty(&rows).unwrap() + "\n";
    std::fs::create_dir_all("target").unwrap();
    std::fs::write("target/measurements.json", &summary).unwrap();
    {
        let reference = std::fs::read_to_string("docs/measurements.json").unwrap();
        assert_eq!(serde_json::from_str::<Value>(&reference).unwrap(), json!(rows));
    }
}
fn execute(elf: &[u8], kinds: &[u8], arg_len: usize, output_match: bool, accept: bool) -> Value {
    let mut ctx = Context::new_with_deterministic_rng();
    let helper = ctx.deploy_cell(ALWAYS_SUCCESS.clone());
    let other = ctx.build_script(&helper, Bytes::from_static(b"decoy")).unwrap();
    let channel = ctx.build_script(&helper, Bytes::from_static(b"channel")).unwrap();
    let mut args = channel.calc_script_hash().as_slice().to_vec();
    args.resize(arg_len, 0);
    let op = ctx.deploy_cell(Bytes::copy_from_slice(elf));
    let funds = ctx.build_script(&op, args.into()).unwrap();
    let mut builder = TransactionBuilder::default();
    for (i, kind) in kinds.iter().enumerate() {
        let ty = match kind {
            0 => None,
            1 => Some(channel.clone()),
            2 => Some(other.clone()),
            _ => unreachable!(),
        };
        let lock = if i == 0 { funds.clone() } else { other.clone() };
        let input = packed::CellOutput::new_builder().lock(lock).type_(ty.pack()).capacity(30_000_000_000u64).build();
        let previous = ctx.create_cell(input, Bytes::new());
        builder = builder.input(packed::CellInput::new_builder().previous_output(previous).build());
    }
    let out = packed::CellOutput::new_builder()
        .lock(other)
        .type_(output_match.then_some(channel).pack())
        .capacity(20_000_000_000u64)
        .build();
    let tx = ctx.complete_tx(builder.output(out).output_data(Bytes::new().pack()).build());
    observe(&ctx, &tx, &funds, ScriptGroupType::Lock, elf, accept)
}

#[test]
fn funds_lock_replay() {
    let program = cellscript::compile_file_with_entry_lock(
        "src/funds.cell",
        cellscript::CompileOptions { target: Some("riscv64-elf".into()), target_profile: Some("ckb".into()), ..Default::default() },
        "unlock",
    )
    .unwrap();
    program.validate().unwrap();
    let original = std::fs::read("target/upstream.elf").expect("run ./scripts/reference.sh first");
    let elf = cellscript::strip_vm_abi_trailer(&program.artifact_bytes);
    let mut rows = vec![];
    for (name, types, args, output, accept) in [
        ("matching funds input", &[1][..], 32, false, true),
        ("late channel", &[0, 2, 1], 32, false, true),
        ("two channels", &[0, 1, 1], 32, false, true),
        ("no types", &[0, 0], 32, false, false),
        ("decoy", &[0, 2], 32, false, false),
        ("output only", &[0], 32, true, false),
        ("empty args", &[1], 0, false, false),
        ("short args", &[1], 31, false, false),
        ("long args", &[1], 33, false, false),
    ] {
        eprintln!("case {name}");
        let a = execute(&original, types, args, output, accept);
        let b = execute(elf, types, args, output, accept);
        assert_eq!(b["exit"], a["exit"], "{name}");
        assert_eq!(a["tx_bytes"], b["tx_bytes"]);
        rows.push(json!({"name":name, "input_types":types, "args_len":args,
            "output_match":output, "accept":accept, "upstream":a, "cellscript":b}));
    }
    save(rows);
}

#[path = "support/channel.rs"]
mod channel;
#[path = "support/token.rs"]
mod token;

#[test]
fn channel_verifiers_match_the_deployments() {
    let report: Value = serde_json::from_str(include_str!("../docs/channels.json")).unwrap();
    for entry in ["ledger", "virtual"] {
        let bytes = std::fs::read(format!("target/artifacts/{entry}-engine.elf")).unwrap();
        let engine = &report["artifacts"][entry]["engine"];
        let hash = hex::encode(packed::CellOutput::calc_data_hash(&bytes).as_slice());
        assert_eq!(engine["data_hash"], hash);
        assert_eq!(engine["sha256"], hex::encode(Sha256::digest(&bytes)));
        let manifest = std::fs::read_to_string(format!("types/{entry}/Cell.toml")).unwrap();
        assert!(manifest.lines().any(|line| line == format!("code_hash = \"{hash}\"")));
    }
}
