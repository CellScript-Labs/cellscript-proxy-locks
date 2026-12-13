# CellScript feedback register

## Authoring v16 · Migration evidence

All 8 selected entries retained their ELF and EffectFacts digests. Rebuild the package interface, typed evidence and scheduling sidecars together. See the [pinned comparison and reproduction](research/authoring-v16/README.md). The scheduler now requires instance binding. Preserve the historical compiler pin when replaying earlier evidence.

All findings below concern [1f465296](compiler.rev). Reproduce with
`./scripts/check.sh`. The pinned compiler remains unmodified.

## PX-01 · Medium · Runtime rejection identity

[Cases](docs/results.json) with a missing owner, truncated arguments
or an early time group input should preserve the verdict. All 101 pairs
do. For integrations that decode Rust exit values, 48 of 57 rejected
pairs have a different exit code. For example, time-lock `early`
returns Rust 6 and native Lock 5. A short proxy hash returns Rust 4
and native Lock 5. Keep default Boolean authorization and offer the
[opt-in Failure ABI](https://github.com/CellScript-Labs/CellScript/issues/143)
for clients that require historical error numbers.

## PX-02 · Medium · Stack cost of shared prefix checks

The [time-lock](src/proxy.cell) `matched` fixture uses 5,536 stack bytes
against 992 in Rust. The largest total touched-page footprint falls
substantially even though stack depth rises. [Disabling inlining](docs/controls.json)
saves 336 stack bytes for this entry and adds 104 ELF bytes. A repeated
exact-size fast path adds 688 bytes per Lock. A generic, bounded
non-terminating Script argument prefix comparison and stack-aware
inlining would help. For the owner scan, a mismatching candidate must
allow the next input to be tested. An asserting prefix helper would stop
the scan too soon.

## PX-03 · Medium · W3012 on untyped group views

In time-lock replace `ckb::input_since_at(source::group_input(i))`
with the mechanical recommendation
`ckb::since_to_raw((source::group_input(i)).since)`. The latter reports
`type 'U64' does not support field access`. The migration should retain
the untyped position and source kind. This protocol accepts arbitrary
Cell data, so a typed data schema cannot be inferred. Consider an
explicit indexed raw reader or a quick-fix that distinguishes untyped
and typed input views. The working entry retains the indexed reader.
The partial ordering of the upstream Rust Since comparison is a
separate protocol decision, documented in [verification](docs/VERIFICATION.md).

## PX-04 · Low · External-only transaction boundary

At [c4a998a8](research/admission/compiler.rev) run
`./research/admission/replay.sh /path/to/CellScript /path/to/ckb-sdk-rust`.
Both modes reconstruct native and mixed transactions, including a
seven-input spend with one witness. For the two fully external controls
they require at least one CellScript artifact, although those exact
transactions commit on CKB. Consider a transport-only transaction
round trip with explicit zero coverage. Keep the existing admission
requirement whenever a verified CellScript target is claimed.
See [the checked roles](research/admission/evidence.json).

## PX-05 · High · Host-dependent Rust reference artifacts

The [Ubuntu replay](https://github.com/CellScript-Labs/cellscript-proxy-locks/actions/runs/49033047543)
at `049bae1` produced a different frozen report digest. The CellScript
inventory passed. Building the original code with two C compilers
changed all eight ELF identities and seven executable sections.
This is a reproducibility issue in the reference harness. The pinned
[guest toolchain and individual digests](docs/VERIFICATION.md#reproducing-the-reference-build)
fix the inputs to the comparison. Every old fixture, Rust exit and
CellScript result was retained. A code hash change required new signed
receipts for both compiler pins. Keep deployment results and binary
identities together when moving a differential suite to another host.

## 0.40 deployment identity · High for deployed clients · b52e7e278

Run [the signed comparison](research/current/) against the previous admission study. Rebuilding the same source changes the identity of 7 programs. Keep the old dependencies available to spend existing Cells. A fresh deployment needs its own builders and signatures. Each assurance mode rebuilt 4 signed transactions exactly. The 7 ELF files shrank in total by 432 bytes. The measured effects, proof counts and admission outcomes agree. No in-place migration is claimed.

## Frozen source and SDK replay at 48f9aa41b

The [dual-mode replay](research/dual-sdk/) fixes each package to
the same source closure as the signed artifact. A lock for the earlier
source failed with E2610. Regenerating the dependency-free locks once
and verifying the resulting ELF and metadata in both modes allows
reproduction without changing the earlier evidence.

## Boolean joins and deployment identity at 96c563732

A shared return slot reduced the time Lock by 64 bytes while preserving
the proof and effect digests. The [fresh run](research/tail-return/)
checks the new identity on an integration node, then reproduces both
native and mixed transactions in Developer and Architect mode. Reusing
the earlier receipt would bind a different program.
