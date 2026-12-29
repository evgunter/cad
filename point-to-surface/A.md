# Designer A: a point's distance to a surface, and who reads it

Read on `honeone/cone-is-one-nappe` at `a67cb29604`. Small numeric scripts were run (marked *run*). No kernel code was built or run.

## Recommendation

**A point's distance to a surface is the distance to the nearest point of the locus that the surface stores. There is one such length for every kind, in one place in `geom`, and every decision about the point reads it. The implicit residual is an equation to solve, and no decision reads it as a length.** (sure)

Three parts:

1. **One meaning, every kind.** The locus is what `[surfaces]` stores: one sheet of a spindle, half of a cone, and a spline over its domain, ending at its boundary. The distance is signed where the surface parts space in two (every analytic kind) and unsigned for a spline.
2. **A method that does not reach the length says so in its answer.** The reading returns two lengths that hold the distance, `least ≤ d ≤ most`, equal where the kind has a closed form. "On" is decided on `most`, "off" on `least`; if neither decides, it refuses. So a reader is never handed a one-sided number under the name "distance", and need not know the kind.
3. **The residual keeps one job.** Root finders need it, because along a line or conic it is a polynomial and the distance is not. It becomes a type that no `Margin` door accepts. A solver finds *where*; the distance there says *whether*.

**Why.** ε is a pointwise length (`[intrinsic.epsilon]`), and a face is right when its points are within ε of the surface it names. Only the distance to that surface states this. Everything else in use today is a proxy (`[intrinsic.meaning]`) that agrees with it near most surfaces and not at all of them. Curves already work this way: `Curve3::on_carrier` decides on by a gap at a foot and off by a lower bound. Surfaces have no counterpart.

## Is it a question for Ev?

- Parts 1 and 2 mostly follow from ratified text (`[one-way.readings]`, `[intrinsic.epsilon]`, one nappe in PR 10985). I see no coherent rival to them.
- What changes ratified text is the word "residual" in `[one-way.readings]`. It lists a residual among the readings of a carrier and a point, which licenses deciding on it. That needs Ev, as one yes/no question. The sentence came from PR 5083. Ev approved that PR as a whole ("sounds good!"), and the comment is about derivation against pinning by test, not about residuals.
- The geom-brep README bullet "A surface with no signed distance is given none" also goes. By blame it was written in three later commits. I did not look for a ratification.

## Corrections to the premise

- **The parted forms are not just "exact against linearized".** Newer kinds have more. An elliptic cylinder is read by its residual (`contain`, `solid_contain`, `face_normal`, `reduce`), by a floor (`chart_distance`, `census::off_surface`), and by a found foot (`carrier_distance::foot`). A spheroid is read by its residual (`reduce`, `vtxfac`, `certify`, `off_surface`) and by the distance to one of its points, an upper bound (`contain`, `solid_contain`, `face_normal`, `chart_distance`). So adding kinds multiplies the forms, and the fix has to be a rule about bounds rather than a ruling for exact forms.
- **`offset_axial::surface_residual` no longer answers zero.** It answers poison for the kinds it lacks. The row is out of date there.
- **The spindle.** `implicit_residual` vanishes on the stored sheet only, so readers do not disagree on the *point set*. They disagree on the *length* past an apex, where the circle's nearest point is on the other sheet. Just past the tip the circle's form reads `s·δ` for a true `δ`, with `s = √(1 − R²/r²)`, the sine of the tip's half-angle. On a fat lemon that is a mild factor. On a slender one it flips the verdict (example below).
- **`geom::sheet_distance` says that a signed sheet distance is impossible** because it "would change sign" at the apex. That is wrong. Past the ray through an apex, a point with `ρ ≥ 0` is always outside a lemon and always inside an apple. So the circle's sign with the sheet's length is the signed distance. *Run*: it agrees with brute force to the sampling error (2e-6), and is 1-Lipschitz over 1.6 million random pairs, on two lemons and two apples.
- **"The distance is a quartic's root, so it is not solved for" is a choice, not an obstacle.** The point-to-ellipse distance is the root of a monotone function of one unknown, bracketed in closed form, so bisection always reaches it. *Run*: right to the check's resolution on five points, including on a 20:1 ellipse's medial axis, where today's four moves give up. Both stretched quadrics reduce to that one plane problem.
- **"Decided twice"** is narrower since PR 10706: a vertex decided on is no longer re-decided in `contain`. One read *in band* still is. A settled one now rests wholly on the residual, which makes the residual's errors matter more.

