---
id: region-landings-read-a-leg-against-an-edge-by-hand-rows-beside-meet
kind: issue
title: topo::boolean's region landings read a leg against a boundary edge by hand rows (plane crossing, collinear test, first-harmonic roots) beside curve_pair::meet
status: closed
opened: 2026-11-03
priority: P1
cost: M
refs: [boundary-cuts-reads-line-against-conics-through-their-planes]
closed: 2026-11-06
pr: 6491
---

Found by the full review of PR 6451, which moved `line_runs::boundary_cuts` onto the boundary pass.

The region walks' `landings` answer where a walk's leg meets a boundary edge with their own rows:
- `ruled_region.rs` `landings`;
- `region.rs` `landings`;
- `torus_region.rs` `landings`;
- `sphere_region.rs` `landings`.

The rows are a plane crossing, a collinear test and first-harmonic roots. That is the curve-pair meeting question, which `geom_brep::curve_pair::meet` answers (`LineLine`, `LineConic` and the walk) under DESIGN `[one-way.readings]` and C5, and the two readings can decide one meeting differently in the band.

Fix: read each leg against each edge through `meet` (or the boundary pass), after checking what each `Landing` carries that a `Meeting` does not.


## Tried on `onecopy/meet-reads` (PR 6477), and reverted

What the callers need is what a `Meeting` carries. `region::offer` takes each landing's point, the edge's parameter there, and whether it lies within the band of an edge end. That is `Meeting::point`, `on_b`'s `Hit::On { t, .. }`, and `Hit::End`. A shared run is `Meetings::shared`, which today's `Roots::On` → `Leg::along` arms read. The leg is a bounded span once a ruling's far end is set past the edge's cover along it. A bounded leg's meeting at its own end is no crossing, as a cone's apex and an aimed path's corner already are.

The lane routed all four doors through one `region::landings` over `meet`, gave each `Course` a `carrier`, and dropped `Legs::landings`. 216 of 218 region and point-in-solid rows passed. Two pinned rows went red:
- `sphere_region::tests::a_slim_lunes_far_pole_reads_out_by_the_two_leg_path` (the blend4 fillet corner: sphere radius 8.726e-4, band (1e-6, 1e-5)): `Err(Escalated)` at 3e-3 rad, on `curve_pair_pose_swing`. The hand rows decide this pair by reading the extremes `c0 ± A1`.
- `sphere_region::tests::the_aim_lies_in_the_face`, its "tiny cap" (rim 1e-4 rad): `curve_pair_pose_extreme` on the ray × rim pair. The hand rows decide it by reading the edge over the leg's plane.

The lane attributed both reds to an on-surface premise. That was wrong, as "Decided" below says: both are `meet`'s own decision order and its parametrization. The fork is decided, and `onecopy/meet-pose` carries it.

## Decided (2026-11-03, two designers, agreed on first reports)

The design-fork procedure weighed this; the draw is on `analysis/design-fork/onecopy-landings`. Both designers recommend the same final state. Neither fork option PR 6477 named is taken: a surface argument to `meet`, or an on-surface reader beside it, would be a second predicate for one fact and would extend C5. This elaborates `[one-way.readings]` and C5 as written, and lands without Ev.

**Premise correction.** The hand rows do not decide "through the on-surface premise". `A ∩ B = A ∩ P_B` is a set identity: it changes the form of the candidate generator, not what the band resolves. One designer reproduced both reds on `meet` itself, in both argument orders:
- **Slim lune.** The second leg (a parallel tilted `off` from the equator) against the equatorial arc. The arc's plane is ≈6e-4 away, a plain miss. `meet` escalates `curve_pair_pose_swing` (swing 1.8e-6 … 8.7e-6, in the gap) before it reads the offset. The rows read the extremes `c0 ± A1`, which decide the miss whatever the swing reads.
- **Tiny cap.** A great-circle ray against the rim. `meet(ray, rim)` escalates `curve_pair_pose_extreme`: the ray's height above the rim's plane peaks at ~4e-9, in the gap. `meet(rim, ray)` decides both crossings. The rows read the edge over the leg's plane.

So `meet` loses only by its own decision order and its fixed parametrization.

**Final state.**
1. **`curve_pair::pose::conic_conic`: the parallel argument runs first, whatever the swing reads.** This is the line arms' own rule (commit 5d1b24e1fa). For each conic, `|c0| − swing − noise` decided Positive gives `Pose::Apart`. Only past that screen does the swing route: definite → transverse; zero → coplanar (unchanged); in the gap → escalate, which is then the honest answer.
2. **`transverse` reads the harmonic of the conic that crosses the other's plane less obliquely.** The choice is made by arithmetic before any decision: the larger `−lo·hi / r²`, with `r` the larger semi-axis. It is one method whose parametrization is a formula, the same kind of choice the torus door already makes (`bool_torus_region_family`). It is not a second reading reached because the first declined. `meet(a, b)` and `meet(b, a)` then agree.
3. **The four region `landings` read each leg against each edge through `meet`**, as the reverted attempt did: `Landing` from `Meeting`, and a shared run through `Meetings::shared`.
   - The hand rows go: the `circle_off_plane` crossings, the collinear test, the component rows, `FirstHarmonic` as the region doors use it, and the nappe/meridian/oval screens.
   - An escalation sets the path aside; a touch grazes. There is no fallback to any row.
   - Circle × spiric pairs on the torus go to `meet`'s certified walk. If they regress (budget, `Unsettled`), "conic against a planar curve as a closed arm" is an `[ev]` fork, because it changes C5's table.

