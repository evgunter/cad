---
id: an-eight-fillet-blocks-validate-costs-a-quarter-more-for-cover-reads-its-wedges-never-ask
kind: issue
title: An eight-fillet block's validate_geometric costs about 23% more on the turn lever, and 220 cover holds are read where no dihedral wedge reads a cover
status: open
opened: 2026-12-04
priority: P3
cost: M
---


Filed by PR 7262 (`oneround/turn-lever`), which hands the reach doors a
lazy bound from above read off the faces' covers
(`crates/topo/src/wedge_reach.rs`, `crates/topo/src/cover.rs`
`holds_points`).

## Measured

`validate_geometric` on a 4 × 4 × 2 block (`sweep::test_support::block`)
with four or eight of its edges filleted at radius 0.3 (the vertical
edges first, then the top ones), `f64`, the default tolerance; the least
of nine timed calls. Two runs per side, main and the branch alternated
on one quiet box, both built alike (`CARGO_INCREMENTAL=0`, the test
profile), the decision recorder compiled in and inactive. Main is
`24b343e9ce`; the branch is its merge into PR 7262 at that tip.

| block | main | branch |
|---|---|---|
| 4 edges filleted | 14.49, 14.53 ms | 14.53, 14.64 ms |
| 8 edges filleted | 45.56, 45.27 ms | 56.50, 55.67 ms |

Four fillets cost nothing measurable; eight cost about 23% more.

The decisions the probe recorded on the eight-fillet block, branch:
`dihedral_wedge` 112 Positive and 392 Zero (main: 112 and 196; the Zeros
are asked again by the two-sided door), `reach_fold_binds` 196 Positive,
`tangent_second_order` 392 Positive (as main), and `cover_holds_point`
220 Zero. Every one of the 196 dihedral Zeros has a binding fold, so no
dihedral wedge needs a cover's bound from above; yet 220 cover holds are
read. On the four-fillet block no cover hold is read.

The probe and the account are in
`analysis/oneround/turn-lever/acceptance-merged.md` (its "Cost" section).

## Not separated

Which reader asks for the covers. The likely one is the singular-set
turn's reach (`TurnReach::of`), which reads its faces' covers eagerly
where a joint asks for a reach, rather than only once the fold leaves a
Zero; that is a guess, not a measurement.

## What would separate it

Record the caller of each `cover_holds_point` reading on the
eight-fillet block (a stack tag on the decision, or a counter per entry
point: `WedgeReach::cover`, `TurnReach::of`, the rest-facts runs), then
time the block with the turn's reach made lazy above as the wedge's is.
Done when the eight-fillet block's 220 readings are attributed to their
readers and either the cost is back within noise of main or the row
records why the reads are owed.

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).
