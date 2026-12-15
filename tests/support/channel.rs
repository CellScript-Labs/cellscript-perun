// SPDX-License-Identifier: MIT
use super::*;

fn table(fields: &[Vec<u8>]) -> Vec<u8> {
    let mut cursor = 4 * (1 + fields.len()) as u32;
    let mut offsets = Vec::new();
    for field in fields {
        offsets.extend(cursor.to_le_bytes());
        cursor += field.len() as u32;
    }
    [cursor.to_le_bytes().to_vec(), offsets, fields.concat()].concat()
}

fn parameters(a: &[u8], b: &[u8], app: &[u8]) -> Vec<u8> {
    let party = |key: &[u8]| table(&[vec![1; 32], vec![2; 8], key.to_vec(), vec![4; 33]]);
    let params = table(&[party(a), party(b), vec![3; 32], vec![4; 8], app.to_vec(), vec![0, 0, 0, 0, 1], vec![1, 0, 0, 0, 7]]);
    table(&[params, vec![5; 32], vec![1], vec![0; 8], vec![6; 32], vec![4], vec![7; 36]])
}

fn execute(elf: &[u8], args: &[u8], cells: &[Option<Vec<u8>>], expected: i8) -> Value {
    let mut ctx = Context::new_with_deterministic_rng();
    let helper = ctx.deploy_cell(ALWAYS_SUCCESS.clone());
    let wallet = ctx
        .build_script_with_hash_type(&helper, ckb_testtool::ckb_types::core::ScriptHashType::Data2, Bytes::from_static(b"author"))
        .unwrap();
    let op = ctx.deploy_cell(Bytes::copy_from_slice(elf));
    let channel =
        ctx.build_script_with_hash_type(&op, ckb_testtool::ckb_types::core::ScriptHashType::Data2, Bytes::copy_from_slice(args)).unwrap();
    let mut builder = TransactionBuilder::default();
    for (i, arg) in cells.iter().enumerate() {
        let ty = arg.as_ref().map(|args| {
            ctx.build_script_with_hash_type(&helper, ckb_testtool::ckb_types::core::ScriptHashType::Data2, args.clone().into()).unwrap()
        });
        let cell = packed::CellOutput::new_builder().lock(channel.clone()).type_(ty.pack()).capacity(100_000_000_000u64).build();
        let point = ctx.create_cell(cell, Bytes::new());
        builder = builder.input(packed::CellInput::new_builder().previous_output(point).build());
        if i == 0 {
            let other = packed::CellOutput::new_builder().lock(wallet.clone()).capacity(20_000_000_000u64).build();
            let point = ctx.create_cell(other, Bytes::new());
            builder = builder.input(packed::CellInput::new_builder().previous_output(point).build());
        }
    }
    let out = packed::CellOutput::new_builder().lock(wallet).capacity(10_000_000_000u64).build();
    let tx = ctx.complete_tx(builder.output(out).output_data(Bytes::new().pack()).build());
    let row = observe(&ctx, &tx, &channel, ScriptGroupType::Lock, elf, expected == 0);
    assert_eq!(row["exit"], expected);
    row
}

#[test]
fn channel_group() {
    let mut ctx = Context::new_with_deterministic_rng();
    let helper = ctx.deploy_cell(ALWAYS_SUCCESS.clone());
    let wallet = ctx
        .build_script_with_hash_type(&helper, ckb_testtool::ckb_types::core::ScriptHashType::Data2, Bytes::from_static(b"author"))
        .unwrap()
        .calc_script_hash();
    let key = wallet.as_slice();
    let mut near = key.to_vec();
    near[31] ^= 1;
    let first = parameters(key, &near, &[]);
    let second = parameters(&near, key, &[0, 0, 0, 0]);
    let invalid = parameters(&near, &near, &[]);
    let mut cases: Vec<(String, Vec<u8>, Vec<Option<Vec<u8>>>, i8)> = vec![
        ("either party on noncontiguous group inputs".into(), vec![], vec![Some(first.clone()), Some(second.clone())], 0),
        ("opaque application".into(), vec![], vec![Some(parameters(key, &near, &[2, 0, 0, 0, 1, 2]))], 0),
        ("wrong participant on second cell".into(), vec![], vec![Some(first.clone()), Some(invalid.clone())], 26),
        ("first failure wins".into(), vec![], vec![Some(invalid), None], 26),
        ("missing Type".into(), vec![], vec![None], 77),
        ("nonempty Lock arguments".into(), vec![1], vec![None], 63),
        ("empty Type arguments".into(), vec![], vec![Some(vec![])], -1),
        ("invalid App length".into(), vec![], vec![Some(parameters(key, &near, &[2, 0, 0, 0, 1]))], -1),
    ];
    for i in [0, 4, 8, 28, 32, 36, 56, 64, 68, 76, 189, 205, 354, 359] {
        let mut changed = first.clone();
        changed[i] ^= 8;
        cases.push((format!("invalid table or Bool at byte {i}"), vec![], vec![Some(changed)], -1));
    }
    let rust = std::fs::read("target/perun-channel-lockscript.elf").unwrap();
    let program = cellscript::compile_file_with_entry_lock(
        "src/channel.cell",
        cellscript::CompileOptions { target: Some("riscv64-elf".into()), target_profile: Some("ckb".into()), ..Default::default() },
        "unlock",
    )
    .unwrap();
    let elf = cellscript::strip_vm_abi_trailer(&program.artifact_bytes);
    let mut results = Vec::new();
    for (name, args, group, expected) in cases {
        eprintln!("case {name}");
        let original = execute(&rust, &args, &group, expected);
        let translated = execute(elf, &args, &group, expected);
        assert_eq!(original["tx_bytes"], translated["tx_bytes"]);
        results.push(json!({"name":name, "upstream":original, "cellscript":translated}));
    }
    std::fs::write("target/channel.json", serde_json::to_string_pretty(&results).unwrap() + "\n").unwrap();
    assert_eq!(std::fs::read("target/channel.json").unwrap(), include_bytes!("../../docs/channel.json"));
}

#[test]
fn virtual_lock_delegates_to_type() {
    let rust = std::fs::read("target/perun-vchannel-lockscript.elf").unwrap();
    let program = cellscript::compile_file_with_entry_lock(
        "src/virtual_channel.cell",
        cellscript::CompileOptions { target: Some("riscv64-elf".into()), target_profile: Some("ckb".into()), ..Default::default() },
        "unlock",
    )
    .unwrap();
    let elf = cellscript::strip_vm_abi_trailer(&program.artifact_bytes);
    let mut rows = vec![];
    for (name, args, group) in [("empty args", vec![], vec![None]), ("opaque args and Type", vec![1, 2], vec![Some(vec![42]), None])] {
        let upstream = execute(&rust, &args, &group, 0);
        let translated = execute(elf, &args, &group, 0);
        assert_eq!(upstream["tx_bytes"], translated["tx_bytes"]);
        rows.push(json!({"name":name, "upstream":upstream, "cellscript":translated}));
    }
    std::fs::write("target/virtual.json", serde_json::to_string_pretty(&rows).unwrap() + "\n").unwrap();
    assert_eq!(std::fs::read("target/virtual.json").unwrap(), include_bytes!("../../docs/virtual.json"));
}
