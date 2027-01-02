---
id: projected-hull-bounds-are-operands-of-t-arithmetic
kind: issue
title: The projected and spline-incidence hull bounds enter T arithmetic as operands, not as a decision's allowance
status: closed
opened: 2026-11-20
priority: P2
cost: M
closed: 2026-12-25
pr: 10923
---

**What is `PcurveCertificate::envelope`, a bound or a measured value?** On
a stored net, check 4's envelope is a certified bound: a hull bound is a
term of it, and a divisor and a factor of others. The field that holds it
is `T`, since the closed-form lanes put a true `T` there, a value the
scalar computed. So the net lanes lift an `f64` bound into `T` and compute
with it, which DL5.2 (`crates/geom-core/README.md`) does not allow and no
margin door spells. Either the envelope is a bound on every lane (an
`f64`, which the closed-form lanes fill by reading a bracket), or a margin
door carries a bound through more than one operation. The second is the
question of
[lever-arms-read-as-f64-bounds-still-enter-lever-t](lever-arms-read-as-f64-bounds-still-enter-lever-t.md)
as well. No body is wrong today: at `Sym` the lifted bound is an unknown,
and proves nothing.

Found building `a-bound-to-decide-against-never-becomes-a-t` (DL5.2, `crates/geom-core/README.md`).

## What

Eight sites are left. Seven are in
`crates/geom-brep/src/pcurve_cache/projected.rs`: `axial_floor` (three, a
cone part's `z` bracket), `net_incidence_past` (two, a part's `|f|` and
its least `ρ`), `part_reach_of` and `apex_reading`. The eighth is
`crates/geom-brep/src/pcurve_cache.rs`'s `fitted_lane`, a fitted image's
whole envelope: `ssi::certify::hull_limb` decides it as a bound and hands
it back as an `f64`, and the field it goes to is `T`.

## What would move them

The arithmetic is certification arithmetic over `f64` brackets: it can run at `Interval` (`Meters<Interval>` already exists for `SpanHull::meters`) with the twin's radii read as brackets, returning `f64` bounds, which the callers decide through `Margin::bound` / `Margin::less`. That reads brackets of the twin's scalars, which is the marker-bound unit's ground (`certification-interiors-are-closed-to-a-dual-by-a-marker-bound`): these interiors are dual-free once it lands, so the lift is wrong only at `Sym`, where it is an unknown and proves nothing it should not.

## The spline-incidence bullet is gone (2026-12-11, `oneround/spline-drift`)

`spline_incidence`'s `Net::floor` no longer lifts a cut bound: under
`[simple.conditioned]` the cell's cut is well conditioned and its floor is
the box or slab gap at every scalar, with no read or cut charge and no
`T::from_computed` (`topo`'s `Patch::floor` likewise). What is left of
this row is `pcurve_cache/projected.rs`.


## Measured, 2026-12-23: the route holds for limb 2 and not for check 4

Read on main at `ad43d286`. Nothing was built. All 13 sites are still
there, in `crates/geom-brep/src/pcurve_cache/projected.rs`. They fall
into three groups by who reaches them, and the row's route ("run it at
`Interval`, hand back `f64` bounds, decide through the `Margin` doors")
fits the first two.

**1. Reached at `Interval` only in production (2 markers):**
`sheet_apex_reach`, `sheet_at_height`. Their one caller is
`Meters::certified`, whose one production caller is `part_bound`, on
`Meters<Interval>`. The generic `S` is what makes them sites. Written on
`Meters<Interval>` the lift is an exact embed. The rows that call
`certified` at `f64` (`envelope_lemma_fuzz/projected.rs`) would move to
`Interval`.

**2. Limb 2's (3 markers):** `offset_rounds` (`Offset::Miss`'s floor),
`apex_part`, and `over_at`'s spindle arm, which check 4 never reaches
(it refuses a sheet). Here the bound *is* read twice:
`SpanHull::meters` is each part's reading in certification arithmetic
(`part_bound`), the rounds stop on its sup, and then `net_incidence`
computes the same parts again at `T` and that second number is decided.

The two were compared part by part, with a temporary print in
`net_incidence_past`. The sample is not the whole suite: the first 480
or so of `geom-brep`'s 3,885 tests, then 417 of the 456 whose names
suggest this code (413 passed; the other 4 were still running when the
run was cut off at 110 s), and the 19 tests of `sweep`'s
`the_football_revolves`, which passed. No `topo` test was run:

| Limb 2 parts | `meters` against the `T` reading |
|---|---|
| `f64`, about 117,600 in `geom-brep` | never below it. Largest excess `1.7e-7` of the band's zero, and `4.9e-5` of the reading; every relative excess past `1e-12` is a sheet's |
| `Interval`, about 21,400 in `geom-brep` | equal to its upper end, bit for bit |
| `f64`, about 18,900 in `sweep` | below it on 10 sheet parts, by at most `3.4e-5` of the band's zero: `certified` takes the least of three readings, `net_incidence` the lever's |
| `Interval`, about 7,100 in `sweep` | equal to its upper end |

