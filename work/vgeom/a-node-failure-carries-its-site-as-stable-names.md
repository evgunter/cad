---
id: a-node-failure-carries-its-site-as-stable-names
kind: issue
title: a node's failure carries no site the picture can light: the evaluator wraps BooleanError bare and keeps Blend's edge as a one-off
status: closed
opened: 2026-11-30
priority: P1
cost: M
parent: a-failed-boolean-hides-its-operands-and-marks-no-failure-site
closed: 2026-11-30
pr: 7944
---


Evaluator half of the failed-boolean site (Ev, PR 7761). The evaluator
wraps a boolean's error bare (`NodeErrorKind::Boolean`), while `Blend`
carries a one-off `edge: Option<StableName>` that silently drops a name
the table does not hold. Wanted: one uniform site on the node-error type
for every node that reads a body — stable names (plus the kernel's
optional point) — replacing Blend's `edge`; a name that cannot be
translated is said, not dropped. Translation: operand A/B and pairwise
judgement members map to members; a fold step's accumulated-body key is
read back through the fold's name table (`acc_table` in `fold_members`,
`eval/wire.rs`) to the member faces it descends from; a new intersection
edge becomes its two member faces. Needs `nary_refused` to stop
discarding `NaryRefusal::{Judgement { a, b }, Hull { member }, Step {
member }}` (a defect in its own right).

Ground: `crates/editor-core/src/eval/` is claimed by BORDERS, TALLY and
others; this row sits here as the blocker of VGEOM's P1. Announce on the
owners' logs before landing.

## Unblocked (2026-11-30)

The kernel accessor landed with `vgeom/boolean-site`:
`topo::BooleanError::site()` and `topo::NaryRefusal::site()`, entries
`topo::SiteEntry { side, key, point }`. A key may be one the run
minted (see `cleavetail/a-refusal-citing-a-minted-vertex-names-nothing-its-input-holds`),
and a key may be any `EntityId` (a shell, solid, loop or half-edge
as well as a face, edge or vertex); each needs a translation, or a
said "not named". A subtract by a resting tool's material refuses in
the tool's keys (`vgeom/resting-tool-site`); a cell of its material
that is several of the tool's, or none, is cited by the null key,
which names nothing: say it, as any key that does not resolve.

## Closed

PR 7944. A node's refusal carries its site in its operands' names:
`crates/editor-core/src/eval/site.rs` (`Site`, `SiteEntry`, `SiteOn`,
`SiteOperand`, `SiteName`, `NotNamed`, `NaryAt`).
`NodeErrorKind::Boolean { error, site }` and `Blend { verb, error, site }`
replace the bare boolean and Blend's `edge`; `NodeErrorKind::site()` is
the uniform reader. `nary_refused` keeps a judgement's and a box read's
member places (`Site::at`).

A fold step's accumulated keys read back through `acc_table` to member
cells by `names::try_member_cells`, which reads a closed seam's
conventional vertex as its seam. That path never panics: a name no walk
reads is said `FoldName` on `SiteOn::Accumulated { before }`. A key that
cannot be named is said: `Minted`, `NullKey` (the resting tool's
several-or-none cell), `Unwalked`, `Unnamed`, `Built` or `FoldName`.

Tests: `crates/editor-core/tests/a_node_failure_carries_its_site.rs`,
`a_blend_refusal_names_its_edge.rs`, and unit rows in `eval/site.rs`,
`eval/wire.rs` (`refused_at`) and `names/emit_union.rs`.

Residue, each filed:
- `work/vgeom/disagreeing-verdicts-cross-as-a-naming-emission-and-lose-their-faces.md`
- `work/vgeom/a-boolean-refusals-words-name-no-site-or-judged-pair.md` (the words, held as a fork)
- `work/vgeom/python-binds-no-node-failure-site.md` (the Python binding, B-SITE)
- `work/shell/shell-and-mirror-refusals-cite-keys-with-no-site-accessor.md`
- `work/splitdoor/a-split-refusal-cites-keys-with-no-site-accessor.md`

The viewer's site lane is the parent row's remaining piece.
