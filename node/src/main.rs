// SPDX-License-Identifier: MIT
//! Isolated local CKB transactions. Shared signing and node helpers adapted
//! from the MIT CellScript iCKB research harness, see NOTICE.md.
use anyhow::{Context, Result, bail, ensure};
use cellscript_tools::ckb_devnet::*;
use ckb_types::{bytes::Bytes, packed, prelude::*};
use secp256k1::{Message, Secp256k1, SecretKey};
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command, thread, time::Duration};

fn user() -> Result<(SecretKey, Value)> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes)?;
    let key = SecretKey::from_byte_array(&bytes)?;
    let pk = key.public_key(&Secp256k1::new()).serialize();
    let lock = json!({"code_hash":SECP,"hash_type":"data","args":hex0x(&ckb_hash(&pk)[..20])});
    Ok((key, lock))
}

fn witness(signature: &[u8]) -> Vec<u8> {
    packed::WitnessArgs::new_builder().lock(Some(Bytes::copy_from_slice(signature)).pack()).build().as_slice().to_vec()
}

// Each signed transaction has one secp input in its group and no extra witnesses.
fn sign(tx: &mut Value, index: usize, key: &SecretKey) -> Result<()> {
    let rpc: ckb_jsonrpc_types::Transaction = serde_json::from_value(tx.clone())?;
    ensure!(!rpc.inputs.is_empty() && rpc.witnesses.len() == 1 && index == 0);
    let packed: packed::Transaction = rpc.into();
    let empty = witness(&[0; 65]);
    let mut preimage = packed.calc_tx_hash().as_slice().to_vec();
    preimage.extend((empty.len() as u64).to_le_bytes());
    preimage.extend(empty);
    let message = Message::from_digest(ckb_hash(&preimage));
    let (id, bytes) = Secp256k1::new().sign_ecdsa_recoverable(&message, key).serialize_compact();
    let mut sig = bytes.to_vec();
    sig.push(i32::from(id) as u8);
    tx["witnesses"][index] = json!(hex0x(&witness(&sig)));
    Ok(())
}

fn output(capacity: u64, lock: &Value) -> Value {
    json!({"capacity":format!("0x{capacity:x}"), "lock":lock,"type":null})
}

fn input(tx: &Value, index: u64) -> Value {
    json!({"tx_hash":tx["tx_hash"],"index":index})
}

fn build(inputs: &[Value], outputs: Vec<Value>, deps: Vec<Value>) -> Result<Value> {
    let data = vec!["0x".into(); outputs.len()];
    transaction(inputs, outputs, data, deps, vec!["0x".into(); inputs.len()], vec![])
}

fn commit(net: &CkbDevnet, tx: &Value, label: &str) -> Result<Value> {
    let dry = net.dry_run(tx).with_context(|| format!("dry run {label}"))?;
    ensure!(dry["cycles"].is_string(), "missing cycles {dry}");
    net.wait_tx_pool_tip(label)?;
    let hash = net.rpc("send_transaction", vec![tx.clone()]).with_context(|| format!("submit {label}"))?;
    let rpc: ckb_jsonrpc_types::Transaction = serde_json::from_value(tx.clone())?;
    let packed: packed::Transaction = rpc.into();
    ensure!(hash == hex0x(packed.calc_tx_hash().as_slice()), "transaction hash mismatch");
    for _ in 0..80 {
        let status = net.rpc("get_transaction", vec![hash.clone()])?;
        let state = &status["tx_status"];
        ensure!(state["status"] != "rejected", "{label}: {state}");
        if state["status"] == "committed" {
            net.wait_tx_pool_tip(label)?;
            ensure!(status["transaction"]["witnesses"] == tx["witnesses"], "committed witnesses differ");
            let hash = hash.as_str().context("transaction hash")?;
            for (i, expected) in tx["outputs"].as_array().context("outputs")?.iter().enumerate() {
                let live = net.wait_live_cell(hash, i as u64)?;
                ensure!(live["cell"]["output"] == *expected);
                ensure!(live["cell"]["data"]["content"] == tx["outputs_data"][i]);
            }
            for inp in tx["inputs"].as_array().context("inputs")? {
                let prev = net.rpc("get_live_cell", vec![inp["previous_output"].clone(), json!(false)])?;
                ensure!(prev["status"] != "live");
            }
            eprintln!("{label}: {hash} {}", dry["cycles"]);
            let block = net.get_block(state["block_hash"].as_str().context("block hash")?)?;
            let txs = block["transactions"].as_array().context("transactions")?;
            ensure!(txs.len() == 2 && txs[1]["hash"] == hash);
            return Ok(json!({"tx_hash":hash, "status":state, "cycles":dry["cycles"], "tx":tx,
                "header":block["header"],"cellbase":txs[0]}));
        }
        net.rpc("generate_block", vec![])?;
        thread::sleep(Duration::from_millis(60));
    }
    bail!("{label} did not commit")
}

const SECP: &str = "0x709f3fda12f561cfacf92273c57a98fede188a3f1a59b1f888d113f9cce08649";
#[path = "../../research/admission/programs.rs"]
mod programs;
use programs::{MODES, PROGRAMS};

