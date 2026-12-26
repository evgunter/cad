---
id: lever-arms-read-as-f64-bounds-still-enter-lever-t
kind: issue
title: Lever arms read as f64 bounds still enter Lever<T>, where a door's other callers lever at a T arm
status: closed
opened: 2026-11-20
priority: P2
cost: M
closed: 2026-12-25
pr: 10934
---

Found building `a-bound-to-decide-against-never-becomes-a-t` (DL5.2, `crates/geom-core/README.md`: "a lever arm ... never becomes a `T`").

## What

Each of these is an arm read as an `f64` bound and lifted into a `Lever<T>`, because the door it is handed to levers at `Lever<T>` and has other callers whose arm is a genuine `T`:

- `editor-core/src/mate/value.rs` `Chart::read`: the bundle's `Arm` lifted for `RigidMotion::least_turn`. `least_turn` is also called at a sphere's `Lever::curvature_radius(radius)` (`topo::boolean::ops::recut_turn`), so its arm cannot become `Lever<f64>`.
- `geom_core::RigidMotion::least_turn_minted`: the conditioning `T::from_computed(reach_f) * chord - two * arm.length()`. The run's rounding reach is an `f64` (`Tol::rounding_reach`), and the margin sums two `T` terms, one scaled by it, which one allowance does not express.
- `topo::boolean::vtxfac`: `PierceLever::Within(T::from_computed(arm))`, a spline chart's certified arm, charged in the sector sagittas at `T`.
- `geom_brep::dihedral`: `Lever::curvature_radius(chart_arm(..).map_or_else(poison, T::from_computed))`, the lower arm of a two-sided `LeverBounds`.
- `geom_brep::extent`: `ExtentBall::from` an `f64` box (`T::from_computed(mid[k])`, `T::from_computed(half)`), the ball whose radius is the consumed extent's lever.

## What would move them

