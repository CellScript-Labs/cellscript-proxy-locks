// SPDX-License-Identifier: MIT
//! Each paired fixture changes only the measured Script implementation.
#[allow(dead_code)]
#[rustfmt::skip]
#[path = "../.deps/cellscript/tests/support/cost_measurement.rs"]
mod cost_measurement;
#[rustfmt::skip]
#[path = "../.deps/cellscript/tests/support/cost_trace.rs"]
mod cost_trace;
use cellscript_proxy_locks::{PROGRAMS, sha};
use ckb_testtool::{
    builtin::ALWAYS_SUCCESS,
    ckb_script::ScriptGroupType,
    ckb_types::{
        bytes::Bytes,
        core::{ScriptHashType, TransactionBuilder, TransactionView},
        packed,
        prelude::*,
    },
    context::Context,
};
use serde_json::{Value, json};
use std::{collections::BTreeSet, fs};
const MAX_CYCLES: u64 = 100_000_000;
const UNIT: u64 = 100_000_000;
const POINT_INDEX: u32 = 0x87654321;

#[derive(Clone, Default)]
struct Case {
    width: Option<usize>,
    flip: Option<usize>,
    since: Vec<u64>,
    minimum: u64,
    input_type: bool,
    output_type: bool,
    raw: bool,
    destroy: bool,
    different: bool,
    omit_owner: bool,
}

fn cases(entry: &str) -> Vec<(String, Case, i8)> {
    let mut list = vec![];
    let mut push = |name: &str, c: Case, code| list.push((name.to_owned(), c, code));
    let base = || Case {
        since: vec![4],
        minimum: 4,
        input_type: matches!(entry, "input_type_proxy" | "type_burn"),
        output_type: entry == "output_type_proxy",
        ..Default::default()
    };
    push("matched", base(), 0);
    push("opaque-witnesses", Case { raw: true, ..base() }, 0);
    if entry == "test_only" {
        return list;
    }
    let size = match entry {
        "time_lock" => 40,
        "single_use" => 36,
        _ => 32,
    };
    let short = if matches!(entry, "time_lock" | "discover") { 5 } else { 4 };
    let absent = if matches!(entry, "time_lock" | "single_use") { 7 } else { 6 };
    for n in [0, size - 1, size + 1, 4097] {
        push(&format!("args-{n}"), Case { width: Some(n), ..base() }, if n < size { short } else { 0 });
    }
    for i in [0, 15, 31] {
        push(&format!("corrupt-{i}"), Case { flip: Some(i), ..base() }, absent);
    }
    match entry {
        "input_type_proxy" | "output_type_proxy" | "type_burn" => {
            push("absent", Case { input_type: false, output_type: false, ..base() }, 6);
            push(
                "both-sides",
                Case { input_type: true, output_type: true, ..base() },
                if entry == "type_burn" { 6 } else { 0 },
            );
            push("wrong-side", Case { input_type: !base().input_type, output_type: !base().output_type, ..base() }, 6);
        }
        "single_use" => {
            push("index-low", Case { flip: Some(32), ..base() }, 7);
            push("index-high", Case { flip: Some(35), ..base() }, 7);
            push("other-since", Case { since: vec![1 << 63 | 13], ..base() }, 0);
        }
        "lock_proxy" => {
            push("owner-absent", Case { omit_owner: true, ..base() }, 6);
            push("two-group-inputs", Case { since: vec![4, 2], ..base() }, 0);
        }
        "time_lock" => {
            const REL: u64 = 1 << 63;
            const TS: u64 = 2 << 61;
            let epoch = |n: u64, i: u64, l: u64| (1 << 61) | n | (i << 24) | (l << 40);
            push("owner-absent", Case { omit_owner: true, ..base() }, 7);
            push("owner-before-time", Case { omit_owner: true, since: vec![0], ..base() }, 7);
            for (label, minimum, since, code) in [
                ("early", 4, vec![2], 6),
                ("above", 4, vec![233], 0),
                ("second-early", 4, vec![5, 3], 6),
                ("first-early", 4, vec![3, 5], 6),
                ("two-mature", 4, vec![5, 4], 0),
                ("relative-before", REL | 4, vec![REL | 3], 6),
                ("relative-equal", REL | 4, vec![REL | 4], 0),
                ("timestamp-before", TS | 19, vec![TS | 18], 6),
                ("timestamp-above", TS | 19, vec![TS | 20], 0),
                ("relative-absolute", REL | 4, vec![1], 0),
                ("different-metrics", TS | 19, vec![1], 0),
                ("epoch-number", epoch(5, 0, 1), vec![epoch(4, 3, 4)], 6),
                ("epoch-before", epoch(5, 2, 5), vec![epoch(5, 1, 3)], 6),
                ("epoch-above", epoch(5, 2, 5), vec![epoch(5, 3, 7)], 0),
                ("epoch-equal", epoch(5, 2, 4), vec![epoch(5, 1, 2)], 0),
                ("epoch-zero-length", epoch(5, 0, 0), vec![epoch(5, 0, 2)], 0),
                ("epoch-fraction-max", epoch(5, 65534, 65535), vec![epoch(5, 65533, 65534)], 6),
            ] {
                push(label, Case { minimum, since, ..base() }, code);
            }
        }
        "discover" => {
            push("mismatched-second-output", Case { different: true, ..base() }, 6);
            push("destroy", Case { destroy: true, ..base() }, 0);
            push("destroy-bad-prefix", Case { destroy: true, width: Some(31), ..base() }, 5);
        }
        _ => unreachable!(),
    }
    list
}

