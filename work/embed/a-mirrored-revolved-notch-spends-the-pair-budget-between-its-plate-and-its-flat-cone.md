---
id: a-mirrored-revolved-notch-spends-the-pair-budget-between-its-plate-and-its-flat-cone
kind: issue
title: The revolved notch mirrored across a generic plane is refused on the pair budget between its plate P and its flat cone S, which share an arc and leave it at a sine of 5e-5
status: closed
opened: 2026-12-06
priority: P1
cost: E
closed: 2026-12-20
---


## Finding

Measured 2026-12-06 by EMBEDCHART's `embedchart/corner-cut-far-vertex`
(dev profile, opt-level 1), on its row
`revolved_notch_bodies::rows::the_revolved_notch_is_embedded_across_its_convex_corners_arc_in_every_pose`
(`crates/topo/src/revolved_notch_bodies/rows.rs`), which pins it.

The revolved notch (`the_revolved_notch(clear(), pose)`, the control
whose narrow arm's end stands five bands over `P`), finished as built
and mirrored across the plane through `(0.1, −0.2, 0.3)` with normal
`(1, 2, 3)` (`FinishedBody::mirrored`), each pair read alone through the door:

| ε | scalar | `S`, `P` | `P`, `T` | every pair |
|---|---|---|---|---|
| 1e-9, 1e-12 | f64, Interval | `Refused(Budget { Pairs { 65536 } })` | `Refused(Budget { Depth { 40 } })` | refused on one of those two |
| 1e-6 | f64, Interval | `Embedded` | `Embedded` | `Embedded` |

The pair `back`, `S` is `Embedded` in the mirror. The other poses (as
built, a hundred units out, non-dyadic) are `Embedded` over every pair,
except the turned one, whose `P` against `T` runs to the depth floor
the same way
(`a-clear-plane-tongue-whose-faces-leave-a-shared-edge-at-a-sine-of-5e-5-is-refused-at-depth.md`).
So in the mirror the `P`, `T` refusal is that row's, and `S`, `P` is
this row's alone.

`S` and `P` share the inner arc `P0–P1` (`r = 1`, `z = 0`) and leave it
at a sine of `5e-5`. **Not** the corner cut's
(`work/embedchart/a-corner-cut-along-an-edge-to-a-convex-corner-leaves-a-half-no-depth-presents.md`):
with `clearance::cut_at` forced to the midpoint each pair reads the
same. The whole body does not: at 1e-12 it is then
`Uncertified { S, stepR, Edge 4v1 }`, a pair the cut's gain certifies. Not traced: the cell chain that spends the budget is not
recorded, nor whether the mirror's rows (re-derived by the finish)
differ from the as-built body's.

## 2026-12-06: measured on four trees, traced (embed/notch-trace-probe)

Probe branch `embed/notch-trace-probe` (`crates/topo/src/notch_trace_probe/`,
ignored rows with their run commands; `NOTCH_TRACE`/`NOTCH_TRACE_ALL` logging
in `clearance.rs`, log only). Gate profile (dev, opt-level 1), one test
thread; the fixture is a scratch copy of `revolved_notch_bodies`' builder,
the same on every tree. Main read at `484053697` and `48c5d09580` (identical
receipts); each branch merged locally with main `d257156bd7`. f64 and
Interval agree, and 1e-9 and 1e-12, unless noted; time at f64, 1e-9.

| reading | main | `wedge-clears` | `near-run` | `no-run-gate` |
|---|---|---|---|---|
| mirrored `S`,`P` | `Pairs{65536}`, 65533 splits, 126922 cell pairs, 13.9 s | `Embedded`, 248 splits, 0.35 s | `RunCuts{4096}`, 0 splits | `RunCuts{4096}` |
| mirrored whole | `Pairs` on `S`,`P`, 13.1 s | `Depth` on `P`,`T` (Interval 1e-12: `Uncertified{S, stepR, Edge 4v1, Departure}`) | `RunCuts` on `back`,`S` | `RunCuts` on `back`,`S` |
| as built `S`,`P` | `Embedded`, 16 splits | `Embedded`, 11 | `Embedded`, 16 | `Embedded`, 16 |
| ε 1e-6 | every reading `Embedded` | every reading `Embedded` | `S`,`P` and the whole body `RunCuts` | as `near-run` |

**The trace (main; `S`,`P` is refused on no later tree by this cause).**
- Where: 33,402 of the 79,137 cell pairs at depth 28 to 33 are undecided,
  all read by distance (none touching): `S` cells `r` 1.23 to 1.99, `P`
  cells `r` 1.23 to 2.02, θ over the whole sector, 8e-3 to 3.5e-2 wide, so
  0.23 to 1 m from the shared arc and from `P0`, `P1`. A region, not a
  point or a curve.
- What declined them: `separation` of the two cell boxes reads `[0, …]`
  (a posed plane cell's box is as thick as the cell), and
  `support_separation`, through `Hull::Jet::support` (the mean-value form,
  each partial enclosed over the cell in world coordinates, then dotted
  with `n`), reads −2.6e-4 to +6.7e-9 against the band 1e-8.
- The geometry: the faces leave the arc at 5e-5 rad; at the stuck cells
  `S` stands 1.15e-5 to 5e-5 over `P` (1150 to 5000 bands).
- Decidable with what the code has: yes. The same quantity with the
  frame's legs dotted with `n` before the trig intervals multiply them
  (`⟨apex,n⟩ + v(cos α⟨axis,n⟩ + sin α(cos u⟨u_ref,n⟩ + sin u⟨v_ref,n⟩))`, the
  probe's `framed_separation`, logged and never read) clears 65,438 of the
  65,458 undecided readings; the 20 it does not reach the shared arc (−4e-15),
  which is the certificate's.

**What separates the poses.** On the mirror-image cells (`S` chart
`[5.383, 5.983] × [1, 2]` as built, `[0.3, 0.9] × [1, 2]` mirrored; `P`
`[1.18, 2.0] × ±[0.93, 1.86]`), `support_separation` reads `+2.92e-6`
(Clear) as built and `−0.388` (Undecided) mirrored; at the root it reads
`−1e-19` and `−9.2`. As built `n` is `±z` and the cone's `du` has a zero
`z`, so the interval dot product cancels exactly; posed, each component's
width (`r·Δu`) adds, and the bound is loose by about `r·Δu²`. Nothing else
differs: the mirrored body's stored rows are the as-built rows reflected
(frames reflected to ~1e-17, the circle's axis negated, `S`'s pcurve on the
arc the same `Harmonic{Angle, Free}` with winding −1 → +1 on the other
half-edge, `S`'s face against the chart seam from above, `u ∈ [0, 1.2]`,
instead of below, `[2π − 1.2, 2π]`, so the walk's first cut lands at
`u = 0.9` for `5.383`).

On `near-run` and `no-run-gate` the pair never reaches the walk: the part
ask beside the shared arc reads `S`'s stranger edge 3v1 (`B2–B1`, `r = 2`,
5e-5 over `P`) undecided at its 4096 cuts
(`work/embed/the-near-run-part-ask-reads-an-arc-five-thousand-bands-clear-undecided-at-its-cut-budget.md`).

**Cause**: (a) and (b). `wedge-clears` reads the pair `Embedded`; under it
is a loose reading, `Hull::Jet::support`'s world-coordinate dot product,
which the turned notch's `P`, `T` refusal shares
(`a-clear-plane-tongue-whose-faces-leave-a-shared-edge-at-a-sine-of-5e-5-is-refused-at-depth.md`).
The price: `wedge-clears` already reads it `Embedded` at both ε and both
scalars, so what remains is the pin's flip when that branch lands and a
re-measure beside `near-run`, whose part ask refuses it first.

## 2026-12-06: the pair reads `Embedded` with the support in the carrier's frame (`embed/framed-support`)

Cause: the distance arm's support read each partial of `S`'s cone chart
enclosed over the cell in world coordinates before the dot with the
direction, so the bound was loose by about `r·Δu²` once mirrored
(`a-curved-cells-support-along-a-direction-loses-its-cancellation-off-the-axes`).
With the support read in the carrier's frame (each frame leg dotted
with the direction first, the scalar's range enclosed directly; landed
as the cell's cover, `geom::Surface::cover_over`), measured at
`332c835a9d`, gate profile, one thread, the pair alone:

| pose | ε | scalar | main `917cf7232` | branch |
|---|---|---|---|---|
| mirrored | 1e-9 | f64 | `Pairs{65536}`, 65 533 splits, 12.1 s | `Embedded`, 50 splits, 0.11 s |
| mirrored | 1e-9 | Interval | `Pairs{65536}`, 65 533, 19.9 s | `Embedded`, 66, 0.13 s |
| mirrored | 1e-12 | f64 | `Pairs{65536}`, 65 533, 14.0 s | `Embedded`, 50, 0.17 s |
| mirrored | 1e-12 | Interval | `Pairs{65536}`, 65 533, 26.8 s | `Embedded`, 66, 0.16 s |
| turned | 1e-9 | f64 | `Embedded`, 32 348, 6.6 s | `Embedded`, 41, 0.15 s |
| as built | 1e-9 | f64 | `Embedded`, 16 | `Embedded`, 13 |

Nothing of this row remains on the branch. The whole body mirrored
reads `Embedded` except at `Interval` and 1e-12, where the walk now
reaches a departure between `S` and `stepR` that main's pair budget
stopped short of:
`the-mirrored-revolved-notch-at-interval-and-1e-12-is-refused-at-a-departure-between-its-flat-cone-and-a-step-wall`.

## Measured on main (2026-12-09, the budget re-measure)

This is evidence from `embedwalk/budget-refusals-on-valid-bodies-at-the-merged-gate`'s `## Measured (2026-12-09)`. The harness is main `47fbdfc848` with a log-and-pass gate ask: each finished solid that holds no record asks `clearance::embedded` at depth 40 and 65,536 pairs. It lives on `embedwalk/budget-remeasure-instrument`, which is not for merge. Each test below has at least one body refusing on the budget. Each is routed here by its family and by the refusing pair's shape (shared edges, shared vertices, nearest vertex distance); none is traced pair by pair.

Both notch rows refuse at the gate's budgets on a Plane/Cone pair, at f64 and at Interval. The refusal is now `Budget(Depth)`, where this row names the pair count. The refusing pair shares no edge or vertex, and its nearest vertices are about 0.3 apart, so it is not the P–S pair across their shared arc. Routed here as the same body, not as the same pair.

- `topo` `revolved_notch_bodies::at_f64::rows::the_revolved_notch_is_embedded_across_its_convex_corners_arc_in_every_pose`: Depth Plane/Cone
- `topo` `revolved_notch_bodies::at_interval::rows::the_revolved_notch_is_embedded_across_its_convex_corners_arc_in_every_pose`: Depth Plane/Cone

## Re-measured (2026-12-20, EMBED measurement lane)

On `origin/main` `faae27bf1b` (near-run in), gate profile (dev,
opt-level 1).

**(1) The witness.** The row's own pin,
`revolved_notch_bodies::{at_f64,at_interval}::rows::the_revolved_notch_is_embedded_across_its_convex_corners_arc_in_every_pose`,
passes at ε 1e-9, 1e-12 and 1e-6 at both scalars, 2.7 to 3.6 s a run.
It asks `back`,`S`; `P`,`T`; `S`,`P` alone and every pair, at depth 40 and
65,536 pairs, as built, turned, a hundred units out, at non-dyadic
coordinates and mirrored across the plane through `(0.1, −0.2, 0.3)`
with normal `(1, 2, 3)`. Every one is `Embedded`. So the mirrored `S`,`P`
no longer spends the pair budget. The 2026-12-09 `Budget(Depth)` on a
Plane/Cone pair 0.3 apart is gone too. Near-run's part ask, which
refused `back`,`S` at `RunCuts{4096}` on its branch, does not refuse
it on main.

**(2) What moved.** `embed/framed-support` (PR 8643, merged 2026-12-10;
the cell's support read in the carrier's frame, `geom::Surface::cover_over`),
as this row's 2026-12-06 section measured on that branch; wedge-clears
(PR 8359, `a9b26d2807`).

**(3) Cause.** Nothing of the witness refuses. The Interval/1e-12
departure between `S` and `stepR` that framed-support's branch reached
(`the-mirrored-revolved-notch-at-interval-and-1e-12-is-refused-at-a-departure-between-its-flat-cone-and-a-step-wall`)
does not recur: the whole mirrored body is `Embedded` at Interval,
1e-12.

**(4) Class (a)**, closed by what landed: the pin above passes.

## Closed (2026-12-20, EMBED orchestrator)

Closed on the re-measure above: on main the witness reads `Embedded` at every ε and scalar measured, by what landed. Any refusal still standing in the same body is another row's, named in that section.
