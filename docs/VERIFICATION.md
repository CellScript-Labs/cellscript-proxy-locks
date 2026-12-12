# Evidence for the pinned pair

[Source and license boundaries](../NOTICE.md) · [code](../src/proxy.cell) ·
[fixtures](../tests/pair.rs) · [raw measurements](results.json)

## Reference and acceptance boundary

The Rust side uses the unmodified upstream archive, its Cargo.lock,
`riscv64imac-unknown-none-elf`, Rust 1.97.1 and the upstream release
Makefile. The original `--cfg debug_assertions` requires
`-Aexplicit_builtin_cfgs_in_flags` with this rustc. Registry and build
paths are remapped for reproducible panic strings. The archive stages
both Loader slots so [the upstream time-lock test](upstream.txt) runs
unchanged twice. That test covers a missing owner, an early group input
and a mature one. Other upstream test files do not add executable tests.

All eight rebuilt SHA-256 values differ from the upstream checksums,
and each code hash differs from the archived mainnet deployment.
The pinned repository contains deployment recipes and the checksum
list but no matching binary payloads. The harness records and compares
both sets of identifiers. The local VM runs compare new Data2 installations
of the source rebuilds with the CellScript artifacts. They establish
neither mainnet identity nor compatibility with an existing code Cell.

[Compiler evidence](compiler.json) records 130 strict runtime records
across seven conditional programs. The testing utility contributes zero.
All eight checked bundles have zero strict findings. Independent binding,
structure, lowering, typed semantics and EffectFacts checks are compiler
evidence. These checks do not establish protocol equivalence.

## Differential results

One deterministic CKB testtool 1.1.1 context per execution, VM version 2,
ckb-vm 0.24.14, 100 million cycle ceiling. A separate group replay must
match both the exit and the verifier's cycle total under instruction
stepping. Each pair hashes the packed transaction, resolved input Cells
and data after normalizing only the selected code dependency and Script
identity. Script arguments, input ordering, Since fields, witnesses and
other scripts are preserved. Whole-transaction success is checked too.
The following columns use **Rust rebuild / CellScript**. Cycles are
sums over the listed group fixtures, including rejections. Stack means
the maximum observed stack-pointer descent in bytes.

| Program | Pairs | Accepted | Different exits | Cycles | ELF bytes | Stack |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| always-success | 2 | 2 | 0 | 1,284 / 1,252 | 1,272 / 656 | 0 / 16 |
| easy-to-discover-type | 12 | 5 | 0 | 219,737 / 84,027 | 25,640 / 3,784 | 1,008 / 3,056 |
| input-type-proxy-lock | 12 | 5 | 7 | 218,055 / 94,571 | 25,632 / 3,264 | 1,008 / 5,136 |
| lock-proxy-lock | 11 | 5 | 6 | 207,765 / 99,728 | 25,576 / 2,992 | 976 / 5,120 |
| output-type-proxy-lock | 12 | 5 | 7 | 210,825 / 83,301 | 25,632 / 3,264 | 1,008 / 5,136 |
| single-use-lock | 12 | 5 | 7 | 239,385 / 128,209 | 26,112 / 3,512 | 992 / 3,952 |
| time-lock | 28 | 13 | 13 | 534,657 / 380,780 | 26,440 / 4,496 | 992 / 5,536 |
| type-burn-lock | 12 | 4 | 8 | 243,485 / 109,970 | 26,104 / 3,608 | 960 / 5,152 |

All 101 verdicts agree. This sample totals 1,875,193 / 981,838 group
cycles. All eight ELFs together use 182,408 / 25,576 bytes. With one
untyped code Cell per ELF and a 20-byte Lock argument, minimum occupied
capacity is 182,896 / 26,064 CKB. Actual deployments may reserve more.
Maximum unique guest-page footprint is 573,440 / 16,384 bytes.
This VM observer counts guest pages touched during execution. Host RSS,
heap allocations and stack depth measure different quantities.

The single 159-line CellScript module shares scans and prefix comparison
between entries. Upstream `contracts/*/src/*.rs` totals 606 physical
lines, including Rust entry and error plumbing. These counts include
comments and blanks and exclude harnesses, libraries and generated code.
They measure source footprint only.

## Boundary cases and controls

The matrix checks missing or misplaced owners, prefix corruption, short
arguments, ignored suffixes through 4,097 bytes, absent Types, destruction,
a mismatch in the second discovery output, both ends of the packed index,
multiple time group inputs and rational epoch comparisons. Each program
also runs with a nonstandard witness, an empty placeholder and an extra
4,097-byte payload. No proxy reads these slots. Authorization may still
depend on an external Lock that does read them.

The time predicate mirrors [ckb-std 0.15.3 Since](https://docs.rs/ckb-std/0.15.3/src/ckb_std/since.rs.html).
It rejects an earlier value only where the two values are comparable.
Different metrics or absolute/relative domains are unordered. With a
matching owner, the original and translated *script groups* accept the
two unordered fixtures. Clients should check domains explicitly. A policy
requiring equal domains would change the reference semantics. These tests
do not assert node-level maturity of synthetic Since values. Timestamp
conversion overflow is guarded in the translation. Malformed encodings and
every arithmetic boundary have not been exhaustively covered.

[Controlled variants](controls.json) rerun the same normalized fixtures.
Disabling inlining for time-lock changes 4,496 bytes to 4,600 and 380,780
cycles to 382,277, while reducing observed stack from 5,536 to 5,200 bytes.
The other six conditional entries show unchanged totals. Adding an exact
32-byte fast path costs 688 bytes per authorization Lock. It helps the
three Type-based scans, while adding overhead to the other three Locks.
The shared prefix comparison avoids that branch and accepts extended
layouts. These results characterize the selected fixtures and compiler
pin. They are not traffic-weighted averages or a general zero-cost claim.
