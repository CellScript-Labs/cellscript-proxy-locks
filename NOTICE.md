# Source history and maintenance

The [upstream implementation](https://github.com/ckb-devrel/ckb-proxy-locks/tree/38b7e1df19828f2203c01b30340be26691b70d7a)
credits Hanssen0, xcshuan, ashuralyk, Hanssen and fgh in its Git history.
The checkout at [upstream.rev](upstream.rev) contains 17 commits.
In particular, `bac7a6c` allows extra single-use arguments, `ae1d4ad`
corrects output selection, `4d8cda0` checks all discovery group outputs
and `ae55449` limits time checks to the current group. These choices inform
the fixtures. The upstream README refers to individual contract terms.
The inspected revision provides no repository license file or explicit
license grant in the contract manifests. Upstream authors retain their
rights. The local harness fetches that exact revision, builds its ELFs
and runs its tests in disposable directories. Those sources and binaries
are excluded from distribution here.

New implementation, harness, tests and documentation are copyright
(c) 2026 CellScript Grand Translation Programme contributors under
[MIT](LICENSE). The harness adapts MIT research utilities from
[Unique Cell](https://github.com/CellScript-Labs/cellscript-unique-cell),
[Time Scripts](https://github.com/CellScript-Labs/cellscript-time-scripts)
and [iCKB](https://github.com/CellScript-Labs/cellscript-ickb).
The pinned [CellScript](https://github.com/CellScript-Labs/CellScript/tree/1f465296582894c0269e890a6fd05c8f9fc1e1b8)
checkout supplies compiler, independent Artifact Checker and CKB-VM
measurement code. Dependencies retain their own terms.

Before a pin change, preserve the earlier Git history and evidence. Rerun
both builds and review any changed exit, group identity, ProofPlan,
resource cost or deployment commitment. Keep a separate migration plan
for existing Cells. The transaction author has to satisfy their current
Lock and Type identities when spending them.