A lever door generic over where its arm comes from (an arm in `T`, or one read as an `f64` bound that the margin carries as `Margin::levered_at`'s allowance), so `least_turn` and the sector charges take either. `least_turn`'s conditioning then needs a margin of two terms, which is a second shape of allowance (`reach · chord − 2·arm` with the arm in `T`).

## The gate's entry, 2026-11-24

`editor-core/src/coincide/replay.rs` `swept_along`: `Lever::unsourced(<Lane as Real>::from_f64(hi(arm.length()).log2().ceil().exp2()))`, a pair's reach read as an `f64` bound, rounded up to a power of two and entered as a `T` arm. `from-f64-is-split-by-where-the-number-comes-from` lists it `owed` to this row in `scripts/gates/from-f64-sites.tsv` (the old list filed it as a constant).

## The pierce's two sites move, 2026-12-13

From `a-dual-pierces-a-spline-face-on-the-value-channel`. The two
`topo::boolean` sites this row named for a spline chart's arm
(`vtxfac.rs` `read_vertex_on_face`'s lever and `sectors.rs`
`charge_lever`, each `PierceLever::Within(T::from_computed(arm))`) are
gone: the arm is read on the chart's value view through
`geom_brep::ScalarLanes::chart_arm` and comes back at `T::Value`,
built at each concrete scalar: the `f64` itself, `Interval::from_f64`
(a `concrete` site: the arm is an exact `f64`), `Probe(arm)`, and a
dual forwards to its base. `Sym`'s impl still enters it through
`<Sym as Real>::from_computed`, an opaque unknown, marked `owed` to this
row in `crates/geom-brep/src/within_band.rs`: the one site of the
pierce's arm left here. The sector charges still compute with the arm
as a scalar (at the value scalar now), which is what this row's lever
door would change.

## A chart's normal turn over a span, 2026-12-15

From EMBEDSMOOTH's `a-spline-faces-smooth-edge-walk-carries-no-drift-bound`.
`geom_brep::WedgeWalk::bounded_by` enters how far a spline chart's unit
normal can turn over each span of a walk (`NurbsLane::window_normal_turn`,
an `f64` bound in radians: the cells' largest principal curvature times
the path the span's image boxes carry) through `T::from_computed`
(`face_turn`), because the margin it bounds is formed at `T` with the
stations' own readings (`x·(1 − Θ²/2) − |w⊥|·Θ − (Δn₊ + Δn₋)`, levered
at the stations' `T` arm), and sums with an analytic face's `T` turn.
One `Margin::less` allowance does not express a bound summed into a
margin read at `T`; this row's lever door would, with the turn carried
as the allowance.

## Check 4's envelope asks it too, 2026-12-23

A stored net's hull bound enters `projected_envelope` as a term, a divisor
and a factor, so a door that carried a bound through more than one
operation would answer it as well as this row.
[projected-hull-bounds-are-operands-of-t-arithmetic](projected-hull-bounds-are-operands-of-t-arithmetic.md)
has the terms, and the other way out: the envelope itself an `f64` bound.

## Weighed, 2026-12-24

What is computed from a bound is a bound: decided, or kept as an `f64`. Where
one meets several readings at the scalar it is held in a type of its own,
`Held<T>`, that leaves only as a margin or as an `f64` end. `least_turn`'s arm
is a `Lever<f64>`: no production caller passes one read at `T`, and the sphere's
radius named above is no caller any more. The rounding reach is a constant with
a typed door, not a bound. `swept_along`'s power of two is `levered_at`, or a
constant that the code chose if its proof at `Sym` needs a literal.

In work on `scalar/held-is-arithmetic-over-a-bound`.

## Each site, 2026-12-24

From `scalar/held-is-arithmetic-over-a-bound`. A bound that meets one
reading is an allowance of its margin; one that meets several is in
`geom_core::Held<T>`, arithmetic over `T::Value` that remembers a bound
went in and leaves only as a margin or an `f64` end.

| Site | The bound | Now |
|---|---|---|
| `RigidMotion::least_turn`, `least_turn_selected`, `turned_onto` | the turn's arm, against the pole chord and against the conditioning | `Lever<f64>`: `Margin::levered_at`, and `Margin::sign_of(..).less(..)` |
| `mate/value.rs` `Chart::read` | the bundle's arm | hands its `f64` arm on |
| `coincide/replay.rs` `swept_along` | a pair's reach | `Margin::levered_at`; the rounding to a power of two is gone with the lift, and no proof with it ([measured](a-bound-a-sym-identity-is-proved-over-has-no-allowance-spelling.md)) |
| `profile/src/sugar.rs` `arc_fillet_trims`, `least_turn_minted` | none: the run's rounding reach is a constant | `RoundingReach::at` |
| `curvature_arm.rs` `chart_arm_over`, `chart_curvature_arm` | a spline chart's arm | `Option<Lever<f64>>` |
| `dihedral.rs` `classify_seam`'s arm gate, `contact.rs` `LazyArm` | that arm, folded with readings and multiplied by a sine | `Held` |
| `edge_wedge.rs` `face_turn`, `WedgeWalk::carry` | a chart's normal turn, summed with a reading, less a reading, times an arm | `Held` |
| `within_band.rs` `ScalarLanes::chart_arm` at `Sym` | the pierce's arm | `f64` at every scalar |
| `bound_side.rs` `sagitta_charge`, `sectors.rs` `cut_ray` | that arm, a divisor, a factor and under a `min` | `Held`, from a `ChargeLever` that says whether its lever was read |

Where the text above is older than the code:

- `geom_brep::extent` has no ball made from an `f64` box: nothing there
  enters a `T` from an `f64` it read.
- The seam's lift was in `curvature_arm.rs`, and the pierce's in
  `ScalarLanes::chart_arm`.
- `scripts/gates/from-f64-sites.tsv` is gone; a site's marker is beside it.

Not covered here: check 4's envelope
([projected-hull-bounds-are-operands-of-t-arithmetic](projected-hull-bounds-are-operands-of-t-arithmetic.md))
and the volume's bracket ends
([volume-bracket-ends-are-t-fields-built-from-f64-bounds](volume-bracket-ends-are-t-fields-built-from-f64-bounds.md)).

## Closed by PR 10934 (2026-12-25)

As the table above says, site by site. The two that it left to other rows are
on main as well: the volume's bracket ends (PR 10920) and check 4's envelope
(PR 10923). No marker in the code names this row.