**Rows to add:** an order-symmetry row (`meet(a, b)` ≡ `meet(b, a)` over the `meet_rows` fixtures); the slim lune's equator-against-tilted-parallel pair, which reads `Apart`; the tiny cap's ray × rim pair in both orders; and a torus meridian × parallel row near the tube's top circle. One designer's probe is at `~/.local/share/cad-work/oc-land-designer-a/oc_probe.rs` and can seed these.

Also: rename `Pose::Parallel` where it means two conics apart across a plane. Re-run every `meet` consumer's slow set (the boundary pass, `census`, `census/curved`, `ring_path`), since near-parallel conic pairs may move from an escalation to a decided `Apart`.


## The off-surface fork (2026-11-06): first reports

Draw: bytes 145 and 34, so two designers, recorded on `analysis/design-fork/onecopy-landings-off-surface`. The question: PR 6491's two 1e-12 reds (the far ray's leg 1.2e-10 off a cylinder; the skew pair at Interval), and the cost through `meet`.

- **A** (likely; did not reject the framing; no ratified text). Keep `meet`, and build every leg on the surface from `Surface::chart_point`'s foot, starting at a representative midpoint of the foot's enclosure. A `ChartPoint` type on the leg constructors is what makes the next instance land right. A's probe greens both reds. The cost is `meet`'s per-call cost and must land with or before this.
- **B** (likely; rejected the framing; proposes one clarifying sentence for Ev in `[one-way.readings]` or C5). Don't route through `meet`. A leg and an edge on one surface meet as a crossing of the leg's plane: C5's curve × plane door plus a per-door component reading, written once in `region::landings`. A co-surface 3D gap is identically zero, so deciding it is ill-conditioned. This is main's cost. A co-surface arm in `curve_pair` could follow once a second consumer exists.

They disagree on the final state. Reconciliation round 1 is dispatched.

## Decided (2026-11-06): co-surface landings read a plane section, not a 3D gap

Reconciled in one round, and the designers converged. A withdrew `meet` after measuring it: a leg built on the surface against a ruling escalates at Interval at ε 1e-12 once the coordinates or the radius near 1e3 m, which is inside the admitted box, because the enclosure's gap is about 3.4e-15 × scale.

**The premise correction.** A leg and an edge of one face lie on one surface, so their 3D gap is identically zero in the model. A decision on it (`Span::contact`'s Zero) is decided nowhere under `[simple.conditioned]`. Whatever is read is the construction's rounding: the far ray's 1.2e-10 is ulp(10⁶), and the skew pair's [0, 1.79e-12] is the enclosure's width.

The well-conditioned reading is the crossing of the leg's plane, which `[one-way.readings]` lists as "a curve's crossings of a surface" and C5 holds as `Door::PlaneCrossing`. This is the same harmonic generator `meet::transverse` uses, with a component stage in place of the gap stage. So it is not a second reading of one meeting. The first Decided section's set identity holds only for legs the door builds on the surface, and even there it does not make the 3D gap well-posed.

**Final state, for PR 6491:**
1. **One `region::landings`** over all four doors, keeping the branch's skeleton:
   - `Legs::landings` deleted;
   - `Course::span`;
   - `End::open`;
   - the shared run read as `Leg::along`.
   It reads each edge's span against the leg's plane through `curve_face`'s plane door, generalised in two ways:
   - it reports a root within the band of a span end, where today it drops one;
   - it reads a line's affine root.
   Existing callers' outcomes must not move.
2. **The component** (which section curve of the plane the root is on) is read through the chart channels (`geom::ChartChannels::read`), with each door owning only its sign row, as `SIDE` does. `region::polar` retires.
3. **The `ChartPoint` entry.** The door reads `p` once through `Surface::chart_point`. The pre-pass and `on_boundary` read the foot, and legs are built only from a `ChartPoint`, never from a `Point3`. This also fixes `on_boundary` reading `p` in 3D while the legs read its foot.
4. **The torus's orientation choice** stays main's formula, a choice by arithmetic.
5. **No representative midpoint.** On the plane route, p's width moves only the root, which is read in metres.

Cost returns to main's: one closed form per (leg, edge) pair.

**What follows, as its own rows:**
- A co-surface arm in `geom_brep::curve_pair` (an `OnSurface` / `Section` type) as the one home once a second consumer exists, for example the sphere cut-in. It extends C5, so it is `[ev]`.
- The `[ev]` clarifying sentence for `[one-way.readings]` or C5: co-surface carriers meet as a crossing of a plane section, never as a 3D gap.
- `meet`'s per-call cost at Interval (5–100 ms), on its real consumers.
- The two conic-plane spellings, which are `work/germ/circle-plane-first-harmonic-has-three-hand-built-copies.md`.
- The far start's `q + d·t` from 10⁶ m in `solid_contain` and `side_reader`.

## Implemented (PR 6491)

Every item above is implemented as written but one:
- **Item 4, the torus's orientation choice, is no longer a choice.** On the plane door, all three of main's `bool_torus_region_family` arms read a circle edge across the meridian leg's plane.
  - The "parallel off the rims" arm placed the edge's point on the leg's half-plane, which is the root of that same reading.
  - Reading the meridian across a parallel's plane instead touches within about `√(2·zero/r)` of the top or bottom circle, where that plane is tangent to the tube. The review's M4 row, `a_meridian_meets_a_parallel_by_the_top_circle_once`, at `v = π/2 ± 3e-5`, reads `Graze` that way.
  - So a meridian leg reads every circle edge across its own plane, a parallel leg reads every edge's plane, and an oval's plane is read by every leg. `bool_torus_region_family` leaves the roster.
