# Disposable CKB trials

[Public archive](signed.json) · [Historical research archive](../research/admission/signed.json)
· [node implementation](../node/src/main.rs) · [replay](../node/src/receipts.rs)

Each archive records a separate `ckb_integration_test` chain on
[CKB f7fa443](https://github.com/nervosnetwork/ckb/tree/f7fa4436737756f97a24e254f22c13a36316ecea).
The default trial uses CKB 0.207.0 with SHA-256
`4920513cd602d55393c860a20502a1b20b472a8d5b81d06f63579933585c21bb`.
The historical trial records the prior build
`1324c336361f7293914cccd691ce9fe249a122b49a02800d82607a49c6f9644b`.
Both trials deploy the pinned [Zig reference build](reference.sha256).
Git revision `049bae1` retains the previous system-Clang receipts.
The new code hashes required new deployments and fresh signatures.
The runner checks its revision prefix and records the binary digest.
It uses CellScript's local CkbDevnet and the integration genesis
`0xb1308c5915db1ae2ed1511f83daf95224bbdef11e226d7054b5720b9efee90d5`.
It has no remote RPC option and uses a fresh disposable signing key.

## Transaction sequence

1. Local cellbase funds 14 Data2 code Cells and six wallet inputs. Code
   Cells use the fixture genesis Lock. The project testing utility is
   excluded. Each seven-program set covers the six authorization Locks
   and the discovery Type. All deployments use fresh OutPoints.
2. In each trial, a signed creation consumes one 1,801 CKB wallet input,
   creates six 300 CKB proxy Cells and pays one CKB. The first carries
   a discovery Type with a hash prefix and suffix byte `01`.
3. A signed spend consumes a dedicated 300 CKB wallet input followed
   by all six proxy Cells. The owner matches the wallet's actual Script.
   The single-use proxy names that exact wallet OutPoint. The time input
   carries absolute block Since 4. The input Type disappears, and a
   discovery output with suffix `02` commits to the same payload.
   The outputs hold 1,799 CKB and 300 CKB. One CKB pays the fee.
4. Each spend has seven inputs and exactly one physical witness.
   Witness 0 is `WitnessArgs.lock` with a recoverable 65-byte secp256k1
   signature for input 0. The proxies impose no witness slots or entry
   envelopes. No synthetic placeholders enter the signed transaction.

The Rust-only and CellScript-only cases exercise entire program sets.
The mixed path chooses translated lock-proxy, output-type-proxy,
single-use and discovery programs. Original input-type-proxy, type-burn
and time Locks operate on the same transaction. The owner Script hash
and the Type identities are bound to their actual deployments.
This demonstrates coexistence using the reference source rebuild.
It does not transfer control of any existing mainnet Cell.

Before each valid spend, five controls check a missing signature,
an early time input, a retained Type, a missing output Type and a changed
data commitment. All except the unsigned case are freshly signed. Each
must fail at the planned group, code hash and exit code during node
dry-run. The positive cases pass ordinary `send_transaction`, reach
committed status and consume their inputs. The test replays all six
signed transactions from the selected archive, recovers signatures, checks
transaction hashes and block transaction roots, matches group cycle
totals and verifies the rejection groups. Five mutated archive fields
exercise drift detection. These are local block receipts. The archive
does not include the complete chain history or signed cellbase funding.

## Measurements

Cycles below come from re-executing the recorded signed transactions.
The right column excludes the wallet Lock by summing the other eight
spend groups. Different transactions and signing keys can change the
cost of secp256k1 recovery.

| Chain | Trial | Whole creation | Whole spend | Proxy and Type spend groups |
| --- | --- | ---: | ---: | ---: |
| e98a6b3c | Rust | 1,733,170 | 1,849,489 | 139,226 |
| e98a6b3c | CellScript | 1,714,893 | 1,801,787 | 98,163 |
| e98a6b3c | Mixed | 1,722,178 | 1,810,092 | 106,341 |
| c4a998a8 | Rust | 1,690,343 | 1,845,390 | 139,226 |
| c4a998a8 | CellScript | 1,698,088 | 1,809,119 | 98,279 |
| c4a998a8 | Mixed | 1,713,075 | 1,823,317 | 106,499 |

## Reproduce

```sh
./scripts/replay-signed.sh
CKB_BIN=/absolute/path/to/ckb ./scripts/node.sh
```

The first command fetches pinned CKB sources for genesis verification.
The second creates a new disposable chain and leaves receipts under
`target/devnet.*/`. Without `CKB_BIN`, install the pinned CKB checkout's
native build prerequisites and Rust 1.95.0. The script then builds a
local executable under `target/ckb-host`. Follow
[the admission procedure](../research/admission/README.md) to rerun the
same signed archive in both SDK modes. The c4a998a8 rows describe
archived measurements at the prior [translation revision](../research/current/translation.rev).
