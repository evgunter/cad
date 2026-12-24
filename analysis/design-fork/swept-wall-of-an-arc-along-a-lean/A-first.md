# Fork 1: the wall an arc sweeps along a lean (designer report)

## Recommendation (likely)

**One new analytic kind, `Surface::EllipticCylinder`, held in its right-section form, and one wall mint in `extrude` that reads (segment kind, direction).** The leaning arc and the extruded ellipse are one question; the spline is not part of it (its wall is the ruled `Nurbs` for every direction, as already ruled).

- **The kind.** `EllipticCylinder { frame: Frame, a, b }`, chart `S(u,v) = o + a·cos u·x + b·sin u·y + v·z`: `z` the ruling direction, `x, y` the right section's principal directions, `u` periodic (the eccentric angle), `v` in metres along the rulings, no singular point. `a` and `b` are each decided positive where the surface is minted (the `Radius` witness's rule). They are **not** ordered and **not** required to differ past the band (see "The band", below: this departs from the spheroid's sentence).
- **The mint, one table** (lean = the vector's in-plane part per unit of rise, the form `Course::Vector` already stores; θ its angle from the normal):

  | segment | lean exactly zero | lean definite |
  |---|---|---|
  | line | `Plane` | `Plane` (built today) |
  | circular arc, radius r | `Cylinder` | `EllipticCylinder`, `z = ŵ`, `x = n × lean/‖lean‖`, `a = r`, `b = r·cos θ = r/√(1+‖lean‖²)` |
  | ellipse arc | `EllipticCylinder`, `z = n`, the ellipse's own axes | `EllipticCylinder`, the right section's principal axes (a 2×2 symmetric eigen-solve) |
  | spline | ruled `Nurbs` | ruled `Nurbs` (the net and its copy moved by `w`) |

- **The kind is known by construction, never measured.** A circle swept along a definite lean is an elliptic cylinder whatever `a − b` reads; `[edges]` already says "what is true by construction is not measured".
- **A lean that reads Zero is spelled zero for every wall and both caps.** This is `extrude-arc-walls-are-ruled-in-n-not-w` settled at its root (its second option), and it closes with this work rather than staying a P2.

Why a kind, in one sentence each: it is a quadric, so `[surfaces]`'s own stopping rule already names it; a slanted round pin or hole is ordinary mechanical geometry; a full leaning circle is a chart closed in `u`, and arcs past a half turn need interior knots, which are two of the three weak points the NURBS wall is on record as having; and every plane cuts it in a conic whose chart image is the pcurve form that exists today.

## Premise check

- **Correct:** no kind holds this locus, and the arc-at-a-lean and the ellipse-along-the-normal walls are the same family (sure). An ellipse at a lean is in it too, which the brief does not mention.
- **What the issue is evidence of.** `side_surface` is two segment arms that each assume a direction: the line arm holds `w` (through `lean`), the arc arm holds `n` (`turn_axis(turn, normal)`). Nothing represents "the wall of a planar segment along a direction". `ObliqueExtrusion` and the P2 row are two symptoms of that one gap, and the SPLINEWALL question is a third.
- **The spline row is right that it is untouched** (sure): a ruled spline wall is direction-blind, so NEWVERBS's "straight or slanted" needs nothing from this fork.
- **"Done when" wording:** the volume is base area times *rise* (the travel along the normal), not times `|w|`. "Height" is ambiguous at a lean.
- **STEP:** there is no elementary elliptic-cylinder entity in ISO 10303-42 (recalled, not checked). It is a `SURFACE_OF_LINEAR_EXTRUSION` over an `ELLIPSE`, and neither step crate reads or writes any swept-surface entity today (grep of `crates/step-*/src`: none).

## Ratified text this touches

- `[surfaces]`, "A swept locus earns a kind where it is a quadric ...". It was written by commit `86377cd798b` on PR 7289 (agent-written; Ev: "this sounds good! no real opinion about the lean in 3"). So the rule was approved as a whole and its application here was left open. My answer **follows** it. The kind list gains the elliptic cylinder, with one sentence of what it is and which door mints it.
- `[surfaces]`, the spheroid's "radii differing past the band" (same commit, approved in passing). I would **not** copy it to this kind, and I recommend the doc say why the two differ (below). I do not propose changing the spheroid's.
- `Extrusion::Vector`'s doc comment and the crate doc ("oblique extrusion is deferred past M2") go; not ratified.

## The band: why `a − b` is not a gate here (likely; the one real sub-fork)

For a circle at lean θ, `a − b = r(1 − cos θ) ≈ r·θ²/2`. That reads inside the band for every θ below about `√(2ε/r)`: 0.026° for r = 1 cm at ε = 1 nm, while the top face has moved by `rise·tan θ`, which is definite. Three coherent states:

1. **No separation (recommended).** The kind may hold a locus that lies within the band of some circular cylinder. Nothing is lost: the stored values are the locus exactly (`a = r`, `b = r·cos θ`, a rigid frame; at tiny θ, `b` rounds to `a` and the frame still carries the tilt). What it requires: no reader of the kind divides by `a − b` (no foci, no eccentricity, residual `(X/a)² + (Y/b)² − 1`), and a `Cylinder` × `EllipticCylinder` pair that nearly coincides refuses typed at the pair table, where the coincidence is, like any undecided coincidence.
2. **Separation, as the spheroid.** Then a normal verb refuses a visible range of ordinary leans with no recourse. The spheroid's refusal has one ("write `arc_to`": the sphere says the same locus within the band). A lean of 0.01° has no other spelling. This is why the two kinds differ.
3. **One kind for both** (`Cylinder` gains a second radius). Removes the double representation of 1, but `Cylinder`'s circular-only readers (offset stays a cylinder, cylinder pairs, blends, `axis_line` as a rotation axis) would decide circularity at each use instead of holding it by type. Against `[unrepresentable]`.

Under 1 a circular cylinder is representable as either kind only on a measure-zero input (an ellipse leaned exactly so that its right section is a circle). Import, which does measure, decides at ε_in: Zero is `Cylinder`, definite is `EllipticCylinder`, between is its existing ambiguous-data refusal.

## Why this is right as a final state

- **Right-section form, not "what the user wrote".** A locus gets one record shape: circle-plus-lean, ellipse-plus-normal and any oblique slice plus a direction are the same surface and must compare equal when two faces lie on it. Canonicalising once at the mint puts that in one place. The frame stays rigid, as every kind's is, and the chart is orthogonal.
- **The chart costs nothing new at the pcurve layer** (sure, checked numerically in `chk.py`). Every plane section of the kind is a conic `c + p·cos t + q·sin t`, and its image in the eccentric-angle chart is `u = ±t + φ`, `v = c₀ + α·cos t + β·sin t`: exactly `Pcurve::Harmonic`'s `Channel::Angle` and `Channel::Free`. For the arc's own rim `u = ±t + φ` with the circle's angle, and `v = r·sin θ·sin t` up to that phase. A ruling is `u` constant, `v` linear.
- **Walls of one extrusion never need a new pair solver between themselves.** They share `ŵ`, so two walls meet exactly on the rulings through the profile's own 2-D meetings, which profile validation has already decided. The general row "two cylinders with parallel rulings (circular, elliptic) or a plane parallel to them" is the planar conic reader (PLANAR, OVOID unit 4) applied in a transverse plane. The seam between two walls is an `Intersection` with a structural selector (the ruling through the placed vertex), tangent or crossing as the profile's join says, not as measured.
- **Like the spheroid, it is "the cylinder composed with a stretch".** Affine-invariant readings (chart and inverse, residual sign, line meet, plane cut) compose; metric ones (distance, curvature, pcurve speed terms, mesh sizing, offset) do not. Its `u`-speed varies between `a` and `b` exactly as the spheroid's `v`-speed does between `a` and `c`, so the census under way on `ovoid/spheroid-kind` is this kind's census too, and the two should share the stretch helper rather than each spell it.

## What each reader owes (final state; first landing as the spheroid did)

| Reader | Answer |
|---|---|
| line | quadratic, closed form |
| plane | transverse: ellipse (or circle, decided as plane × cylinder decides it today); parallel to `z`: two rulings, one, none |
| parallel-ruling cylinder / elliptic cylinder | planar conic reader in a transverse plane |
| other curved pairs | typed unbuilt, parity with the spheroid |
| projection, clearance | point-to-ellipse in the right section (`ellipse_level_clearance` exists), then along `z` |
| trimming, tier 3 | rims `Intersection{cap, wall}` structural (the profile's own circle or ellipse, placed); seams as above; a full circle keeps today's shared-wall cut |
| embedding | wall × wall by the parallel reader; wall × cap closed form |
| props | volume exact. **Area of a leaning arc wall is an elliptic integral**, not elementary: it needs the quadrature lane or a certified enclosure (not checked which `props/curved.rs` would take) |
| mesh | own sizing theorem; largest normal curvature `max(a,b)/min(a,b)²` |
| STEP | write `SURFACE_OF_LINEAR_EXTRUSION` over the right-section `ELLIPSE`; import reads that entity over an `ELLIPSE` or `CIRCLE` with any out-of-plane vector and canonicalises |
| fillet | typed unbuilt (no kind for the blend; the rim dihedral varies along a leaning rim) |
| shell, offset | the offset is not a quadric: `Approx` through the offset lane, typed unbuilt until then. A leaned obround cannot be shelled at first |
| merge of two faces | a `carrier_eq` row comparing direction, axis offset and the right-section quadratic form, never principal directions (ill-conditioned near `a = b`) |

## A direction in the sketch plane, or nearly in it

No new rule is needed (likely). The rise is decided positive first, as today: Zero is `DegenerateExtrusion`, in band escalates. A steep lean then flattens `b = r·cos θ`, and the wall's own positivity witness refuses typed where `b` is not definitely positive, naming the segment. That should be an input refusal with a recourse, not today's `WallInvariant`. An all-line profile at a steep lean meets only the existing sliver readings between walls and caps. I would also stop storing only `lean` (unbounded as the rise shrinks) as the source for `b`: read `cos θ` as rise over `|w|`.

## Alternatives, and why each lost

- **Ruled rational `Nurbs` for both walls.** Exact, no new kind. Loses on a chart closed in `u` for a leaning circle, interior knots past a half turn, plane cuts found by marching with a witness where a closed form exists, and it contradicts the ratified stopping rule, which would need re-wording. Zero lean to any lean would jump from the kernel's best-served kind to its least.
- **Oblique form** (`Cylinder` with a lean, or a kind holding base conic plus direction). Rims become iso-lines and nothing switches kind at zero lean. Loses on many records for one locus, a non-rigid placement, a skew chart, and `Cylinder` no longer meaning circular.
- **One "linear extrusion of a planar curve" kind over every segment.** One mint, STEP's own entity. Loses: its chart shape depends on the curve, it duplicates `Nurbs` for splines (ruled on PR 7289), and its closed forms exist only for conics, a kind inside a kind.
- **An affine-quadric kind covering spheroid and elliptic cylinder.** Not one chart shape. Share the stretch as code, not as a kind.
- **Build only all-line leans; `Approx` walls.** The first leaves the P0 refusal for any rounded profile; the second fits where nothing needs fitting, against `[surfaces]`.

Reversibility: kind → NURBS later is a mint change plus deleting arms; NURBS → kind later leaves bodies whose plane cuts are witness-selected.

## Confidence

- Kind over NURBS: **likely**. Right-section form over oblique: **likely**.
- One locus family for arc-lean, ellipse-normal, ellipse-lean: **sure**.
- Harmonic pcurves suffice: **sure** for plane sections (checked).
- No `a − b` gate: **likely**; it is the point most worth Ev's eye.
- Zero-reading lean spelled zero for all walls: **likely**. It moves the top by at most ε from the vector written, and it makes the cap-rim `Smooth` arm that `fillet_h6_cap_rim` reaches through an admitted tilt unreachable from `extrude` (the P2 row says so). I did not trace that arm's other callers.
- Ellipse-at-a-lean eigen-solve: **unsure** at boxed scalars near a circular right section (direction enclosures widen); it may need a typed refusal on that thin set. Float evaluation is backward stable.

## For the orchestrator

- Not checked: ISO 10303 entity list; how `props/curved.rs` would take an elliptic-integral area; the spheroid branch's census (not on main: no `Spheroid` in `crates/` yet), so "share the stretch helper" assumes it has one.
- Assumed: OVOID's ellipse segment and the planar reader land as planned; the ellipse rows of the mint table wait on them, the arc-lean row does not, so LATHE can build the kind and the arc row first.
- Off the question: a leaning circle with a draft would be an elliptic cone, also a quadric under the stopping rule. No door asks for it; not filed.
- Scratch: `/tmp/claude-0/s/048966761900/scratchpad/d1b/chk.py`.
