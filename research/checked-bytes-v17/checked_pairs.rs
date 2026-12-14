// SPDX-License-Identifier: MIT
// Included only in the archived replay harness. The synthetic Type and
// OutPoint identify the same code cell in four separate VM contexts.
fn coordinate(domain: u8, index: u32) -> packed::OutPoint {
    packed::OutPoint::new_builder().tx_hash([domain; 32].pack()).index(index).build()
}

fn fixed_program(ctx: &mut Context, elf: &[u8]) -> packed::OutPoint {
    let point = coordinate(0x50, 0);
    let identity = packed::Script::new_builder().code_hash([0x49; 32].pack()).build();
    let output = packed::CellOutput::new_builder().type_(Some(identity).pack()).capacity(200_000 * 100_000_000u64).build();
    ctx.create_cell_with_out_point(point.clone(), output, Bytes::copy_from_slice(elf));
    point
}

#[test]
fn checked_byte_pairs() {
    use std::fs;
    let original = fs::read("target/upstream.elf").unwrap();
    let load = |side| fs::read(format!("target/{side}/unlock/compiled.elf")).unwrap();
    let manual = load("manual");
    let before = load("before");
    let after = load("after");
    let fixtures: Vec<Value> = serde_json::from_slice(&fs::read("docs/measurements.json").unwrap()).unwrap();
    assert_eq!(fixtures.len(), 9);
    let mut pairs = Vec::new();
    let mut compare = |name: &str, kinds: &[u8], width: usize, output: bool, exit: i64| {
        let run = |elf: &[u8]| {
            let result = execute(elf, kinds, width, output, exit == 0);
            assert_eq!(result["exit"], exit, "{name}");
            result
        };
        let rust = run(&original);
        let control = run(&manual);
        let old = run(&before);
        let new = run(&after);
        assert!(rust["packed"].is_string());
        assert_eq!(rust["inputs"].as_array().unwrap().len(), kinds.len());
        for candidate in [&control, &old, &new] {
            for key in ["packed", "inputs", "script_hash"] {
                assert_eq!(candidate[key], rust[key], "{name} {key}");
            }
        }
        pairs.push(json!({
            "name":name, "width":width, "output_match":output, "kinds":kinds, "expected":exit,
            "upstream":rust, "manual":control, "before":old, "after":new
        }));
    };
    for row in &fixtures {
        let reference = &row["upstream"];
        assert_eq!(reference["elf_sha256"], hex::encode(Sha256::digest(&original)));
        let kinds: Vec<u8> = serde_json::from_value(row["input_types"].clone()).unwrap();
        compare(
            row["name"].as_str().unwrap(),
            &kinds,
            row["args_len"].as_u64().unwrap() as usize,
            row["output_match"].as_bool().unwrap(),
            reference["exit"].as_i64().unwrap(),
        );
    }
    // Both channel lookup and length would reject. The length decision wins.
    for (width, exit) in [(0, 19), (1, 13), (31, 13), (33, 13)] {
        compare(&format!("decoy and {width} argument bytes"), &[0, 2], width, true, exit);
    }
    fs::write("target/pairs.json", serde_json::to_string_pretty(&pairs).unwrap() + "\n").unwrap();
}