## Worked example

A lemon with `R/r = −0.996` (tip half-angle 5.1°), `r = 1 m`, ε = 1 µm, K = 10. A vertex stands on the axis 11 µm past the tip. Its nearest surface point is the tip, so it is 11ε off: definitely off.

- *Today*: the residual reads 0.98 µm (*run*: 0.983ε), so the boolean's vertex reading calls it on the surface. `contain`, asked about the same point afresh, reads 11 µm and calls it off. The two are opposite definite answers.
- *Proposed*: every step reads 11 µm.

The mild case is a sphere, cylinder or torus of radius `r`. The residual is `d + d²/2r`, so a point 0.998ε outside a ball of radius 100ε reads 1.003ε and refuses.

## What each kind answers

| Kind | The distance | Means |
|---|---|---|
| Plane, sphere, cylinder, ring torus | signed, closed form | as today in `carrier_distance::distance` |
| Cone | to the half-cone, apex included; signed (behind the apex is outside) | `√(e² + min(s,0)²)`, `e` the elevation off the generator, `s` the height along it |
| Spindle sheet | to the sheet, apexes included; signed | `sheet_distance`, with the circle's sign |
| Spheroid, elliptic cylinder | signed; one plane point-to-ellipse problem | found to rounding, `least` and `most` its proven sides; today's bounds serve until then |
| `Nurbs` | to the patch, boundary included; unsigned | `most` from a foot, `least` from a walk over the patch |
| `Approx` | to the stored fit. How far the fit lies from what it approximates is the face's claim and is not added in | as `Nurbs` |

- **The foot and normal are a separate answer** that may be absent: at a cone's or sheet's apex there is a nearest point and no normal, and on a medial axis there are several nearest points. The length exists at all of them.
- **A spline has no side in general**, since a patch with a boundary does not part space. A reader that wants one asks at the foot, and gets "none" where the foot is on the patch's edge.
- **No kind is missing**, so there is no `None`, zero or poison arm. What remains is a search reaching its cap, which `[failure]` already types.

## What each reader takes

| The reader claims | Takes | Sites |
|---|---|---|
| The point is on the surface, or off it and on which side | the decision, `on_carrier`: on if `most` is within the zero, off if `least` is past the band | `reduce`, `vtxfac`, `slit`, `contain`, `solid_contain`, `face_normal`, `held`, `one_record`, `contact_verify`, `read_cover_side`, `offset_axial`, `end_root`, `walk`, `variety` |
| A sample of a stored curve is within ε | `most` | `certify`, `attach`, `pcurve_cache` incidence (which claims off on `least`), `recognize` (which only refutes, so `least`) |
| Nothing of the surface is nearer than x (clearance, cull) | `least` | `blend::reach`, `clearance::part_distance`, `pose::culled` |
| Where a curve meets the surface | the residual, as an equation | `circle_torus`, `conic_quadric`, `ssi`, `offset_derive`'s Newton steps, but not its last check |
| Anything about a box or an extent | the covers, whose bounds bound *this* length | `cover`, `within_band` |

- The whole circle of a spindle stays valid in a cover as a **floor**, since the sheet is part of it. It cannot show "on", nor be a clearance's `most`.
- PR 7948 fits: its *stand-off* `f(p)` is this distance. It says which points prove a claim over an extent; this says what is read at each point.
- **Solvers lose nothing.** On a sphere, cylinder or torus tube the distance is an increasing function of the residual `F`: `d = 2F/(1 + √(1 + 2F/r))`, with no cancellation. So an extremum of one along a curve is an extremum of the other, and a solver converts at the point it found. (sure of the algebra)

## Proposed text

In `[one-way.readings]`, "its residual, distance, foot and chart coordinates" becomes "its distance, foot and chart coordinates", and after the paragraph on **One**:

