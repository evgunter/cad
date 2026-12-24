---
id: a-volume-relation-is-held-against-epsilon-as-a-mean-thickness
kind: issue
title: A volume is held against its limit as a mean thickness against ε, and the claim cannot state a tolerance
status: closed
opened: 2026-12-23
priority: P1
cost: M
closed: 2026-12-24
pr: 10159
---

`topo::props::settle::relation_step` decides `V ≤ b`, `V ≥ b`, and
through `contains_step` `lo ≤ V ≤ hi`, by holding `(b − V)/A` against the
band, `A` the measured surface's area. `contains_step` holds
`(hi − lo)/A` the same way. That quotient is how far the whole boundary
would have to move on average. It is not the distance of any point.

So a volume at its limit gets no answer, and neither does one that is
within ten times ε times the area of it.

**Settled by Ev on PR 10110 (2026-12-23)**: the claim states its own
volume tolerance (`docs/DESIGN.md` `[tolerance.measure]`), and nothing is
held against ε as a thickness.

## Done when

`docs/DESIGN.md` `[tolerance.measure]` is true of the volume door:

1. `Settle::AtMost` and `Settle::AtLeast` take a tolerance beside their
   bound, required, zero allowed and a negative one refused. `Contains`
   already states its room as its two ends. The Python door takes it too.
2. `settle::relation_step` and `contains_step` widen the enclosure by a
   bound on what a move of less than ε can change, and read the widened
   enclosure as a sign is read: with no band, no `Margin::over_lever` and
   no division by the area. What `ε·A` leaves out is bounded and not
   dropped, by the sum over faces and edges below: no multiple of `ε·A`
   bounds it. The area's upper end is the one that is read.
3. An undecided claim says which it is: the model does not fix the volume
   finely enough, with the least tolerance that it would hold at (and the
   ε that would do instead), or the refinement stopped first, as today.
4. The empty body is answered (its area is zero, and today's quotient is
   poisoned), and a containment whose ends are reversed is refused by
   comparing the two numbers, with no area in it.
5. `volume_holds` and the other tests that widen a claim by `2·K·ε·A` by
   hand state the tolerance instead.

The document has no volume yet
(`a-mass-property-cannot-be-measured-in-a-document`, ATREST). When it has
one, its assertion carries the tolerance as a third variable
(`docs/ERROR-DESIGN.md` E10) and the GUI offers a default that its user
sets.

Found by the census on
`a-mean-width-or-thickness-is-not-a-distance-margin` (2026-12-23), which
leaves these two sites out.

## No multiple of ε·A bounds the change (2026-12-23), before any build

**What has to be bounded.** Moving the boundary's points by less than ε
moves no point that is ε or more from the boundary across it (the straight
path from each point to where it goes stays clear of it, so the winding
there stands). So the volume changes by at most the volume of the points
within ε of the boundary, on the outside for a gain and on the inside for
a loss. On a convex body the outside part is exact: moves come as near to
it as one likes. It is `ε·A + ε²·M + (4π/3)·ε³`, with `M` half the sum
over edges of length times turning angle, plus the faces' mean curvature.

**`ε·A·(1 + 2/K + 4/(3K²))` is a bound for two classes of body.** With
`r = K·ε/2`, it holds of

- a body that is a union of balls of radius `r` (the area of a parallel
  surface grows no faster than the square of the distance, Kneser), so of
  no body with a convex edge;
- a convex body, edges and all, that holds one ball of radius `r`
  (`M ≤ A/r` and `4π ≤ A/r²`, by mixed volumes).

A loss asks the same of the complement. "Two sides stand at least K·ε
apart" is not enough: a regular tetrahedron that wide holds a ball of
0.29·K·ε only, and changes by 1.246·ε·A where the candidate allows 1.213.

**The kernel accepts bodies outside both**, and no gate holds a body's
thickness to K·ε. The profile door does refuse a sheet or fin at 9ε and
takes it at 11ε. A body that comes by another way is not asked. Of 5,983
random tetrahedra past the candidate, with every edge at least 10ε long,
the at-rest gate accepted 2,893 (scratch code through `apex_pyramid_kept`,
not committed, ε 1e-9). The worst found is a hair, its apex at the origin
and its base, in units of ε:

    (-1.4154260437022297,  0.8223262762932554, -2376.9204985200877)
    (-1.2681871584473297, -0.507411687462427,    463.7732121274345)
    (-0.661703124032549,   0.49691023074721624, 2148.324493519963)

Its volume can change by 2.645·ε·A (2.641 ± 0.006 by a Monte Carlo count).
A thinner hair does worse, without limit. So no factor on `ε·A` is a
bound, and neither is any function of the volume and the area.

**The bound** (`geom_brep::boundary_move`, whose module docs argue it).
The nearest boundary point of a point within ε of the boundary lies inside
a face or on an edge, so the change is at most

    Σ faces ∫ dA ∫₀^ε |1 + t·κ₁|·|1 + t·κ₂| dt
      + Σ edges (π·ε²·length + (4π/3)·ε³)

with no assumption on the body, on either side. A vertex needs no term: in
a body at rest each ends an edge, whose tube holds its ball. A planar face
gives `ε·A` and nothing else. Past `ε·A` every term carries ε², so loose
upper ends do. The analytic kinds have closed forms (a cone's curvature has
no bound at the apex, and its integral has). A spline face's curvature is
not read, since its integral runs to infinity toward a degenerate corner:
the chart is cut into parts whose normals each stand within an angle θ of
one axis, which charge `ε·a/cos θ` and a tube round their borders, and a
part that touches a pole is held in a ball grown by ε.

## Closed by PR 10159 (2026-12-24)

`Settle::AtMost` and `AtLeast` take a tolerance, a volume, and `Contains` states its room as its two ends. A
claim is asked of every body that a move of the boundary's points by less than ε makes: the certified volume,
widened by a bound δ on what such a move changes (`geom_brep::boundary_move`), is read against the bound for
its sign alone. One that no narrower enclosure could decide is refused `Undetermined`, with δ, the least
tolerance that it would hold with to within an eighth of δ, and an ε that decides it, where one is found.

Left: at a dual a claim is its base's, and a predicate that is no claim still settles on the walk's own
enclosure (`work/oneround/a-volume-predicate-at-a-dual-settles-on-the-walks-own-enclosure.md`). On a spline face δ
is loose by up to some 15%, and by far more where neighbouring weights stand ten times apart
(`a-spline-with-weights-ten-times-apart-has-a-useless-volume-change.md`). That can turn an answer into
`Undetermined`, and never into a wrong one.
