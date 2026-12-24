# A lofted arc should be one wall

**Recommendation (likely): the skin writes every arc as one curve that is C¹ by its knot structure, so a lofted arc is one wall and there is no seam to crease.** The seams exist only because the skin writes an arc as rational quadratics joined at double knots, and DESIGN `[topology]` cuts a wall where its carrier is not C¹ by its knots. A quartic form of the same arc, with the same points at the same parameters, has no such knot. The clause then adds no cut inside an arc, for a loft of any degree. The clause itself does not change. A consequence Ev accepted with it does ("a lofted circle is four walls", PR 5913), so this goes to Ev as one question.

## Corrections to the premise

1. **The cut is the defect, and the crease is its symptom** (sure). The question assumes the walls stay separate and must be made to meet smoothly. PR 5913 weighed "cut at the C⁰ knot" against "keep the C⁰ knot inside the face". The one mention there of writing an arc without that knot is a designer's aside that a semicircle as one rational cubic is refused by `IsoArc`; it was not put to Ev as an answer. The named cost of Ev's "S, then" was that a lofted circle's face count follows the constant `MAX_SUB_ARC`. This answer keeps the ruling and removes that cost.
2. **The class is wider than sub-arc seams** (sure in the model, not run in the kernel). Where the author joins a line to an arc smoothly, and the tangent there points a different way from section to section, the two walls crease between sections too: 6.7° in my example through *two* sections, 7.8° through three. The quartic does not fix that. See "What this leaves".

## The form

Take one sub-arc of angle Δ with ends `a` and `b`, tangent intersection `T`, and `w = cos(Δ/2)`. Today it is the homogeneous quadratic `Q(t)` with weights `1, w, 1`. Its weight function is `W(t) = 1 − 2(1−w)t(1−t)`. The new form is

    C(t) = (2 − W(t)) · Q(t)

Multiplying a homogeneous curve by a positive function moves no point and no parameter. The result is a quartic with this net:

| Control point (homogeneous) | Weight |
|---|---|
| `a` | 1 |
| `(w·T + (2−w)·a)/2` | 1 |
| `(a + b + 4(2−w)·w·T)/6` | `(1 + 2w(2−w))/3` |
| `(w·T + (2−w)·b)/2` | 1 |
| `b` | 1 |

(The points are written as homogeneous sums, so divide the third by its weight.)

- **At each end the weight is 1 and its derivative is 0** (sure, algebra). At a joint between equal sub-arcs, both sides then have the same homogeneous derivative. The joint's control point is the mean of its two neighbours, so one knot comes out exactly. The knot stays at multiplicity 3 in degree 4, which is C¹ by structure.
- **C¹ survives the loft.** Refining sections to one knot vector and interpolating them in v are linear in the homogeneous net, so every wall is C¹ in u at any v-degree, whatever the angles. No verdict is measured.
- **It is local.** There is no solve along the arc, and each sub-arc's net depends on that sub-arc alone.
- **`w·T` needs no division by `w`**, since it is `w·centre` plus the spoke turned to mid-span. `MAX_SUB_ARC` stays as a choice about even parametrization and no longer sets topology.

## Measured (my numpy model, not the kernel; evenly spaced v)

| Sweeps by section, v-degree 2 | Crease today | Quartic | Section weights today | Quartic |
|---|---|---|---|---|
| 90°, 200°, 120° | 4.47° | 0.0002° | 0.854–1 | 0.979–1 |
| 60°, 170°, 110° | 5.32° | 0.0002° | 0.869–1 | 0.983–1 |
| 100°, 160°, 130° | 1.92° | 0.0002° | 0.883–1 | 0.986–1 |
| 20°, 340°, 100° | 3.64° | 0.0003° | 0.869–1 | 0.983–1 |

- The quartic figures are the finite-difference floor. For the first three rows the kernel census reads 4.65°, 5.05° and 1.84°.
- For 300°/200°/340° my model reads 80° today against the census's 8.41°. I did not resolve that difference; mine peaks near v = 0.35, and I space v evenly where the kernel uses chord lengths. The quartic reads 0.0002° there.
- **Two-section lofts and degree-1 slabs keep their exact locus** (sure): each wall point stays on the same ruling (off it by 4·10⁻¹⁶), so only the v-parameter along it moves.
- **Sections that repeat one profile, as in a station sweep, keep their surface** (sure): the factor is common to all rows and cancels.
- Other lofts at v-degree 2 or more do change between sections. At matching parameters the change is 0.02 to 0.04 on a chord of 2 for the first and third rows, and 0.27 for 300°/200°/340°. At the sections nothing moves.

## The final state

**What it makes true**
- One arc in the profile is one wall, one rim edge per cap and no seam, as in extrude. The face count follows what the author wrote (`[topology]`: "a wall keeps the cuts its author wrote").
- Changing an arc from 95° to 97° no longer changes the faces or their names.
- An arc in one section no longer cuts the matching line or arc in another.

**What it lets the code delete**
- `sub_arc_walls`, `segment_pieces`, the joint struts and the joint pins in `loft.rs`, `stacking.rs` and `pin_strips`.
- The names `SubArc(q)` and `SubArcJoint(q)`. That dissolves `work/refs/an-exact-length-selector-misses-a-loft-walls-sub-arc-pieces.md`.