fn cell(lock: &packed::Script, ty: Option<packed::Script>, capacity: u64) -> packed::CellOutput {
    packed::CellOutput::new_builder().lock(lock.clone()).type_(ty.pack()).capacity(capacity).build()
}

fn fixture_hash(ctx: &Context, tx: &TransactionView, selected: &packed::Script, point: &packed::OutPoint) -> String {
    let neutral = |c: packed::CellOutput| {
        let placeholder = packed::Script::new_builder().args(selected.args()).build();
        if c.lock() == *selected {
            c.as_builder().lock(placeholder).build()
        } else if c.type_().to_opt().as_ref() == Some(selected) {
            c.as_builder().type_(Some(placeholder).pack()).build()
        } else {
            c
        }
    };
    let deps =
        tx.cell_deps_iter()
            .map(|dep| {
                if dep.out_point() == *point { dep.as_builder().out_point(packed::OutPoint::default()).build() } else { dep }
            })
            .collect();
    let normalized =
        tx.as_advanced_builder().set_outputs(tx.outputs().into_iter().map(neutral).collect()).set_cell_deps(deps).build();
    let mut digests = vec![sha(normalized.data().as_slice())];
    for pt in tx.input_pts_iter() {
        let (input, data) = ctx.get_cell(&pt).unwrap();
        digests.push(sha(neutral(input).as_slice()));
        digests.push(sha(&data));
    }
    sha(digests.concat().as_bytes())
}

