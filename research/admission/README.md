# Recipe and ProtocolBundle admission

The [evidence](evidence.json) binds the [signed archive](../../docs/signed.json)
to [compiler e98a6b3c](compiler.rev), [SDK 1fbf3d4c](sdk.rev), the
[frozen package](package/Cell.lock) and [the original source](../../src/proxy.cell).
The two assurance modes compile each of seven entries independently.
For every entry the executable bytes must agree. The ordinary Developer
path checks compiled source. The Architect path checks ELF, metadata,
lowering record and source map with the independent checker. Both use
the matching generated TypeScript builder manifests.

## Deployment and replay

The six Locks and discovery Type total 24,056 bytes. The admission
runner requires each ELF to match the [default build](../../compiler.rev)
and the signed deployment. All 93 runtime records have zero strict issues.
The [historical archive](signed.json) belongs to the prior deployment.

Each Recipe binds the actual input and output positions. Every selected
group has a named child entry referring to its parent transaction's
slot. The Lock on input 1 and the Type on that same input share a
physical Cell without exclusive ownership claims. Two Type instances
use the same binary and distinct arguments. The external secp256k1
signature occupies the only witness. The generated Lock SDKs expose
Lock metadata and no actions. Discovery exposes one action.

| Transaction | Checked targets in each mode | Outcome |
| --- | ---: | --- |
| Rust creation and spend | 0 | Node committed. Both modes reject an empty artifact list. |
| CellScript creation | 1 Type | Full signed bytes reproduced |
| CellScript spend | 6 Locks and 2 Types | Full signed bytes reproduced |
| Mixed creation | 1 Type | Full signed bytes reproduced |
| Mixed spend | 3 Locks and 2 Types | Full signed bytes reproduced |

Both materializers reproduce exact packed Molecule transactions. Each
checked group, role, position, fee, network and hash must agree. The
wallet and three Rust Locks in the mixed spend remain external. Their
validity is established separately by the [signed node trial](../../docs/SIGNED.md).
Controls cover a changed signature without a matching commitment, swapped
dependency order, a wrong Recipe port and mixing assurance evidence.

## Reproduce

Run `./research/admission/replay.sh` from the root with Node.js 22.18.0.
The script checks the compiler pins, verifies dependencies in `.deps`,
replays the signed transactions and compares the generated ledger with
[evidence.json](evidence.json). Generated outputs go to
`target/admission-review`. CI runs the same command.

For an optional fresh chain, run `./scripts/node.sh --admission` after
replay with the [node prerequisites](../../docs/SIGNED.md). The driver
creates fresh keys and records new transaction identifiers.
