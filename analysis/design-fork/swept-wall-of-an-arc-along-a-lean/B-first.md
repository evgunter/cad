# The wall a circular arc sweeps along a lean

## Recommendation

1. **The wall is a new analytic surface kind, the elliptic cylinder, and an extruded ellipse arc gets the same kind.** It is one question. (`sure` that it is one; `likely`, near sure, on the kind.)
2. **`extrude` rules every wall in its vector, and the "leans out of the normal" refusal goes away.** The door then refuses for thinness only. (`sure`)
3. **Whether a wall is a circular or an elliptic cylinder is a choice of form, so it never refuses in the sliver band**: a circular cylinder where one lies within ε, else an elliptic one. This departs from the spheroid's rule, and I would change that rule too. (`likely`; the one real fork)

**Why, in one paragraph.** Every straight sweep of a circle or an ellipse, at any lean, is a quadric cylinder. One cross-section (centre line, principal direction, two semi-axes) states it exactly. `[surfaces]` already says a swept quadric earns a kind, "so that a line meets it in a closed form and a plane cuts it in a curve kind that exists". This one passes literally: a line meets it in a quadratic, and a plane cuts it in an ellipse, a circle or rulings, all curve kinds today. So the kind applies the ratified rule; a NURBS wall would need that rule re-worded.

**Terms.** *Lean* θ: the angle between the vector and the sketch normal. *Right section*: the cut square to the rulings. `a ≥ b`: its semi-axes. *Rise*: the vector's component along the normal.

## Premise check

- **One question, not two (`sure`).** Project the profile curve along the vector. A circle of radius `r` gives semi-axes `r` and `r·cos θ`. An ellipse gives another ellipse, with `a'b' = ab·cos θ` (checked numerically). The set is closed: a 2:1 ellipse leaned 60° along its long axis has a *round* right section, so its wall is a `Cylinder`. The kind must therefore follow the locus, never the profile segment or the presence of a lean.
- **Two questions remain separate.** An extruded *spline* is `Nurbs`, as `[surfaces]` says. A leaned *tapering* wall (an elliptic cone) is also a quadric, but no door produces one, so it is not built.
- **The refusal's premise is wrong.** It treats a lean as a different operation. A leaned prism is the straight prism under a shear, an affine bijection for every nonzero rise. Validity, wall order, tangent joints and topology carry over; only the wall's kind changes.
- **`extrude-arc-walls-are-ruled-in-n-not-w` is the same defect.** The door gates the vector's in-plane *component* against ε, then builds line walls along the vector and arc walls along the normal. The quantity that matters is `a − b`, how far the wall is from round. Recommendation 2 closes that row.
- **No document can lean an extrusion.** editor-core's `ExtrudeVerb` takes `(depth, side)`. `Extrusion::Vector` has no use in `editor-core/src`, `verbs/src`, `pncad-py/src` or `viewer/src`. Retiring lily wall 3 reaches Rust callers only. "A normal verb refuses normal geometry" also needs an authored direction, and I found no row for that.
- **"Parity with the spheroid" (cut by a plane only) is too little here (`likely`).** The lily leaf is two arcs, so its two side edges are each a crossing of two elliptic cylinders with parallel rulings. At rest an edge between two surfaces is an `Intersection` with a structural selector. So parallel-ruling pairs are needed by the first body, not later.

## The design

**The kind.** `Surface::EllipticCylinder { frame, section }`:
- The frame's axis is the ruling and its `u_ref` the major direction. `section` is a witness holding `a > b` as `Size`s, decided once at the mint (`[sizes]`).
- Chart: `S(u, v) = origin + a·cos u·û + b·sin u·v̂ + v·axis`. `u` has period 2π, `v` is metres, and there are no singular points.
- `u` is the ellipse's eccentric angle. For a leaned circle that is the arc's own sketch angle up to a constant, and a rim's `v` is one harmonic, `r·sin θ·cos u` (checked numerically). So rims fit the existing `Pcurve::Harmonic` exactly and nothing is fitted.
- Store the right section, not the authored circle and vector. A cylinder has one right section but two families of circular ones, so "circle plus vector" would spell one surface several ways (`[one-way]`).
- A full circle's seam stands at the authored vertex, at some `u ≠ 0`, because `u_ref` is taken. That is allowed: a seam belongs to a face and is read through the chart (geom-brep README).

