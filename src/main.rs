// SPDX-License-Identifier: MIT
use cellscript_proxy_locks::{PROGRAMS, compile};
use serde_json::json;
use std::fs;

fn main() {
    let mut report = json!({});
    for (name, entry) in PROGRAMS {
        eprintln!("Compiling {name}");
        report[name] = compile(name, entry, "src/proxy.cell", camino::Utf8Path::new("target/artifacts"), Default::default());
    }
    let text = serde_json::to_string_pretty(&report).unwrap() + "\n";
    fs::write("target/compiler.json", &text).unwrap();
    print!("{text}");
}
