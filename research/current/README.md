# Signed deployment on CellScript 0.40

The four supported cases create and spend outputs in native and mixed transactions. The discovery program stays byte-identical. Six other ELFs each shrink by 72 bytes. The original-only pair still has no native group.

[Compiler b52e7e278](https://github.com/CellScript-Labs/CellScript/commit/b52e7e27804424cbd42f3ed31f51051c5a4ad73a) changes deployment identity compared with the [previous run](../admission/). The [new receipts](signed.json) use fresh signatures and outpoints on the pinned local node. Each Developer and Architect reconstruction must reproduce the packed bytes of its own signed transaction. Both modes agree across 6 steps. They admit 4 each and decline 2 external-only steps.

## Same source and different deployment

| Program | Previous ELF bytes | Current ELF bytes | Difference | ProofPlan records |
| --- | ---: | ---: | ---: | ---: |
| easy-to-discover-type | 3784 | 3712 | -72 | 14 |
| input-type-proxy-lock | 3208 | 3136 | -72 | 12 |
| lock-proxy-lock | 2944 | 2872 | -72 | 11 |
| output-type-proxy-lock | 3208 | 3136 | -72 | 12 |
| single-use-lock | 3432 | 3360 | -72 | 12 |
| time-lock | 4376 | 4376 | 0 | 14 |
| type-burn-lock | 3544 | 3472 | -72 | 18 |

The [comparison](comparison.json) pins the previous SDK, network, source identities, effects, proof counts, admission outcomes and transaction lengths. Both versions have zero strict issues in this study. The [full ledger](evidence.json) records deployment and transaction identities. Recompilation can alter a data hash and future spend requirements. These measurements do not authorize a replacement of deployed Cells or establish a cycle improvement.

## Replay

Start from a full Git clone with the [normal prerequisites](../../README.md) and Node 22.18 or later. Run `./research/current/replay.sh` from the root. It extracts [the translation revision](translation.rev) into a temporary directory, checks the old and new ledgers, installs the new pin and receipts there and runs the original admission suite. The old evidence stays intact. The suite uses a separate SDK checkout when `CKB_SDK_REPO` is an absolute path to a local Git repository. Set `CELLSCRIPT_REPO` to a checkout containing the pinned commit to reuse local compiler objects.
