# Signed deployment after sharing Boolean returns

[Compiler 96c563732](compiler.rev) reduced the time Lock from 4,376 to
4,312 ELF bytes. The other seven [entry records](entries.json) have
the same program hashes as the [v16 baseline](../authoring-v16/entries.json).
The complete ProofPlan and EffectFacts digests are unchanged throughout.

The replacement requires its own deployment identity and signatures.
The [fresh local run](signed.json) includes deployment and three pairs
of creation and spending. All seven transactions committed on CKB
0.207.0. The Rust, translated and mixed trials each preserve five
rejection controls. [Both SDK modes](evidence.json) reconstruct the
four signed transactions with translated groups. Both decline native
admission for the two Rust-only transactions.

## Reproduce

Use the prerequisites of the [signed study](../authoring-v16/signed/)
and [SDK replay](../dual-sdk/). Set `CELLC` to the absolute path built
from [compiler.rev](compiler.rev). Set `REFERENCE_DIR` to the directory
containing the pinned `rust/` binaries if it differs from `target/`.

```sh
research/tail-return/node.sh
research/tail-return/replay.sh /path/to/CellScript /path/to/ckb-sdk-rust
CKB_BIN=/path/to/pinned/ckb research/tail-return/node.sh --fresh
```

The first command independently rechecks the signed node record. The
second compares the compiled-source and independent SDK reports with
the archive. The last starts a new private integration chain and
keeps its new identities and signatures in a disposable directory.
