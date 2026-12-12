#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/.."
unset CARGO_TARGET_DIR
export RUSTUP_TOOLCHAIN=1.97.1
mkdir -p target/{upstream-host,rust}
stage=$(mktemp -d "$PWD/target/upstream.XXXXXXXX")
trap 'rm -r -- "$stage"' EXIT
git -C .deps/upstream archive "$(cat upstream.rev)" | tar -xf - -C "$stage"
ln -s "$PWD/target/upstream-host" "$stage/target"
# Preserve the upstream debug cfg on modern rustc and stabilize panic paths.
flags="--cfg debug_assertions -Aexplicit_builtin_cfgs_in_flags"
flags+=" --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}/registry/src=/cargo"
flags+=" --remap-path-prefix=$stage=/proxy"
make -C "$stage" build CUSTOM_RUSTFLAGS="$flags" CARGO_ARGS=--locked CLANG=clang
cp "$stage"/build/release/* target/rust/
mkdir -p "$stage/build/debug"
for program in "$stage"/build/release/*; do
    name=$(basename "$program")
    cp "target/artifacts/$name.elf" "$stage/build/debug/$name"
done
for slot in release debug; do
  log="$PWD/target/upstream-$slot.log"
  MODE="$slot" TOP="$stage/" cargo test --locked --manifest-path "$stage/Cargo.toml" -p tests --lib -- --test-threads=1 | tee "$log"
  grep -Fq 'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out' "$log"
  grep '^test tests::' "$log" | LC_ALL=C sort > "target/upstream-$slot.txt"
  cmp docs/upstream.txt "target/upstream-$slot.txt"
done
