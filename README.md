# CKB Proxy Locks in CellScript

[Earlier signed replay on 0.40](research/checked-v17/) covers 8 entries and 93 proof records in each admission mode. Both modes passed 31 generated SDK tests. The report identifies the programs exercised on a fresh local chain.

**[0.40 deployment replay](research/admission/)** · Each assurance mode rebuilt four signed transactions exactly. The archived deployment used 24,056 bytes for seven ELFs.

An independent [Grand Translation](NOTICE.md) implementation of
[ckb-devrel/ckb-proxy-locks at 38b7e1d](https://github.com/ckb-devrel/ckb-proxy-locks/tree/38b7e1df19828f2203c01b30340be26691b70d7a)
by Hanssen0, xcshuan, ashuralyk, Hanssen and fgh. Upstream has no
repository-level license file at that revision. New code is [MIT](LICENSE).

**Research status.** The original test passes with both implementations.
All 101 local CKB-VM pairs agree on the numeric exit. Named errors
restore the original codes for 48 previously mismatched rejections. Production use and mainnet deployment
require separate review and authorization.

## Maintainer Invitation

We invite the original authors and maintainers to claim this independent
implementation, contribute or take over long-term maintenance. We would be
happy to arrange maintainer access, hand over responsibilities and, by
mutual agreement, transfer the repository with its full history to your
preferred GitHub organisation. We can continue supporting the project
through CellScript compiler and developer tool improvements. Until agreed,
this work implies no upstream endorsement or affiliation.

## Script contracts

[One module](src/proxy.cell) compiles to eight independently selected programs.
All argument layouts accept trailing bytes. The Locks check the complete
Script hash, including its arguments, wherever a Script hash is required.

| Program | Required prefix and effect |
| --- | --- |
| lock-proxy-lock | An input carries the specified 32-byte Lock hash. |
| input-type-proxy-lock | An input carries the specified 32-byte Type hash. |
| output-type-proxy-lock | An output carries the specified 32-byte Type hash. |
| type-burn-lock | The specified Type is present on inputs and absent on outputs. |
| single-use-lock | An input consumes the exact 36-byte OutPoint, including the little-endian index. |
| time-lock | A matching input Lock and a little-endian 8-byte Since threshold after the 32-byte hash. Each group input must pass the upstream partial-order check. |
| easy-to-discover-type | Every group output has the 32-byte data hash. Destruction still requires the prefix. |
| always-success | Unconditional fixture utility. Never use this to protect assets. |

No entry reads witnesses. Another Lock can define its own signatures,
positions and encoding. An upstream proxy that names an existing owner
still needs that exact owner on the correct side of the transaction.
Installing a new binary changes the code hash. Existing Cells continue
to require their original code and arguments. Read the
[scope and measurement report](docs/VERIFICATION.md) before use,
especially the time comparison and deployment boundaries.

## Reproduce on Linux

Use Linux x86-64 with Git, Bash, GNU coreutils, make, tar, curl, xz, Clang, LLVM and a Rust host
build environment. The following checks pinned revisions, builds Rust
and CellScript, runs both upstream test slots, verifies the compiler
evidence and checks the frozen fixture and optimization reports.

```sh
rustup toolchain install 1.97.1 --profile minimal --component rustfmt,clippy --target riscv64imac-unknown-none-elf
./scripts/check.sh
CARGO_BUILD_JOBS=4 CARGO_PROFILE_DEV_DEBUG=0 cargo clippy --locked --all-targets -- -D warnings
```

The upstream guest build uses [Zig 0.14.1](scripts/zig.sh) for the C
compiler and archiver. The script checks the downloaded archive and
[all eight ELF digests](docs/reference.sha256) before running VM tests.

Dependency checkouts live under `.deps/`. Generated artifacts and
measurements go to `target/`. Changes to the reviewed [results](docs/results.json),
[controls](docs/controls.json) or [compiler inventory](docs/compiler.json)
fail verification. See the [feedback register](CELLSCRIPT_FEEDBACK.md)
for limits and proposed follow-ups.

## Signed transactions and composition

A disposable local CKB chain committed three signed creations and three
signed spends and rejected 15 dry-run controls. The mixed spend combines
three Rust Locks with three CellScript Locks and two CellScript Type groups
under one secp256k1 signature. Both assurance modes reconstructed the
complete signed bytes of all four native and mixed transactions. See the
[signed measurements](docs/SIGNED.md) and [admission procedure](research/admission/README.md).
Run `./research/admission/replay.sh` with Node.js 22.18.0.

The [earlier deployment](research/current/) uses a separate checkout with its original compiler and signed transactions.