**What must learn the new row: the arc-rim image, `Pcurve::IsoArc`**
- Its map from angle to parameter is unchanged, because the parametrization is. That is the reason to keep `Q` and multiply it.
- Its certificate today demands degree 2 and uniform double knots. It should build the circle's own net in the row's spline space (the quartic, refined to the row's knots) and compare control points. The existing convex-hull argument then carries over.
- The sub-arc count can no longer be read off the knot count, since a row also holds other sections' breaks. The candidates are each `m` whose breaks `k/m` are all in the row, and the certificate decides. `arc_rim_turn` must read the turn from the row's points and not its first weight.
- The quadratic form and `ends` stay for imported walls.

**What it costs in the final state**
- An arc row is degree 4, with `3m + 2` control points for `m` sub-arcs against `2m + 1`.
- A wall can now turn through a whole circle, so readers that bound a whole net must subdivide more.
- **A touch that builds today would refuse.** `a_pinned_sub_arc_joint_builds_as_a_pinned_corner` turns a half disc about a tangent at its 90° point, which happens to be a sub-arc joint. With one wall that point is inside the arc, so it should refuse as a touch at any other unauthored point does. The author gets it by putting a vertex there. I think that is right, since what builds should not depend on where the skin splits, but Ev should see it.

**Reversible:** yes. The change sits in the skin's writer and one certificate.

## Ratified text

- **DESIGN `[topology]`, "A cut on a face": no change.** Ev shortened this clause on PR 5913 to "except where a face or edge carrier is not C¹ by its knot structure".
- **`crates/sweep/README.md`, "Where a loft's walls are cut": the "Around a section" bullet goes.** It says a lofted circle is four walls and that passing the ceiling changes the face count. That wording is from a94b23380e (2026-12-23, a prose pass) and reports the consequence Ev accepted on PR 5913. Suggested principle: *an arc is one wall, because the skin writes it C¹; the sub-arc count is a choice of numerics and never shows in the body.*

## The alternatives, each as a final state

I formed the recommendation before reading the row's list (A to D).

- **Lift to cubic, keep the cuts (the row's A).** It cures the crease. It loses because, once lifted, the knot is removable: the wall is cut only because a redundant knot was kept, so topology follows a storage choice. It also needs a solve along the arc. The end factor must be 1 at *both* ends of every arc, or the wall's strut is a different curve from its neighbour's; the row's version, fixed at one end and growing to 14, breaks that. With both ends fixed, the weights fall to 0.27 on a 340° arc, against 0.98 for the quartic.
- **The same cubic with the knots removed.** One wall, and lower degree. It loses on that weight dip: it bends the wall between sections more (0.19 against 0.04 on 90°/200°/120°, a chord of 2) and brings the interpolated weight nearer to zero, where the loft refuses. This is the closest rival.
- **Lift only where sections differ (B).** Two representations of one wall kind, and the face count would depend on the other sections' angles.
- **Re-parametrize the quadratics (C).** It moves which point of one section joins which of the next, and that is the author's match, not the skin's to change.
- **Leave the crease as the loft's body (D).** It refuses, or creases, an arc that is smooth in every section, because of a split the author never made.
- **One polynomial span per arc, no knots at all** (degree 6 reaches a full turn). It removes the sub-arc count altogether. It loses because the angle-to-parameter map becomes the root of a cubic, so the rim image has no closed form, and the parametrization changes.

The row says removing the knots "would reverse PR 5913's ruling". I disagree. The ruling is the rule "cut where the carrier is not C¹", and this obeys it. What changes is the consequence Ev accepted, which is why it is still Ev's to confirm.

## What this leaves (file as its own row, for LOFTMATCH)

**A joint the author wrote, smooth in every section, can still crease between them.** After this change the only cause left is that the two sides' speeds along the profile are in a different ratio from section to section while the tangent turns.
- A line meeting an arc, tangent turning 20°, 0°, 10°: 6.7° through two sections and 7.8° through three, with or without the quartic.
- An arc that the author cut in half in every section: 2.6° today, 0.0001° with the quartic.
- The same arc cut at 0.3: 3.5° today, 0.2° with the quartic.

The remedy is a matter of correspondence: `wrap` pairs points whose tangents are parallel, and so has no such crease; pairing by run (`loft-corresponds-sections-by-segment-not-by-run`) would cover the arc cut at 0.3. It should not hold this row up.

## For the orchestrator

- **Suggested question for Ev:** "May a lofted arc be one wall, however wide, by writing it in a form with no C⁰ knot? This keeps your rule from PR 5913 and drops its cost, the four-walled circle." Yes: build it. No: build the same quartic and keep the cuts at the joints, which gives four walls that meet smoothly.
- **Check before promising (unsure):** that tier 3, the embedding certificate, the mesher and mass properties accept a spline wall turning up to 360° and closed in u. Lofted circles were one wall until 2026-11-23, but I do not know that every gate since was written with one in view. Also a one-segment circle pinned at its vertex: its one wall would have both sides collapsed to one point. Probe both first.
- **The row's fixture (90°, 200°, 120°) still refuses**, since its corners turn from convex to concave. Re-pin to 60°, 170°, 110°, as the row says.
- `Interval` still refuses arc weights at the carrier's door; nothing here changes that.
- Import: I did not check whether surface recognition promotes a quartic net that is really a cylinder.
- I ran no cargo. Everything about kernel behaviour is from reading code, tests and the row. The scripts are `m.py` and `auth.py` in `/tmp/claude-0/s/048966761900/scratchpad/d2a`.
- **A slip of mine:** my `git log --all -S…` searches in the read tree ran past two minutes, fetching missing blobs and starting `git gc --auto`. I stopped them with `pkill -f 'git log --all -S'`, which matches by text and not by process. If another lane's history search died around then, that is why; one lane's differently worded search was still running afterwards. A `git gc --auto` was also still running when I last looked, and I left it alone. The tree's files are untouched.

**Confidence:** the quartic's algebra and C¹ through the loft, sure; one wall over four, likely; quartic over cubic, likely; the readers' acceptance of wide walls, unsure.