const STAKE: u64 = 300 * SHANNONS;
const BUDGET: u64 = 6 * STAKE + SHANNONS;
const DATA: &[u8] = b"proxy record";

fn binaries(root: &Path, research: bool) -> Result<Vec<Vec<u8>>> {
    let mut code = vec![];
    let frozen: Value = serde_json::from_slice(&fs::read(root.join("docs/results.json"))?)?;
    let candidate = if research {
        Some(serde_json::from_slice::<Value>(&fs::read(root.join("target/admission-review/compiled.json"))?)?)
    } else {
        None
    };
    for dir in ["rust", if research { "admission-review" } else { "artifacts" }] {
        for (name, _) in PROGRAMS {
            let suffix = if dir == "rust" { "" } else { ".elf" };
            let bytes = fs::read(root.join(format!("target/{dir}/{name}{suffix}")))?;
            let digest = sha256_hex(&bytes);
            match dir {
                "admission-review" => ensure!(candidate.as_ref().unwrap()[name]["elf_sha256"] == digest),
                _ => ensure!(frozen[name][if dir == "rust" { "rust" } else { "cellscript" }]["elf_sha256"] == digest[2..]),
            }
            code.push(bytes);
        }
    }
    Ok(code)
}

fn deploy(net: &mut CkbDevnet, base: &str, code: &[Vec<u8>], wallet: &Value) -> Result<Value> {
    let always = always_success_lock("0x");
    let caps: Vec<_> = code.iter().map(|v| (v.len() as u64 + 100) * SHANNONS).collect();
    let need = caps.iter().sum::<u64>() + 3 * (BUDGET + STAKE);
    let funding = net.collect_spendable(need + 1000 * SHANNONS)?;
    let mut outputs: Vec<_> = caps.iter().map(|cap| output(*cap, &always)).collect();
    for _ in MODES {
        outputs.push(output(BUDGET, wallet));
        outputs.push(output(STAKE, wallet));
    }
    outputs.push(output(funding["total_capacity"].as_u64().context("funding")? - need - SHANNONS, &always));
    let mut tx = build(funding_cells(&funding), outputs, vec![always_success_dep(base)])?;
    for (i, bytes) in code.iter().enumerate() {
        tx["outputs_data"][i] = json!(hex0x(bytes));
    }
    commit(net, &tx, "deploy both program sets and fund three trials")
}

fn identity(raw: &Value) -> Result<Vec<u8>> {
    let script: packed::Script = serde_json::from_value::<ckb_jsonrpc_types::Script>(raw.clone())?.into();
    Ok(script.calc_script_hash().as_slice().to_vec())
}
struct Trial<'a> {
    deploy: &'a Value,
    groups: &'a str,
    slot: usize,
    programs: [usize; 7],
    hashes: &'a [String],
}
impl Trial<'_> {
    fn script(&self, program: usize, args: &[u8]) -> Value {
        json!({"code_hash":self.hashes[self.programs[program]],"hash_type":"data2","args":hex0x(args)})
    }
    fn discovery(&self, tag: u8) -> Value {
        let mut args = ckb_hash(DATA).to_vec();
        args.push(tag);
        self.script(6, &args)
    }
    fn wallet(&self) -> &Value {
        &self.deploy["tx"]["outputs"][self.slot]["lock"]
    }
    fn deps(&self, setup: bool) -> Result<Vec<Value>> {
        let mut deps = vec![json!({"dep_type":"dep_group","out_point":out_point(self.groups,0)})];
        for index in &self.programs[if setup { 6 } else { 0 }..] {
            deps.push(
                json!({"dep_type":"code","out_point":out_point(committed_transaction_hash(self.deploy)?,*index as u64)}),
            );
        }
        Ok(deps)
    }
    fn create(&self) -> Result<Value> {
        let owner = identity(self.wallet())?;
        let input_type = self.discovery(1);
        let burnt = identity(&input_type)?;
        let output = identity(&self.discovery(2))?;
        let point: packed::OutPoint = serde_json::from_value::<ckb_jsonrpc_types::OutPoint>(out_point(
            committed_transaction_hash(self.deploy)?,
            (self.slot + 1) as u64,
        ))?
        .into();
        let threshold = [owner.clone(), 4_u64.to_le_bytes().to_vec()].concat();
        let args = [owner, burnt.clone(), output, burnt, point.as_slice().to_vec(), threshold];
        let mut outputs: Vec<_> =
            args.iter().enumerate().map(|(i, bytes)| crate::output(STAKE, &self.script(i, bytes))).collect();
        outputs[0]["type"] = input_type;
        let mut tx = build(&[input(self.deploy, self.slot as u64)], outputs, self.deps(true)?)?;
        tx["outputs_data"][0] = json!(hex0x(DATA));
        Ok(tx)
    }
    fn spend(&self, created: &Value) -> Result<Value> {
        let mut inputs = vec![input(self.deploy, (self.slot + 1) as u64)];
        inputs.extend((0..6).map(|index| input(created, index)));
        let mut out = output(6 * STAKE - SHANNONS, self.wallet());
        out["type"] = self.discovery(2);
        let mut tx = transaction(
            &inputs,
            vec![out, output(STAKE, self.wallet())],
            vec![hex0x(DATA), "0x".into()],
            self.deps(false)?,
            vec!["0x".into()],
            vec![],
        )?;
        tx["inputs"][6]["since"] = json!("0x4");
        Ok(tx)
    }
    fn controls(&self, unsigned: &Value) -> Vec<(&'static str, Value, &'static str, &str, i8)> {
        let mut early = unsigned.clone();
        early["inputs"][6]["since"] = json!("0x3");
        let mut retained = unsigned.clone();
        retained["outputs"][1]["type"] = self.discovery(1);
        retained["outputs_data"][1] = json!(hex0x(DATA));
        let mut absent = unsigned.clone();
        absent["outputs"][0]["type"] = Value::Null;
        let mut wrong = unsigned.clone();
        wrong["outputs_data"][0] = json!("0x11");
        let code = |i: usize| self.hashes[self.programs[i]].as_str();
        let failed = |i: usize| if self.programs[i] < 7 { 6 } else { 5 };
        vec![
            ("missing signature", unsigned.clone(), "Inputs[0].Lock", SECP, -2),
            ("early", early, "Inputs[6].Lock", code(5), failed(5)),
            ("retained type", retained, "Inputs[4].Lock", code(3), failed(3)),
            ("missing output type", absent, "Inputs[3].Lock", code(2), failed(2)),
            ("changed data", wrong, "Outputs[0].Type", code(6), 6),
        ]
    }
}