**The mint.** One function takes a planar conic (circle or ellipse) and a ruling direction, and returns the cylinder of whichever kind. Extrude, STEP import and any later straight sweep call it, so no door decides the kind again.

**Which readings are cheap, and why.** Two reductions cover them; build them as the two shared pieces, not per site.
- *Stretch across the axis* (what the spheroid uses) keeps incidence, plane and line sections, periods and tangency.
- *Project along the axis* turns metric questions into plane questions about one ellipse: point distance, curvature, and all parallel-ruling pairs. The tree has these: `ellipse_level_clearance` (a lower bound on distance) and the coplanar ellipse/circle/line rows of `curve_pair`. The spheroid has no such second reduction, so this kind goes further sooner.

| Reader | With the kind |
|---|---|
| Plane section | ellipse, circle, two rulings, a tangent ruling, or nothing. It must return `Circle` in the two circular directions: both caps are that case |
| Parallel-ruling walls (circular or elliptic) | rulings, from the coplanar conic pair. **Needed at first** |
| Other quadrics, torus | the existing march on two implicit surfaces, one arm at a time; typed `Unbuilt` until then |
| Projection, trimming, injectivity | closed form on a chart with no poles |
| Tier 3 embedding | clearance through the right section. The shear proves the walls do not cross, not that they stay ε apart (below) |
| Volume, area | volume closed form (base area × rise); area is an elliptic integral, so quadrature |
| Mesh | developable: chords in `u` only, sized by the largest curvature `a/b²` |
| STEP out | `SURFACE_OF_LINEAR_EXTRUSION` over the right-section `ELLIPSE`, exact (entity recalled, not checked) |
| STEP in | the same entity over a line, circle or ellipse, through the shared mint. **Needed**: `[tolerance.boundary]` says our own file imports. `a-surface-of-linear-extrusion-is-refused-at-import` (P2) becomes part of this |
| Fillet | rims refuse `Unbuilt`. A strut's fillet is a circular cylinder along the ruling, a later closed form |
| Shell, offset | an ellipse's offset is not an ellipse, so `Approx` later; `Unbuilt` until then |
| Merging faces on one surface | compare axis line, section and orientation as distances |

**The door.**
- One direction gate: the rise, decided against the band. Zero refuses as "no height" (`DegenerateExtrusion`), and in band refuses as today.
- `ObliqueExtrusion` and the obliquity reading are deleted. The `Distance` door keeps `Cylinder` by construction.
- **A direction in the sketch plane** sweeps no volume: a permanent typed refusal with the recourse "give the vector a component along the sketch normal". Not `Unbuilt`.
- **Nearly in the plane builds**, until something real is thinner than the tolerance. No maximum lean is needed. Lily wall 3 leans 82° (`a` ≈ 1.10, `b` ≈ 0.15) and is ordinary.
- What can become thin: `b = r·rise/|w|`, read by the section's witness, with the recourse "raise the vector or shorten its in-plane run"; the cap–wall wedge, read by the existing `SliverRim`; and the gap between two walls, which shrinks to as little as `cos θ` of its sketch value, read by the at-rest clearance.

## The fork inside it: a wall that is almost round

For a leaned circle `a − b = r(1 − cos θ)`. At ε = 1e-9 m and K = 10, `a − b` is in the sliver band for leans of about **0.026° to 0.081° at r = 1 cm** (0.08° to 0.26° at 1 mm).

- **A. Choice of form (recommended).** `a − b` Zero mints a `Cylinder` along the vector, within ε. In band and definite mint the elliptic cylinder, which is exact at every lean.
  - The cells are the same either way, which is `[verdicts.consumers]`' *lane choice*: "Zero takes the closed form; in band and definite take the general lane".
  - Ev-approved PR 9886 treats a revolve's cylinder-or-cone choice as such a choice of form, and `revolve-wall-kind-escalates-in-band` files the in-band refusal there as a defect. `Curve3::ellipse` likewise admits near-equal axes.
  - *Cost:* a circular and an elliptic cylinder can then lie within ε of each other (`a − b` up to about 2ε), so the coincidence reading must answer across the two kinds and never read "different kinds" as "different surfaces". That is right anyway (`[intrinsic.meaning]`).