fn execute(entry: &str, c: &Case, elf: &Bytes, expected: i8, reference: bool) -> (Value, Value) {
    let mut ctx = Context::new_with_deterministic_rng();
    let always = ctx.deploy_cell(ALWAYS_SUCCESS.clone());
    let mut benign = |tag| ctx.build_script_with_hash_type(&always, ScriptHashType::Data2, Bytes::from(vec![tag])).unwrap();
    let owner = benign(1);
    let other = benign(2);
    let ty = benign(3);
    let target = packed::OutPoint::new([0x24; 32].pack(), POINT_INDEX);
    let data = Bytes::from_static(b"discover me");
    let mut args = match entry {
        "input_type_proxy" | "output_type_proxy" | "type_burn" => ty.calc_script_hash().as_slice().to_vec(),
        "single_use" => target.as_slice().to_vec(),
        "discover" => packed::CellOutput::calc_data_hash(&data).as_slice().to_vec(),
        "test_only" => vec![],
        _ => owner.calc_script_hash().as_slice().to_vec(),
    };
    if entry == "time_lock" {
        args.extend(c.minimum.to_le_bytes());
    }
    if let Some(len) = c.width {
        args.resize(len, 0xde);
    }
    if let Some(i) = c.flip {
        args[i] ^= 1;
    }
    let point = ctx.deploy_cell(elf.clone());
    let selected = ctx.build_script_with_hash_type(&point, ScriptHashType::Data2, Bytes::copy_from_slice(&args)).unwrap();
    let is_type = entry == "discover";
    let mut b = TransactionBuilder::default();
    let mut balance = 0;
    for (i, since) in c.since.iter().enumerate() {
        let p = packed::OutPoint::new([0x48; 32].pack(), i as u32);
        let lock = if is_type { &other } else { &selected };
        let input = cell(lock, (is_type && c.destroy).then(|| selected.clone()), 10_000 * UNIT);
        balance += u64::from(input.capacity());
        ctx.create_cell_with_out_point(p.clone(), input, Bytes::new());
        b = b.input(packed::CellInput::new_builder().previous_output(p).since(*since).build());
    }
    let input = cell(if c.omit_owner { &other } else { &owner }, c.input_type.then(|| ty.clone()), 200 * UNIT);
    balance += u64::from(input.capacity());
    ctx.create_cell_with_out_point(target.clone(), input, Bytes::new());
    b = b.input(packed::CellInput::new_builder().previous_output(target).build());
    if is_type && !c.destroy {
        for i in 0..2 {
            let output = cell(&other, Some(selected.clone()), 5000 * UNIT);
            balance -= u64::from(output.capacity());
            let payload = if i == 1 && c.different { Bytes::new() } else { data.clone() };
            b = b.output(output).output_data(payload.pack());
        }
    }
    b = b.output(cell(&owner, c.output_type.then(|| ty.clone()), balance - 10_000)).output_data(Bytes::new().pack());
    if c.raw {
        for w in [vec![0xde, 0xad], vec![], vec![0xff; 4097]] {
            b = b.witness(Bytes::from(w).pack());
        }
    }
    let tx = ctx.complete_tx(b.build());
    let whole = ctx.verify_tx(&tx, MAX_CYCLES);
    let kind = if is_type { ScriptGroupType::Type } else { ScriptGroupType::Lock };
    let trace = cost_trace::measure(&ctx, &tx, &selected, kind, MAX_CYCLES);
    assert_eq!(trace.status, "measured", "{:?}", trace.unavailable_reason);
    let [vm] = trace.vms.as_slice() else { panic!("single group VM expected") };
    assert_eq!(vm.program_sha256, sha(elf));
    assert_eq!(vm.vm_version, 2);
    assert_eq!(trace.authoritative_cycles, trace.stepped_cycles);
    let exit = trace.exit_code.unwrap();
    if reference {
        assert_eq!(exit, expected);
    }
    assert_eq!(exit == 0, expected == 0, "exit {exit}, reference {reference}");
    assert_eq!(whole.is_ok(), exit == 0, "{whole:?}");
    let fixture = json!({"fixture_sha256":fixture_hash(&ctx,&tx,&selected,&point),"tx_bytes":tx.data().as_slice().len(),
        "args_sha256":sha(&args),"args_bytes":args.len()});
    let group = json!({"exit":exit,"group_cycles":trace.authoritative_cycles.unwrap(),"transaction_cycles":whole.ok(),
        "stack_bytes":vm.observed_stack_bytes,"touched_bytes":vm.touched_guest_page_bytes,
        "script_hash":hex::encode(selected.calc_script_hash().as_slice())});
    (fixture, group)
}

fn facts(elf: &Bytes) -> Value {
    json!({"vm_version":2,"hash_type":"data2","elf_bytes":elf.len(),"elf_sha256":sha(elf),
        "code_hash":hex::encode(packed::CellOutput::calc_data_hash(elf).as_slice()),
        "code_cell_shannons":(elf.len() as u64+61)*UNIT})
}