fn run(net: &mut CkbDevnet, genesis: &Value, code: &[Vec<u8>]) -> Result<Value> {
    let base = &genesis["transactions"][0];
    let cellbase = base["hash"].as_str().context("cellbase")?;
    let groups = genesis["transactions"][1]["hash"].as_str().context("dep group")?;
    ensure!(ckb_hash_hex(&decode_hex(base["outputs_data"][1].as_str().context("secp")?)?) == SECP);
    let (key, wallet) = user()?;
    let mut deployment = deploy(net, cellbase, code, &wallet)?;
    let hashes: Vec<_> = code.iter().map(|v| ckb_hash_hex(v)).collect();
    let mut rows = json!({});
    for (offset, (name, programs)) in MODES.into_iter().enumerate() {
        let t = Trial { deploy: &deployment, groups, slot: 14 + 2 * offset, programs, hashes: &hashes };
        let mut before = t.create()?;
        sign(&mut before, 0, &key)?;
        let created = commit(net, &before, &format!("{name} creation"))?;
        let mut tx = t.spend(&created)?;
        let mut denied = vec![];
        for (label, mut bad, source, hash, code) in t.controls(&tx) {
            if code != -2 {
                sign(&mut bad, 0, &key)?;
            }
            let mut rejection = net.dry_run_rejects(&bad, label, Some(source), Some(hash), Some(code.into()))?;
            rejection["tx"] = bad;
            denied.push(rejection);
        }
        sign(&mut tx, 0, &key)?;
        let spent = commit(net, &tx, &format!("{name} spend"))?;
        rows[name] = json!({"creation":created,"spend":spent,"rejections":denied});
    }
    for (i, elf) in code.iter().enumerate() {
        deployment["tx"]["outputs_data"][i] = json!({"sha256":sha256_hex(elf)});
    }
    Ok(json!({"deployment":deployment,"genesis_cellbase":cellbase,"genesis_dep_groups":groups,"trials":rows}))
}
fn main() -> Result<()> {
    let repo = Path::new(".deps/ckb").canonicalize()?;
    let binary = Path::new(&std::env::var("CKB_BIN")?).canonicalize()?;
    let version = String::from_utf8(Command::new(&binary).arg("--version").output()?.stdout)?;
    let pin = include_str!("../ckb.rev").trim();
    ensure!(version.starts_with(&format!("ckb 0.207.0 ({} ", &pin[..7])), "wrong version");
    let dir = fs::canonicalize(std::env::var("RUN_DIR")?)?;
    let research = match std::env::args().nth(1).as_deref() {
        None => false,
        Some("--admission") => true,
        _ => bail!("unknown deployment"),
    };
    let code = binaries(Path::new("."), research)?;
    let mut net = CkbDevnet::new(repo, binary.clone(), dir.clone())?;
    net.start()?;
    let genesis = net.get_block_by_number(0)?;
    let info = net.rpc("get_blockchain_info", vec![])?;
    ensure!(info["chain"] == "ckb_integration_test");
    let network = json!({"chain_id":info["chain"],"genesis_hash":genesis["header"]["hash"]});
    let run = run(&mut net, &genesis, &code)?;
    let report = json!({"ckb":version.trim(),"revision":pin,"binary_sha256":sha256_hex(&fs::read(binary)?),"network":network,"run":run});
    fs::write(dir.join("signed.json"), serde_json::to_string_pretty(&report)? + "\n")?;
    Ok(())
}

#[cfg(test)]
mod receipts;
