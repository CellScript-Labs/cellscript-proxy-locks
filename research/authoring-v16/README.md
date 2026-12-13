# Edition 2027 authoring migration

This directory freezes a separate comparison for proxy-locks. The original checkout and its signed history remain available at [the control revision](https://github.com/CellScript-Labs/cellscript-proxy-locks/tree/4363f27d9ad9803320ebbebeed812f0755071167). The source in this directory targets authoring v16.

The selected entries use explicit exports on the new source contract. The existing protocol encodings remain fixed. The isolated source set includes local manifests and locks where required.

## Build evidence

The control uses compiler [`281689b63`](https://github.com/CellScript-Labs/CellScript/commit/281689b635185c3b939cc960f8def00fcff739cb) and the candidate uses [`18c3c0e67`](https://github.com/CellScript-Labs/CellScript/commit/18c3c0e67ca2eb4b05842046881e6c5d0d23927c). Both use the CKB profile and RISC-V ELF output. The comparison selected each action or lock explicitly, denied fail-closed executable features, checked strict ProofPlan soundness and ran the standalone artifact checker. The candidate covers 93 ProofPlan records with zero strict issues. EffectFacts matched for every selected entry. 8 of 8 ELF digests matched.

| Source | Entry | Control bytes | Candidate bytes | ProofPlan records | Identical ELF |
| --- | --- | ---: | ---: | ---: | --- |
| `src/proxy.cell` | lock `lock_proxy` | 2872 | 2872 | 11 | yes |
| `src/proxy.cell` | lock `input_type_proxy` | 3136 | 3136 | 12 | yes |
| `src/proxy.cell` | lock `output_type_proxy` | 3136 | 3136 | 12 | yes |
| `src/proxy.cell` | lock `type_burn` | 3472 | 3472 | 18 | yes |
| `src/proxy.cell` | lock `single_use` | 3360 | 3360 | 12 | yes |
| `src/proxy.cell` | lock `time_lock` | 4376 | 4376 | 14 | yes |
| `src/proxy.cell` | action `discover` | 3712 | 3712 | 14 | yes |
| `src/proxy.cell` | lock `test_only` | 656 | 656 | 0 | yes |

The [entry records](entries.json) include SHA-256 digests of the ELF, the selected structured effects and the runtime proof list. The latter two use compact JSON with sorted object keys. A missing proof list hashes as JSON null. Frame rows give the symbol and declared frame size in bytes. They cannot establish peak stack usage.

## Reproduction

Build the compiler at the exact commit in [compiler.rev](compiler.rev) with its pinned Rust toolchain and the required sibling CKB SDK checkout. Run these commands from this directory with Node 22 and an absolute path to the resulting binary.

```sh
export CELLC=/absolute/path/to/target/debug/cellc
node verify.mjs
```

The replay checks the candidate ELF digests, entry effects, proof digests and counts, metadata and interface versions, and independent artifact verification. Use [source.rev](source.rev) for the control checkout and the same entry coordinates with the control compiler. The strict issue counts in the archive come from the native compiler API. The CLI replay checks the emitted proof records and their digests.

## Evidence boundary

These checks cover only the listed entries and fixtures. A new package interface, claim contract, sidecar or compiler pin requires independent review even when the ELF matches. Resolve transaction OutPoints, read and write sets, and application identities before scheduling. Missing evidence requires serial execution. Production equivalence and deployment approval remain open.

## Signed node follow-up

[Local deployment and receipt replay](signed/) cover a separate run with these sources. The original measurements retain their stated scope.
