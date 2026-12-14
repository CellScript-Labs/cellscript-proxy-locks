#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
lab=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$lab/../.." && pwd)
: "${CELLC:?use the absolute path to cellc built at compiler.rev}"
[[ "$CELLC" = /* && -x "$CELLC" ]]
case "${1:-}" in
  '') (cd "$lab" && sha256sum --check receipts.sha256) ;;
  --fresh) : "${CKB_BIN:?supply the absolute path to the local node built at node/ckb.rev}"
    [[ "$CKB_BIN" = /* && -x "$CKB_BIN" ]] ;;
  *) echo 'usage: replay.sh [--fresh]' >&2; exit 2 ;;
esac
mkdir -p "$repo/target"
stage=$(mktemp -d "$repo/target/checked-v17.XXXXXXXX")
trap 'rm -r -- "$stage"' EXIT
git -C "$repo" archive "$(cat "$lab/source.rev")" | tar -x -C "$stage"
cd "$stage"
"$repo/scripts/study-deps.sh" "$repo"
test "$(git -C .deps/cellscript rev-parse HEAD)" = "$(cat compiler.rev)"
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$repo/target/checked-v17-cargo"}
export ARTIFACT_DIR="$stage/target/compiled"
mkdir -p target
args=()
mkdir "$stage/application"
git -C "$repo" archive "$(cat "$lab/translation.rev")" | tar -xf - -C "$stage/application"
node "$lab/check.mjs" "$CELLC" "$stage/application" "$ARTIFACT_DIR"
cp "$lab/entries.json" target/verified-entries.json
mkdir -p target/{admission-review,reference,rust}
cp "${REFERENCE_DIR:-$repo/target}/rust/lock-proxy-lock" "target/rust/lock-proxy-lock"
cp "${REFERENCE_DIR:-$repo/target}/rust/input-type-proxy-lock" "target/rust/input-type-proxy-lock"
cp "${REFERENCE_DIR:-$repo/target}/rust/output-type-proxy-lock" "target/rust/output-type-proxy-lock"
cp "${REFERENCE_DIR:-$repo/target}/rust/type-burn-lock" "target/rust/type-burn-lock"
cp "${REFERENCE_DIR:-$repo/target}/rust/single-use-lock" "target/rust/single-use-lock"
cp "${REFERENCE_DIR:-$repo/target}/rust/time-lock" "target/rust/time-lock"
cp "${REFERENCE_DIR:-$repo/target}/rust/easy-to-discover-type" "target/rust/easy-to-discover-type"
cp "$ARTIFACT_DIR/src_proxy.cell-lock_proxy.elf" "target/admission-review/lock-proxy-lock.elf"
cp "$ARTIFACT_DIR/src_proxy.cell-input_type_proxy.elf" "target/admission-review/input-type-proxy-lock.elf"
cp "$ARTIFACT_DIR/src_proxy.cell-output_type_proxy.elf" "target/admission-review/output-type-proxy-lock.elf"
cp "$ARTIFACT_DIR/src_proxy.cell-type_burn.elf" "target/admission-review/type-burn-lock.elf"
cp "$ARTIFACT_DIR/src_proxy.cell-single_use.elf" "target/admission-review/single-use-lock.elf"
cp "$ARTIFACT_DIR/src_proxy.cell-time_lock.elf" "target/admission-review/time-lock.elf"
cp "$ARTIFACT_DIR/src_proxy.cell-discover.elf" "target/admission-review/easy-to-discover-type.elf"
node --input-type=module <<'JS'
import {readFileSync, writeFileSync} from 'node:fs';
const entries = JSON.parse(readFileSync('target/verified-entries.json'));
const declared = {};
declared['lock-proxy-lock'] = {elf_sha256: '0x' + entries.find(r => r.entry === 'src_proxy.cell-lock_proxy').elf};
declared['input-type-proxy-lock'] = {elf_sha256: '0x' + entries.find(r => r.entry === 'src_proxy.cell-input_type_proxy').elf};
declared['output-type-proxy-lock'] = {elf_sha256: '0x' + entries.find(r => r.entry === 'src_proxy.cell-output_type_proxy').elf};
declared['type-burn-lock'] = {elf_sha256: '0x' + entries.find(r => r.entry === 'src_proxy.cell-type_burn').elf};
declared['single-use-lock'] = {elf_sha256: '0x' + entries.find(r => r.entry === 'src_proxy.cell-single_use').elf};
declared['time-lock'] = {elf_sha256: '0x' + entries.find(r => r.entry === 'src_proxy.cell-time_lock').elf};
declared['easy-to-discover-type'] = {elf_sha256: '0x' + entries.find(r => r.entry === 'src_proxy.cell-discover').elf};
writeFileSync('target/admission-review/compiled.json', JSON.stringify(declared));
JS
export PROXY_RESEARCH=1
args=(--admission)
sha256sum --check "$lab/programs.sha256"
if [[ ${1:-} == --fresh ]]; then
  test "$(git -C .deps/ckb rev-parse HEAD)" = "$(cat node/ckb.rev)"
  RUN_DIR=$(mktemp -d "$repo/target/v17-receipts.XXXXXXXX")
  export RUN_DIR
  printf 'Disposable private chain and receipts in %s\n' "$RUN_DIR"
  cargo run --locked --manifest-path node/Cargo.toml -- "${args[@]}"
else
  export RUN_DIR="$stage/receipts"
  mkdir "$RUN_DIR"
  cp "$lab/receipts/"*.json "$RUN_DIR/"
fi
CHECK_FRESH_NODE="${1:-}" node --input-type=module <<'JS'
import {strict as assert} from 'node:assert';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
const read = p => readFileSync(p, 'utf8');
for (const file of ['signed.json']) {
  const report = JSON.parse(read(process.env.RUN_DIR + '/' + file));
  assert.equal(report.revision, read('node/ckb.rev').trim());
  const sha = process.env.CHECK_FRESH_NODE
    ? createHash('sha256').update(readFileSync(process.env.CKB_BIN)).digest('hex')
    : '4920513cd602d55393c860a20502a1b20b472a8d5b81d06f63579933585c21bb';
  assert.equal(report.binary_sha256, '0x' + sha);
}
JS
cargo test --locked --manifest-path node/Cargo.toml receipts::replay_saved_chain -- --exact | tee replay.log
grep -Fq 'test result: ok. 1 passed; 0 failed;' replay.log