- **B. The spheroid's rule: the radii differ past the band.** Two kinds then never coincide, and the text is uniform today. It loses because an extrusion refuses at 0.05° of lean and builds on both sides of it, although the kernel holds an exact answer there. A lean slider passes through that hole.
- **Consistency.** Under A, "its equatorial and polar radii differing past the band" should become "no sphere lying within ε of it". That phrase was agent-written and approved whole on PR 7289 ("this sounds good!"), and no reason for refusing in band is recorded there. It affects open PR 10328 (`SpheroidRadii`), so ask it as its own numbered question. If Ev keeps B for the spheroid, I would still take A here.

## Alternatives for the wall

- **The exact ruled NURBS wall.** Coherent, exact, no new variant, and shares the spline wall being built. It loses on the final state:
  - The axis and section would have to be recovered from control points, so "are these two walls one surface" becomes a fit.
  - It gives up closed forms that exist. Today `plane × Nurbs` is a march whose note says an interior-knot wall refuses, and `Nurbs × cylinder/sphere/torus` is unimplemented in `route`. Missing arms can be built; the lost structure cannot be.
  - An arc wider than about 95.6° is several rational pieces (a lofted circle is four walls today), so a leaned round peg gets joints nobody drew, or knots inside a face.
  - A peg would change from analytic to spline at a hair of lean.
  - It needs `[surfaces]` re-worded to exclude one quadric. Its real advantage is economy: the kind touches about as many files as the spheroid did (130 in PR 10328), mostly refusals at first.
- **One `Cylinder` kind with two semi-axes.** No band question at all, and tempting. It loses because the circular one has properties the other lacks (its offset is a cylinder, its rim fillet a torus, it turns about its axis). Every such reader would ask "is it round?" again, where the kind decides once. It is the sphere/spheroid split Ev already chose.
- **A general "extruded curve" kind (directrix plus direction), as STEP has.** Covers splines too. It loses because the directrix, not the kind, would fix periods and singular points, against "a kind is a locus with one chart shape", and lines and circles would gain a second spelling.
- **An "affine image of a kind" wrapper.** The stretch is a good shared *computation* and a poor *kind*: distances do not pass through it, and one surface has many wrappings.
- **Keep refusing.** Not coherent with P0. Leaned circles already build through a loft, with worse walls.

**Reversibility.** Kind to NURBS later is easy (each has an exact net). NURBS to kind later is a recognition problem on stored bodies.

## Ratified text to change

- `[surfaces]`, kind list: add the elliptic cylinder, with one bullet: *an **elliptic cylinder** is a cylinder whose right section is an ellipse; a straight sweep mints it from a circle or ellipse arc wherever no circular cylinder lies within ε of the wall.*
- `[surfaces]`, spheroid bullet: only if Ev takes A for both.
- Descriptive text that follows the code: the sweep crate docs and `Extrusion::Vector` ("deferred past M2"), and the `rim_refused` comment, which argues from arc walls being square to the caps. That argument must be re-made: the wedge now varies along the rim and is least at the steepest ruling.

## For the orchestrator

- **Order.** (1) The kind, its chart and typed refusals, *after* PR 10328 merges, since it touches the same matches and its census shows about 750 sites the compiler does not list. (2) The shared mint, extrude, plane and parallel-ruling sections, at-rest checks. (3) Mesh, measure, and STEP both ways together. (4) Curved pairs, fillet, shell. An extruded ellipse then needs only OVOID's segment.
- **Tests worth asking for:** a leaned circle, lens and holed plate against base area × rise; the 2:1 ellipse at 60° giving a `Cylinder`; leans swept through 0.02°–0.1° with no refusal; a rise swept to zero; and a two-arc profile whose arcs differ in radius enough that one wall is circular and the other elliptic at one lean.
- **Lint.** A Zero that picks `Cylinder` is a form chosen at the current values. Under PR 9886 a coincidence proof that reads it rests on that Zero, so carry it as the revolve's does.
- **Off the question, not filed (this lane was read-only):** the missing document-level direction; and a loft between two congruent parallel circles is this same surface but builds NURBS walls, which the shared mint could later serve.
- **Not checked:** the at-rest and mesh cost on real bodies (no builds allowed); that `curve_pair`'s coplanar rows fit structural selectors unchanged (`unsure`, the riskiest build assumption); behaviour at `Interval` where a lean box contains zero, where the principal direction is undetermined. Subdivision should settle that, since small enough boxes read Zero.
