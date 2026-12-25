---
id: tier-3-does-not-check-maximal-faces
kind: issue
title: Tier 3 does not check maximal faces; the boolean door does, so a split's coplanar artifact is valid at rest and refused as an operand
status: closed
opened: 2026-10-14
closed: 2026-12-24
priority: P3
cost: M
---


## Finding

Filed from PR 4998's reviews (the first review's side point, restated in
the second and third).

D1 asks for maximal faces. The boolean door enforces that on its operands
(`gate_maximal_faces`, `crates/topo/src/boolean/reduce.rs:773`). Tier 3
(`topo::validate_geometric`) has no such check. So a body can pass
`AtRestBody::validate` and then be refused `NonMaximalFaces` when it is
used as an operand.

**Where it shows.** A split leaves its coplanar artifacts for the
caller's opt-in merge: F7, in the module docs of
`topo::splitting::finish`. A section face flush with a face of the body
is one such artifact. The piece carrying it is tier-3 valid, refuses as
a boolean operand until `merge_coplanar_faces` runs, and is a legal
operand after it.

PR 4998's first fix pass pinned this on its `PAIR_POSES` rows. Those
rows went away in its third pass, because their section and prism faces
now read as one carrier and the poses refuse at the split, as on main.
So no row pins the gap today.

## What it needs

One of the following, so that the at-rest contract and the boolean's
gate say the same thing:

- **Check it at rest.** Tier 3 gains a maximal-faces check, at least as
  a reading the at-rest gate can report. Every finisher that leaves
  coplanar artifacts on purpose then says so.
- **State the split.** D1's maximal-faces clause says that maximality is
  an operand gate rather than an at-rest invariant, so the two doors'
  answers are the documented split.

Moved from `work/issues/` to `work/restgate/` on 2026-11-03, when the `work/issues/` bucket was retired (Ev's direction, in chat); id and body unchanged.

Moved from RESTGATE to RESTFRONT on 2026-11-20, by `git mv`, when RESTGATE merged into RESTFRONT: RESTGATE held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one RESTFRONT carries.

## 2026-11-23 — a second door's maximality rests on this (ORBIT)

Filed again, as evidence, by `orbit/transient-chart-cut`. A sphere
cut-in's chart cut survived into the result between two pieces of one
ball face (the union of a lens and a tilted brick; the tour's die with two
pips dragged together). Tier 3 passed it: check 11 reads maximal
**edges** only, so a result with two faces on one surface across a
cut-in's meridian was valid at rest. Naming, not validation, caught it,
as an untyped `Emission`. That branch now deletes every such cut in the
output stage, and asserts in debug builds that none survives
(`topo::boolean::slit::close_cuts`). Checking maximal faces at rest would
also catch the shape tier 3 cannot see today.

**Design question (why `design: true`).** A maximal-faces check at rest
collides with C12(5)'s shipped skips (`crates/geom-brep/README.md`; the
merge door's `MergeCoplanarError::PeriodClosure`). A curved run that
closes its period is left as two faces on one surface on purpose, and
some naming leans on that
(`work/topo/the-closed-run-skip-is-described-as-unfinished-and-as-the-design.md`).
So the check either exempts those runs by name, or C12(5) changes. That
is Ev's call.

## Closed (2026-12-24, tracker clean-up): fixed

Tier 3's check 12 refuses a mergeable face pair at rest (`MergeableFacesAtRest`, Ev's ruling on PR 7891), read by the merge's own test. The design question is answered the same way: the check asks exactly what the merge leaves, so a closed run's kept cuts pass.
