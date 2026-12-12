# Recipe and ProtocolBundle admission

The [evidence](evidence.json) binds the [signed research archive](signed.json)
to [compiler c4a998a8](compiler.rev), [SDK 1fbf3d4c](sdk.rev), the
[frozen package](package/Cell.lock) and [the original source](../../src/proxy.cell).
The two assurance modes compile each of seven entries independently.
For every entry the executable bytes must agree. The ordinary Developer
path checks compiled source. The Architect path checks ELF, metadata,
lowering record and source map with the independent checker. Both use
the matching generated TypeScript builder manifests.

## Deployment and replay

The six conditional Lock binaries change at this compiler revision.
Discovery stays byte-identical. The seven programs total 24,496 bytes
against 24,920 on [the public pin](../../compiler.rev). All 93 runtime
proof entries have zero strict issues. ProofPlan counts from different
compiler revisions have different granularity. They do not measure
semantic coverage. The research chain uses a freshly deployed set and
its own signed inputs for every comparison.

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

From the repository root, fetch [public commit c4a998a8](https://github.com/CellScript-Labs/CellScript/commit/c4a998a866828cec0de1178e6cda8c3317b345a0)
by its full hash. The detached checkout is independent of the current
branch tip. The replay script fetches the pinned Rust SDK. To reuse
a local SDK checkout containing the exact revision, pass its path as
the second argument.

```sh
pin=$(cat research/admission/compiler.rev)
compiler="$PWD/.deps/CellScript-$pin"
git init --quiet "$compiler"
git -C "$compiler" fetch --depth=1 --no-tags https://github.com/CellScript-Labs/CellScript.git "$pin"
git -C "$compiler" checkout --quiet --detach "$pin"
test "$(git -C "$compiler" rev-parse HEAD)" = "$pin"
./research/admission/replay.sh "$compiler"
```

The pinned archives are extracted into `target/admission-deps`. Generated
artifacts, manifests and full admission inputs go to
`target/admission-review`. Ordinary CI uses the independent
public baseline.

For an optional fresh chain, run `./scripts/node.sh --admission` after
replay with the [node prerequisites](../../docs/SIGNED.md). The driver
creates fresh keys and records new transaction identifiers.