#[test]
fn paired_execution() {
    let mut report = json!({});
    let historical: Value =
        serde_json::from_slice(&fs::read(".deps/upstream/migrations/mainnet/2024-10-08-042549.json").unwrap()).unwrap();
    for (name, entry) in PROGRAMS {
        let rust: Bytes = fs::read(format!("target/rust/{name}")).unwrap().into();
        let native: Bytes = fs::read(format!("target/artifacts/{name}.elf")).unwrap().into();
        assert_ne!(rust, native);
        let mut rows = vec![];
        let mut seen = BTreeSet::new();
        for (case, c, exit) in cases(entry) {
            eprintln!("{name}/{case}");
            let (common, upstream) = execute(entry, &c, &rust, exit, true);
            let (other, cellscript) = execute(entry, &c, &native, exit, false);
            assert_eq!(common, other);
            assert!(seen.insert(common["fixture_sha256"].as_str().unwrap().to_owned()));
            rows.push(json!({"case":case,"fixture":common,"rust":upstream,"cellscript":cellscript}));
        }
        let migration = historical["cell_recipes"].as_array().unwrap().iter().find(|r| r["name"] == name).unwrap();
        let sum = include_str!("../.deps/upstream/checksums.txt")
            .lines()
            .find(|s| s.ends_with(&format!("/{name}")))
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap();
        let old = facts(&rust);
        assert_ne!(old["elf_sha256"], sum);
        assert_ne!(format!("0x{}", old["code_hash"].as_str().unwrap()), migration["data_hash"]);
        report[name] = json!({"rust":old,"cellscript":facts(&native),"rows":rows,
            "historical":{"sha256":sum,"migration":migration}});
    }
    let snapshot = serde_json::to_string_pretty(&report).unwrap() + "\n";
    fs::write("target/results.json", &snapshot).unwrap();
    assert_eq!(sha(snapshot.as_bytes()), sha(&fs::read("docs/results.json").unwrap()));
}

// Run the same fixture and deployment choices for each isolated change.
#[test]
fn controls() {
    use camino::Utf8Path;
    use cellscript::{CompilerDiagnostics, OptimizationPass};
    const SOURCE: &str = include_str!("../src/proxy.cell");
    let alternate = SOURCE.replacen(
        "    let bytes = candidate.0;",
        r#"    if ckb::cell_lock_size(proxy) == ARGS + 32 {
        return Hash::from_bytes(ckb::cell_lock_args32(proxy)) == candidate;
    }
    let bytes = candidate.0;"#,
        1,
    );
    assert_ne!(alternate, SOURCE);
    let baseline: Value = serde_json::from_slice(&fs::read("docs/results.json").unwrap()).unwrap();
    let mut controls = json!({});
    for (variant, source) in [("without-inlining", SOURCE), ("exact-32-specialization", alternate.as_str())] {
        let dir = Utf8Path::new("target/controls").join(variant);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("proxy.cell");
        fs::write(&path, source).unwrap();
        for (name, entry) in PROGRAMS {
            if entry == "test_only" || (variant == "exact-32-specialization" && entry == "discover") {
                continue;
            }
            let mut flags = CompilerDiagnostics::default();
            if variant == "without-inlining" {
                flags = flags.without(OptimizationPass::Inlining);
            }
            let meta = cellscript_proxy_locks::compile(name, entry, path.as_str(), &dir, flags);
            let elf = Bytes::from(fs::read(dir.join(format!("{name}.elf"))).unwrap());
            let mut rows = vec![];
            for (index, (case, c, exit)) in cases(entry).into_iter().enumerate() {
                let old = &baseline[name]["rows"][index];
                let (common, group) = execute(entry, &c, &elf, exit, false);
                assert_eq!(common, old["fixture"]);
                assert_eq!(group["exit"], old["cellscript"]["exit"]);
                rows.push(json!({"case":case,"cycles":group["group_cycles"],"stack":group["stack_bytes"]}));
            }
            controls[variant][name] =
                json!({"source_sha256":meta["source_sha256"],"elf_bytes":elf.len(),"elf_sha256":sha(&elf),"rows":rows});
        }
    }
    let snapshot = serde_json::to_string_pretty(&controls).unwrap() + "\n";
    fs::write("target/controls.json", &snapshot).unwrap();
    assert_eq!(sha(snapshot.as_bytes()), sha(&fs::read("docs/controls.json").unwrap()));
}