About 13,900 levers did not decide positive and took a fallback. The
sample held no part where that moved a verdict, and random cones beside
their apex do (below, "What limb 2's bound moved"). `Offset` can hold
`f64` bounds read off `SpanHull::meters`, decided by `Margin::bound`. Two
things come with it:

- `net_incidence` escalates a lever in the band at
  `pcurve_projected_lever`. Limb 2 would stop taking that decision. Off
  the cone and the sheet (a torus) an escalated or refused lever refuses
  the limb, where `part_bound` takes any lever whose lower end is
  positive. It is a verdict that can move.
- `ssi::certify::analytic_limbs` returns the bound into
  `SsiCertificate::hull_sup: T`, so the lift would only move there until
  `certificate-bound-fields-hold-limb-bounds-as-t` lands. That row goes
  first, or with it.

**3. Check 4's (8 markers):** `net_incidence`'s three, `axial_floor`'s
three (a cone's lever, through `over`; limb 2 shares these six),
`part_reach_of` and `apex_reading`. **This is the lever door's
question** (`lever-arms-read-as-f64-bounds-still-enter-lever-t`), so the
unit stopped here. The per-part incidence is `SpanHull::meters` again
(at `f64` within `2e-15` of the reading, at `Interval` equal, but for
two readings of a row that edits its hull), so the bound
can stay `f64` up to `projected_envelope`. There it has to enter
arithmetic whose other operands are honestly `T` (`d`, the stored net's
gap from its twin; the chart's scalars; the chart box's `v` reach):

- the envelope is a sum, `EnvelopeTerms::total`, decided by
  `envelope_verdict` as `Margin::of`: frame, incidence, fidelity,
  placement. One additive bound could ride as `Margin::less`;
- the bound is also in the fidelity terms, not additively:
  `r/(r − incidence − d)` on a cylinder and a sphere, two such quotients
  on a torus, and a third in its tube drift; on a cone
  `(v_reach + d)·|sin α|/(ρ_lo − d)` and `drift·(v_reach + incidence +
  d)`; and with an apex end `(ρ_hi·s + z_hi·c + d)/(ρ_lo − d)` times
  `d`. No allowance on one margin spells these;
- the total is stored: `PcurveCertificate::envelope: T`. In `topo`,
  `props::quad_lane` reads it mostly by its bracket and
  `clearance::measured_allowance` folds it at `T`. The edge certificate
  folds it into its own `T` bounds (`certify::stated_bound`,
  `PlaneNurbsIncidence::hull_sup`).

Two ways out, neither settled by the ratified text:

- check 4 of a *net* runs whole at `Interval`, as its hull does. It has
  the fitted door in hand, and that door already crosses the image and
  the twin. The envelope is then a bound, decided by `Margin::bound`,
  and `PcurveCertificate::envelope` an `f64`. This changes a public
  field on every lane's certificate, and the closed-form lanes, whose
  terms are honestly `T`, would read a bracket to fill it. At `Sym` a
  net's envelope already has an unknown in it and proves nothing by
  identity;
- a margin door that carries a bound through more than one operation,
  which is the lever door grown.

**A split that is ready to build:** groups 1 and 2 as one unit, after or
with `certificate-bound-fields-hold-limb-bounds-as-t`, and group 3 as
the design question above.

## Groups 1 and 2 are built, 2026-12-23

Limb 2 decides its hull bounds as `f64`s (`projected::Offset`), read off
`SpanHull::meters`, and the sheet's readings are `Meters<Interval>`'s
own. It takes no lever decision any more. The least-`ρ` ceiling that
`net_incidence_past` lifted went with limb 2, its one reader, so group 3
is seven sites and not eight. `fitted_lane` joined it when
`certificate-bound-fields-hold-limb-bounds-as-t` was built.

### What limb 2's bound moved

The same 3,602 random readings on both trees (ring tori, sheets and cones
by their thin levers, `1e-12 ≤ ε ≤ 1e-5`, both loci):

- **Refused to certified: 143.** 119 are cones (69 at the Carrier locus,
  50 at the Face, one pose of them the PR's reviewer's), whose lever is
  in the band. The old reading took `√|f|` there, and the lever divides
  now: half-angle 0.0473, a ruling `1.67e-7` off over `[0, 0.367]`, ε
  `4.5e-7`, was `1.20e-6` and is `4.3e-7`. 24 are ring tori: 18
  whose lever is in the band, which escalated, and 6 whose lever is under
  the band's zero, which refused as `SectorRefused { Lever }`.
- **Certified to refused: none.**
- **A nappe's recorded bound is looser** where its lever varies much over
  a part, by up to 1,120 times where both certify. Two causes. `|f|`'s sup
  over the lever's floor is loose there, where `√|f|` divides by nothing;
  but on a part that reaches past the apex `√|f|` can be the distance to
  the other nappe, and no bound on this one's. On a part that stays on its
  nappe it is a bound, and the lesser of the two would be too. And a first, coarser reading that clears is now taken,
  where a lever in the band used to set it aside for the full rounds: a
  ring torus's bound went from `1.6e-12` to `1.2e-6` that way, at an ε of
  `9.0e-6`, under one and the same formula.

A refused nappe could be told as metres off by the first cause, until its
reading took the least of three bounds:
`work/oneround/a-nappe-parts-bound-beside-its-apex-is-its-form-over-its-least-lever.md`.

## Weighed, 2026-12-24: the envelope is a bound, on every lane

`PcurveCertificate::envelope` becomes an `f64`: the end that was decided. Its
arithmetic runs at the run's scalar, in `Held<T>` where a hull bound takes part
([the lever row](lever-arms-read-as-f64-bounds-still-enter-lever-t.md) builds
the type), and not at `Interval`: over a parameter box a lane computes at the
pair (DESIGN `[scalars]`, PR 8421). Measured at `Sym<Interval>` over a box:
`d = |stored − twin|` is as wide as the box by the plain bracket and zero through
the read door, and with the bounds as readable numbers check 4 certifies up to a
box of 1e-1 where today it refuses from 1e-4. An envelope passes or is open, and
never fails ([the row](an-upper-bound-past-the-band-is-told-as-a-definite-refusal.md)).

Waits on both.

## Group 3 is built, 2026-12-25

`PcurveCertificate::envelope` is an `f64` on every lane. A term that a
hull bound goes into is computed in `Held<T>`, and one that no bound goes
into at `T`; the total is decided through `Margin::held`, and the record
holds an upper end of what was decided, no more than the band's zero. The six marks in `projected.rs` and
the one in `fitted_lane` are gone, so no site of this row is left. One new
re-entry is owed to a row of its own,
`a-measured-chart-window-is-widened-at-t-by-an-f64-bound`.

**`projected_envelope` is reached at a dual**, by a circle's and a line's
image through the pair's door on the value channel, so it is not bounded
`T: Certifies` as the unit's brief asked. A dual meets no false tangent
there: a hull's bound never becomes a `T`.

### Check 4 at `Sym<Interval>` over a box of width `w`

The quarter and the bulge of `by_turn_rows`, at the band `1e-3 / 1e-2`.
At rest the quarter's envelope is `2.794e-4` and the bulge's `4.847e-5`.
*Before* is `38d2e339d`, which has neither this change nor
`a-bound-answers-the-side-it-bounds`.

| what moves by `w` | `w` | before: quarter, bulge | now: quarter, bulge |
| --- | --- | --- | --- |
| the carrier, along the chart's axis | `1e-6` | `2.804e-4`, `4.947e-5` | at rest's, to `1e-9` of it |
| | `1e-5` | `2.894e-4`, `5.847e-5` | the same |
| | `1e-4` | `3.794e-4`, `1.485e-4` | the same |
| | `1e-3`, `1e-2`, `1e-1` | undecided | the same |
| the carrier and the chart together, across the axis | `1e-6` | `2.814e-4`, `5.046e-5` | `2.80e-4`, `4.95e-5` |
| | `1e-5` | `2.989e-4`, `6.837e-5` | `2.89e-4`, `5.84e-5` |
| | `1e-4` | `4.741e-4`, `2.475e-4` | `3.74e-4`, `1.47e-4` |
| | `1e-3` | undecided, and told as final | undecided, and a split may settle it |
| | `1e-2`, `1e-1` | `ResidualExceeded` | undecided, and a split may settle it |
| | `0.5`, `0.6`, `1`, `4` | `ResidualExceeded` | the same |

The first block is the case that the design's probe measured, and
`a_record_holds_the_end_its_check_decided_on` holds it. In the second the
width is the hull's own: `projected_hull_lane` reads a control's plain
bracket before check 4 has a term to compute.
`a_pair_translated_over_a_box_is_never_refused_as_a_miss` holds its last
lines to `1e-1`, by the two changes together. From `0.6` a part's floor, the
chart's radius less the hull's own width, is below zero:
`a_pair_over_a_box_wider_than_its_chart_is_never_refused_as_a_miss` holds that
it is undecided there too (`Margin::lower_bound`), and not a miss.

2026-12-26, PR 9980: a moving control's ends are now its read door's, so the
hull no longer reads a plain bracket, and the second block's pair certifies at
every width with its members' own envelope (`2.794e-4`, `4.847e-5`). The two
rows hold that, and hold the open question on a pair whose offset has no
expression.

## Closed by PR 10923 (2026-12-25)

No hull bound is an operand of `T` arithmetic: a term that one goes into is
computed in `Held<T>`, the total is decided as an upper bound, and
`PcurveCertificate::envelope` is an `f64` on every lane. All eight markers are
gone. The one re-entry that this made is
[a row of its own](a-measured-chart-window-is-widened-at-t-by-an-f64-bound.md),
and a closed form's sectors and levers, which still refuse where a floor formed
at `T` is below zero, are on
[the row of a margin less a bound](a-margin-less-a-bound-answers-the-side-the-bound-does-not-show.md).
