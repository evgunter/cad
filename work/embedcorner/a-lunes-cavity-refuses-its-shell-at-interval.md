---
id: a-lunes-cavity-refuses-its-shell-at-interval
kind: issue
title: A lune's cavity refuses its shell at Interval, at Departure, where f64 holds
status: parked
opened: 2026-11-18
priority: P0
cost: M
blocked_on: [an-unread-corner-is-typed-structural-in-a-cell-that-a-split-would-decide]
---


**The cause is a trace as far as `one_conic`, not measured**: the
reading the refused cell lacks has not been confirmed (below).

**Banded P0** (EMBED orchestrator, 2026-11-21): a valid hollow that its
own door refuses at a certifying scalar is a valid body refused at its
door, the rule every other row of this track is banded by.

## Finding

From EMBED's lane `embed/lune` (2026-11-18), making the two-arc lune's
fixture generic (`two_arc_lune::<T>` in
`crates/sweep/tests/self_intersection_proves_injectivity.rs`).

At `f64` the two-arc lune hollowed by 0.05 holds (2,844 cells
discharged), its cavity's sphere halves read beside its caps' circles in
the caps' poses. At `Interval` the same build never reaches the
certificate as a row: `topo::shell` refuses it at its own cavity check,
`CavityUncertified { Uncertified { a: 1v1, b: 3v1, shared: Edge(3v1),
arm: Departure } }`, pinned by
`a_two_arc_lunes_hollow_is_refused_by_its_shell_at_interval`. The solid
lune holds at both scalars (`a_two_arc_lune_holds_at_both_scalars`), so
the hollow's rows read `f64` alone, against the suite's rule that every
row reads both scalars in one class.

**Where it stops, as far as the lane traced it:** a cap's corner of its
line and its arc is read through `Reading::Conic`, whose `one_conic`
(`crates/topo/src/injective.rs:4439`) compares carriers by `one_value`,
and "at `Interval` this admits only carriers stored as points"
(`injective.rs:4437`). The moved clone's carriers are brackets at
`Interval`, so the corner is unread and the cell `Structural`. Not
re-traced past the pose extent's landing; the first step is to trace the
refused cell at `Interval` and confirm the reading it lacks.

**Cost, not soundness:** a refusal. A lune's hollow at the certifying
scalar the shell gate and the document door ask at refuses where `f64`
holds.

## Re-measured (2026-12-02): stuck-typing turns it

On main `cff2be1fe6` (`embedcorner/remeasure-main`) the shell still
refuses at `Interval`, and its exit is `departure`'s both-stuck return:
plane `1v1` × sphere `3v1` at depth 5, both `Structural` (the plane at
`beside_curve`'s unread corner, where two `continues` asks found the
rims not `one_conic`; the sphere at `present_posed`'s unread corner), no
split. On EMBED's stuck-typing head `e8d3e2cd5f`
(`embedcorner/remeasure-stuck`) it holds: the row's pin is re-pinned
there as `a_two_arc_lunes_hollow_holds_at_both_scalars_in_every_placement`,
which passes in every placement. Parked on that unit; it closes when
the unit lands with that row green.

## Seam note: the pin is gone; the defect does not reproduce through `shell` (STRUT U2, PR 7941, 2026-12-02)

Check 12 (maximal faces, Ev's PR 7891 ruling 1) refuses the two-arc lune's hand-cut equator seam at rest: its two sphere faces are a pair the merge glues. `shell` takes only finished operands, so it no longer reaches the seamed lune, and the pin `a_two_arc_lunes_hollow_is_refused_by_its_shell_at_interval` is deleted.

What replaces it is the live row `self_intersection_proves_injectivity::the_revolve_built_lune_hollows_at_interval`. The partial revolve now ends with the merge, so the same profile is one sphere face with no seam, and the `Interval` shell hollows it to a tier-3-valid body.

So this row's `Departure` refusal does not reproduce through `shell` on any finished lune measured. The f64 hollow rows now read a hollow assembled at construction state (`common::latitude_seam::split_hollow`). Whether the corner reading itself is still owed for a cavity across a seam is EMBEDCORNER's call; this note does not close the row.
