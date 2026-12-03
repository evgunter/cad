---
id: a-lunes-cavity-refuses-its-shell-at-interval
kind: issue
title: A lune's cavity refuses its shell at Interval, at Departure, where f64 holds
status: closed
opened: 2026-11-18
closed: 2026-12-02
priority: P0
cost: M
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

## 2026-12-01: the refusal was the both-stuck return, and the hollow now holds at Interval (`embed/stuck-typing`)

**The trace** (base `7cd091276a`, `Interval`, the shell's cavity
certificate): the refused ask is a cavity cap (plane) against a cavity
sphere half at depth 5, near one shared circle and one of its poles
(`2v1`). Both parts were `Unpresented::Structural`, both typed by
`beside_curve`'s unread corner, and the pair was refused at
`departure`'s both-stuck return without a split. They are stuck at
DIFFERENT vertices: the cap at `4v1`, the sphere half at `2v1`. One
round of splits below, every sub-pair holding `2v1` is certified.

So the standing sentence above ("the corner is unread and the cell
`Structural`") is true of each vertex and was false of the pair: no
reading is missing. `one_conic` at `Interval` is not what refused.

**What certifies it now.** The carrier arm, in both directions, one
split below the refused pair:

- at the sphere half's vertex, the sphere's implicit carrier over the
  cap presented through its corner there (`present_corner`, its zero
  the shared circle as a curve): the zero is on the shared cell, the cap
  lies on one side of the sphere by sign, the departure's rate is read
  at the pair's extent (`extent_of`), and the crease's turn tier 3 holds
  is read back and agrees;
- at the cap's vertex, the cap's plane over the sphere half presented
  along the shared circle (a side on the edge), the same four.

**What each row reads now** (default ε):

- `a_two_arc_lunes_hollow_holds_at_both_scalars_in_every_placement`
  (replaces `..._is_refused_by_its_shell_at_interval`): `Embedded` at
  `f64` and `Interval`, as built, turned about a generic axis, a
  hundred units out, mirrored across a generic plane (1,254 to 3,800
  splits).
- `a_ball_crossing_or_touching_...`, `a_ball_clear_of_...`,
  `a_lunes_cap_pushed_through_anothers_reads_violated`,
  `a_two_arc_lunes_hollow_holds_turned_six_ways`: both scalars, the
  same classes.
- `a_lunes_hollow_with_its_seam_off_the_equator_refuses_across_the_seam`:
  still refuses. At `f64` the two cavity sphere halves are both stuck
  at the SAME two vertices (`7v1`, `8v1`, where the seam meets a cap's
  circle), every sub-pair both-stuck to the search bound; at `Interval`
  the shell refuses the cavity at `Departure`. That is a missing
  reading (a small-circle seam against a cap's circle, a corner no
  pose reads), not this return.
- `a_two_arc_lune_turned_then_hollowed_holds`: `f64` holds; the
  `Interval` twin's shell refuses in its OFFSET, before any
  certificate
  (`work/shell/a-turned-lunes-shell-refuses-at-interval-on-its-offsets-axial-pole.md`).
- `a_two_arc_lunes_hollow_holds_moved_at_random`: `f64` alone, for its
  cost (165 s).

**What is left of this row:** nothing of its title. The equator-seam
hollow is built and holds at `Interval`. What remains under other
names: the seam off the equator (above; the row
`a_lunes_hollow_with_its_seam_off_the_equator_...` pins it), and the
turned lune's offset on SHELL.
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

## Turned on main's ground by `embedchart/sphere-corner` (2026-12-02)

Without stuck-typing, EMBEDCHART's `embedchart/sphere-corner` (base main
`2b5af53c6`) builds the `Interval` shell: the sphere half's corner of the
two caps' circles, which `present_posed`'s unread corner typed
`Structural`, is read in a cap's pose, the other cap's circle read off its
carrier (`OnSphere`). The pin is re-pinned there as
`a_lunes_hollow_holds_across_its_seam_in_five_poses` (latitudes 0, 0.4,
−0.3, both scalars, five poses), and the old pin
`a_two_arc_lunes_hollow_is_refused_by_its_shell_at_interval` is removed.
PR 7974 landed first; the reconciliation is below.

## Seam note: the pin is gone; the defect does not reproduce through `shell` (STRUT U2, PR 7941, 2026-12-02)

Check 12 (maximal faces, Ev's PR 7891 ruling 1) refuses the two-arc lune's hand-cut equator seam at rest: its two sphere faces are a pair the merge glues. `shell` takes only finished operands, so it no longer reaches the seamed lune, and the pin `a_two_arc_lunes_hollow_is_refused_by_its_shell_at_interval` is deleted.

What replaces it is the live row `self_intersection_proves_injectivity::the_revolve_built_lune_hollows_at_interval`. The partial revolve now ends with the merge, so the same profile is one sphere face with no seam, and the `Interval` shell hollows it to a tier-3-valid body.

So this row's `Departure` refusal does not reproduce through `shell` on any finished lune measured. The hollow rows now read a hollow assembled at construction state (`common::latitude_seam::split_hollow`), at either scalar since the merge with PR 7974: `a_two_arc_lunes_hollow_holds_at_both_scalars_in_every_placement`, the row this one closed on, holds on that `Interval` hollow, read on tier 3's facts less check 12's (`topo::test_support::geometric_but_mergeable`).

## Closed (2026-12-02)

Closed by PR 7974, as parked: stuck-typing landed with
`a_two_arc_lunes_hollow_holds_at_both_scalars_in_every_placement` green,
so the hollow's `Interval` shell holds in every placement. The seam off
the equator and the turned lune's offset stay on their own rows.

## The two pins reconciled (`embedchart/sphere-corner`, 2026-12-03)

On merging main after PR 7974, the two re-pins are one row, the stronger
claim, under main's name:
`a_two_arc_lunes_hollow_holds_at_both_scalars_in_every_placement` now
asks the construction-state hollow split at the latitudes 0, 0.4 and
−0.3, at both scalars, as built, turned, a hundred units out, moved by
a non-dyadic offset and mirrored. Its off-equator half replaces the
pinned refusal `a_lunes_hollow_with_its_seam_off_the_equator_refuses_across_the_seam`,
which `embedchart/sphere-corner`'s seam-corner reading turns.
