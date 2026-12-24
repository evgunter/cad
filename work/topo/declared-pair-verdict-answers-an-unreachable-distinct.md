---
id: declared-pair-verdict-answers-an-unreachable-distinct
kind: issue
title: topo: declared_pair_verdict answers the declared rung's unreachable Distinct verdict as 'do not merge'
status: closed
opened: 2026-09-30
closed: 2026-12-24
priority: P4
cost: E
---

(TOPO, the receipt of the D262 unit, PR 3532: its sweep of every
lookup-answering arm in `merge_faces.rs` met this non-lookup arm and
leaves it, because its row 0 lies in `boolean/`.)

## What

`merge_faces::declared_pair_verdict` (`crates/topo/src/merge_faces.rs`)
maps the declared plane rung's verdict for a declared face pair. Its
arm `Ok(PlaneRelation::Distinct) => Ok(false)` carries the comment
"Unreachable through the declared rung; kept typed", but it is not
typed: it answers "these faces do not merge". `oriented_plane_eq` with
`declared: true` contradicts a definite non-parallel or apart pair
(`PlaneEqError::Contradicted`) and never returns `Distinct`, so the arm
is a state that cannot occur, answered silently (DESIGN's D2 addendum,
"Silent discard is never an answer"). Were it ever reached, a declared
planar pair would be left unglued; the planar regime then refuses the
boolean one gate later as `NonMaximalFaces`, naming the wrong cause.

The same function is `boolean::refusal_routes`' test route
(`declared_pair_verdict(oriented_plane_eq(..))`), so both callers share
the arm.

## Repair shape

Row 0 first: the declared rung's return type
(`boolean::plane_eq::oriented_plane_eq`'s declared branch) could name
only the two relations it returns (`SameOriented`, `SameOpposite`), so
`Distinct` is unspellable here. That type lives in `boolean/`. Failing
that, the arm refuses typed (a kernel defect ending), as the
neighbouring `PlaneEqError::Undeclared` arm of
`MergeCoplanarError::of_declared_refusal` already does.

## Re-pointed from the D10 hold (2026-10-08)

Waits on `intent-stage4-is-built`, not on the whole program: merge_faces::declared_pair_verdict maps the declared plane rung, which goes with declared pairs at stage 4. (INTENT's re-homing of the parked rows, `work/intent/log.md`.)

## Re-homed at TOPO's cut (2026-10-11)

Moved from TOPO to TOPOTAIL when TOPO dropped to P2 and split on its priority seam (`work/topotail/log.md`). TOPO kept the Euler surgery doors; this row is a torn-record, refusal-recourse or code-hygiene row, or a parked boolean or placement row.

## Released by stage 4 F (2026-10-11)

Stage 4 F (`declared-pairs-retire`) retired every boolean declaration: no author can declare a pair, the glue is what the margins decide, and the declare offer, the flush detector and the carried declarations are gone. What this row waited on has fired; re-read it against that tree.

- 2026-11-02 — moved from TOPOTAIL to TOPO by `git mv` when TOPOTAIL merged into TOPO, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and TOPOTAIL had fallen far under it).

## Closed (2026-12-24, tracker clean-up): moot

Stage 4 F retired declared pairs. `declared_pair_verdict` and the `Distinct` verdict it answered are gone from `crates/`.