> **A point's distance to a carrier is to the nearest point of the locus that the carrier stores.** Every decision about where a point lies reads that length. A method that only bounds it says from which side: *on* rests on a bound from above, *off* on one from below. A carrier's implicit form is an equation to solve. It is not a length, and nothing is decided on its size.

It states no kinds, so a new kind owes the same thing by the rule. In the geom-brep README, the "no signed distance" bullet becomes a pointer to it. *Not yet* marks go beside it for the stretched quadrics and the sites still on the residual.

## Alternatives, as final states

- **B. The residual is the one form, everywhere.** One function, smooth, no root. Lost: it is not a length. It misreads the band by `ε/2r` on small radii, by `1/s` past a spindle's tip and a cone's apex, and by an unbounded factor inside a flat spheroid; splines have none. ε would mean something different on each kind.
- **C. Exact where closed, typed refusal elsewhere** (`carrier_distance::distance` today, made total). Honest and simple. Lost: a point on a spheroid or spline still has to be placed, so each reader needs a second route for those kinds. That is how today's four forms arose.
- **D. Exact for every analytic kind; a separate reading for splines.** The nearest rival, and what the analytic arms become once the ellipse is solved. Lost narrowly: a box scalar and a spline still give two bounds, so the split would be made by each reader rather than once. If Ev prefers it, D is reachable from A by narrowing a type, and A from D by rewriting readers.
- **E. The spindle's whole circle, and keep the sheet for `contain`.** Lost: PR 10985 settled the same shape for the cone, and the example above is its cost.
- **F. Leave the forms; argue each site safe to first order.** This is the SELECT row's second option. Lost: the argument is about small `ε/r`, fails at a tip, and has to be made again at each new site.

**What A leaves possible that should not be:** a reader can take `least` where it needs `most`. The decision door removes that for on/off, which is most sites; a clearance or certificate still chooses by name. Reversible: yes. Nothing stored changes.

**The bounds' own cost:** where `least < most`, points between the two at the band's edge refuse where an exact length would decide. For a spheroid that is within a thirtieth of ε (from `to_spheroid`'s docs). It disappears when the ellipse is solved.

## Confidence

- Sure: the definition, the signs, residual ≠ length, the spindle example.
- Likely: the bracketed pair as the return type (over D); the residual as a type of its own, where I did not list every call that would need its bare value; the ellipse solve at `Interval` and `Dual`, which needs the README's door for a proposed value (DL5.2).
- Not decided here, and not for Ev: the arithmetic spelling (`radius_gap` against a plain difference). It belongs inside the one function (BOXFINISH).

## For the orchestrator

- **Order:** the reading in `geom` first, taking in `elliptic_wall::nearest`, `to_spheroid`, `off_spheroid`, `sheet_distance` and `cone_elevation`; then the deciders; then the residual's type, which makes the compiler find what is left. The cone arm is the one-nappe unit's formula, so land after it or share it.
- SELECT's row closes with this one: it needs the same edit at the same sites. Give both one owner.
- I read the main deciders in the tree. For the other sites I relied on your census and a grep. I did not trace whether the spindle example's body reaches the boolean through a public verb.

**Defects off the question** (by reading, none reproduced; `work.py territory` named no owner for these paths, so please place them):
1. `sweep/src/blend/reach.rs`, `walls_near`: a wall with no `surface_distance` is skipped by `continue`, so a corner beside a spindle, spheroid, elliptic or spline wall is bounded without it and nothing says so. Whether an earlier door refuses those walls is unchecked. Blend's owner.
2. Same file, `Bound::at`: a missing distance reads as `0`. Unreachable today (`weighted` and `walls_near` both filter first), so it should be `unreachable!` or a type that holds only surfaces with a distance. It goes away under this proposal.
3. `geom/src/surfaces.rs`, `sheet_distance`'s doc: the claim that a signed distance would change sign at the apex is false.
4. `geom-brep/src/curve_face/carrier_distance.rs`, `height`'s doc: a spheroid's `Nearest` sets `least` to an upper bound, against that field's own contract ("nothing of the surface is nearer than its size"). A clearance read from it is up to a thirtieth too large. OVOID or SPLICE.
