## For Ev

**Recommendation (likely).** A direction that is not a bound is read **where it leaves the span of the rays it was drawn among**, not at the lesser of their arms. One constructor makes such a direction from the rays and non-negative weights and computes both its unit vector and its arm, so no reader chooses an arm. Decisions stay as built: each at the lesser of its two operands' arms. A second, separable decision (what a direction against a sector's plane reads) is laid out below with a lean.

Terms. *Arm*: the length a quantity of unit vectors is multiplied by before it is held against the band; known from below and from above. *Bound*: a ray along an edge out of the vertex; its arm is the edge's reach (its far distance from the vertex). *Sector*: one face's part of the cone, a plane and a fan of *wedges*, each two rays under half a turn. *Far point* of a ray: the point at its arm along it. *Span* of some rays: the hull of the vertex and their far points.

**The rule.** For rays `ûᵢ` with arms `lᵢ` and weights `wᵢ ≥ 0`, the drawn direction is `u = Σwᵢûᵢ / |Σwᵢûᵢ|` and its arm is

    arm(u) = |Σ wᵢ ûᵢ| / Σ (wᵢ / lᵢ)

This is the distance from the vertex of the point of the far points' hull that lies along `u` (the point `Σλᵢlᵢûᵢ`, `λᵢ ∝ wᵢ/lᵢ`). On a ray it is that ray's arm; between two it runs from one to the other.

- *From below and from above.* The arm increases in every `lᵢ`, and the direction does not depend on any `lᵢ`. So every `lᵢ` read from below gives the arm from below, and from above, from above. A definite sign at the lower value is the stand-off of a point no farther out than a point of the span along `u` (stand-off is linear along `u`); a Zero at the upper value holds for every point of the span along `u`.
- *The 11:52Z counterexample stays answered.* It formed a point at a fixed parameter of the chord, whose direction moved with the two lengths, so its sign did. Here the weights fix the direction first: the unit sum of `u0` and `u1` has `n·(u0+u1) = +0.1` at every pair of lengths, and the lengths move one scalar, monotonically.
- *A linear reading never divides by a vanishing norm:* `arm·(u·n) = Σwᵢ(ûᵢ·n) / Σ(wᵢ/lᵢ)`. The middle of two nearly opposite rays reads small because its arm is small, where the build reads rounding at the full arm.

**Premise check.**

1. *The build's rule is the clause your question struck, not the approved text built.* The first text (2026-11-23, commit `82762ba6bc`) said a direction drawn between two "has no extent of its own and takes that lever". After your question on PR 7634 (2026-11-24: is the sentence invalid for some valid consumer) both designers answered yes and the clause became "a verdict on it reads the extent it is used over" (`7a2fc7f949`, on main). `geom_brep::sector_shape::CornerArm`'s doc says the same: the lesser of two reaches is the lever of the verdict on the turn between those two bounds, and "a verdict used over more … reads the extent it is used over, not this". The ruling logged 2026-12-05 11:52Z ("a drawn direction takes the arm of what it was drawn between") put the struck clause back, as `Dir::drawn`, and recorded that it changed no approved sentence. Sure (from `git log -S` on the README and the fork log's row 308).
2. *The lesser is wrong in both directions.* Beside a short ray it is too short (the two tables). In the middle of a wedge of equal arms `l` and opening `θ` it is too long: it reads at `l` where the two edges' span ends at `l·cos(θ/2)`. The nappe's centre is that same error (`l` where the cap stands at `l·cos α`). So the nappe is the same question, and the class is not "the cost of the rejected one-least-arm come back": per-decision arms are right; the fault is giving a drawn direction its parents' lesser as an extent of its own. Sure.
3. *A ray of one face placed in another's wedge is a bound,* not a direction without an extent: its edge has a reach. `Picture::cut` draws it anew at the lesser of itself and the wedge's two rays; nothing needs drawing. Sure.

**Each use, from the code.**

| use | drawn among | arm |
|---|---|---|
| a ray lying in another sector's wedge, as a piece's end (`Picture::cut`, `Link::pieces`) | nothing: it is that bound | its own edge's reach |
| a wedge's or piece's middle, the ladder's probes, a parity arc's reference (`mid`, `between`, `references`; `rest::sectors_material`, `rest::slit`, `Cone::reads_given`) | the piece's two ends | the span |
| where a piece or a parity arc meets a plane, and the ends of its widened stretch (`meet`, `between`; `rest::crosses`, `Cone::crossing`) | the arc's two ends | the span |
| a whole nappe's centre (`rest::WholeNappe::centre`) | two opposite rulings | the span, `l·cos α` |
| a fan's turned rays (`corner_fan`'s quarter, half and three-quarter turns; `turned` for a half or whole plane) | nothing spans them | as built: the corner's lesser; the face's reach from the point |

The last row is where the approved sentence's "or the face the direction lies in" applies. I would not move it in this unit.

**The bodies, worked.** Not run; from the code and the tables. The lane's trace should confirm the refusing decision.

- *First body.* The refusing decision, as I read it: `rest::crosses` takes the wall's piece from the bottom arc's tangent (arm 1.6) to the post's vertical edge (arm `h`). Its ends lie on opposite sides of the box face through the lifted edge, so it draws the direction where the piece meets that face's plane (a fraction `d/3` of the way to the vertical edge, `d` the tilt) and places it against the lifted edge by a turn of `1.05·d`. The build gives the meet the arm `h`: `1.05·d·h` is in the band until the lift passes `escalate·0.3/(1.05·h)`, the table's column (likely; it matches to the sweep's grid). The base read the chord's point about 1.6 out, drawn in to the edge's 0.3: `1.05·lift`. Under the span the meet's arm is `1.6 / (1 + 1.6d/(3h))`, which is 1.6 until the tilt is of the order of `h`; the lesser against the edge is 0.3; the reading is `1.05·lift`. **`Rest` from the base's lift at every `h` in the table.**
- *Second body.* Two lesser arms, both identified. (a) The box's piece from the short edge (0.04·s) to the lifted edge meets the seat's chord plane next to the lifted edge; the build reads that meet at 0.04·s: `0.075·s·lift`, in the band below `1.3e-7/s`. That is the table's dependence on the short edge. (b) The lifted edge lies in the seat's bottom face, so it cuts that face's wedge; `cut` gives it `min(0.3, 1.6, 1.6)`, and the sliver's middle then reads at 0.3 against the box's two faces: `0.32·lift` and `0.25·lift`, in the band at 3e-8 whatever the short edge. That is the row its author could not place (likely). Under the span: (a) reads at 0.3, `0.56·lift`, decided at 3e-8 for every scale; (b) the middle is among the seat's edge (1.6) and the lifted edge (0.3), arm 0.5, reading `0.54·lift` and `0.41·lift`: 1.6e-8 and 1.2e-8 at 3e-8, above the escalation width but thinly. **`Rest` at 1e-7 and 3e-7 at every scale (likely); at 3e-8 by this arithmetic, unsure.** The thin margin is real: the sliver between the two edges is 3e-8 wide where the box's edge ends.
- *The nappe.* Its centre, drawn among two opposite rulings at `l`, has the arm `l·cos α`, the base's depth; `material_round`'s readings of it stop growing as the cone flattens.
- *The reader probe* is the second decision, below.

**Against the head and against the base.**

- *Newly decides against the head:* every reading of a direction drawn beside a short ray and leaning on a long one, which is both tables.
- *Newly refuses against the head:* readings in the middle of a wedge, by at most `1/cos(θ/2)` (1.41 at a corner fan's quarter turns, 1.08 at a half or whole plane's eighths), and of a nappe's axis by `1/cos α`. The base read these where the span does, so none is new against the base.
- *Against the base:* the spans are the base's segments between far points, but a probe is now unit-weighted, so the middle of a lopsided wedge is a different direction from the base's chord midpoint (which leaned to the long ray) and reads at about `√2` times the short arm. A wedge whose short ray is within some ten escalation widths of the vertex can refuse where the base decided. I expect nothing else to move; the unit's differential measures it.

**The final states compared.**

- *As built (the parents' lesser).* Leaves possible: the tables' class, its window unbounded as the short edge shrinks; a middle or an axis read farther out than anything stands; a constructor that takes any unit vector.
- *The face's reach for every direction inside a sector* (the approved sentence's second arm; what half and whole planes already take). One arm per sector, bounded both ways (the boundary's farthest point; the cover). Simplest, and it fixes both tables. Leaves possible: a definite sign along a direction in which the face runs a small part of its reach (the wall's diagonal read at 1.6 where the wall is 1e-4 tall), and it gives a parity arc's points and a nappe's centre no answer, since they lie in no face.
- *The span (recommended).* One rule for wedge, piece, arc and nappe; it reads where the base read without the base's fault. Leaves possible: the span is the edges' hull, not the face. It lies in the face only where the face is convex at the corner (the lesser was no better), and a Zero at its upper value speaks for the span, not for a face that runs past it. So a drawn direction's Zero stays as ruled: refuse, or go one order down. Reversible: it is one function's body.

**What the type holds.** A `Dir` with one arm can mean what this needs, provided the arm means one thing: how far out a point of the body's first-order picture is known to stand along the direction (an edge's far point; a point of the far points' hull). Three constructors, each from its source: `of_departure` (a bound), `among(rays, weights)` (computes the unit itself), `turned` (a fan's ray). `Dir::drawn(u, a, b)` goes: its signature admits any `u`, and its callers pass a direction between `a` and `b`, a third ray (`cut`), and three directions outside `a` and `b` altogether (`corner_fan`); it has a sentence for the first only. `Dir::at(u, arm)`, a free arm, goes outside rows: it is how the nappe's centre took `l`. `Picture::cut` returns the ray.

**The approved sentence.** I would change it; this is your sign-off. It is agent-written text you let go ahead unsure, and your one intervention on it removed the rule the build took.

- Before: "A direction drawn between them has no extent of its own, and a verdict on it reads the extent it is used over: that same part, or the face the direction lies in."
- After: "A direction drawn between them has no extent of its own, and a verdict on it reads the extent it is used over along it: where the direction leaves the triangle that the two extents' far points make with that point, each read from below and from above, or the face the direction lies in."
- Why: "that same part" reaches the lesser of the two far distances, so the sentence as it stands admits the build's reading. PR 7948's re-saying (not on main) already has "its extent is its run within the part, or the face, the verdict is used over"; this says where the run ends.

**Second decision: a direction against a sector's plane (unsure, separable).** The plane is passed as a bare normal and the reading takes the direction's arm alone (`Dir::side`). The base did the same (`Cone`'s doc: "planes are read at any distance"). Two coherent states:

- *Keep it.* The claim is about the plane; the sector's extent lives in its rays, which `Sector::place` reads at the lesser. The probe then reads as built (Positive at 1e3 and `Out`; Zero at 1) and is no contradiction: in front of the plane, over the sector. No verdict moves against the base.
- *Cap it where the direction lies over the sector:* the lesser of the direction's arm and the sector's run along it (the same span function, on the wedge that holds it). A direction decidedly outside the sector keeps its own arm; its side is then only parity's sign. The probe reads Zero both times and the material on the sector. This follows the approved sentence's "part where both run": an edge is given an arm although its line is stored exactly, so "the plane is exact" does not explain the asymmetry. It newly refuses against the base and the head: an edge whose gap to a face stays in the band over the face's whole run along it and opens only past the face (a 0.3 m edge running up a wall 1e-4 m tall, its tip under 3e-5 m off). Unlike the tables' bodies, the gap over the part where both run is then in the band.

I lean to the cap. The tables' class is fixed without it, so it can be decided and measured apart. In either state `Picture::side` should take the sector rather than a normal, so the rule is one function.

**What the Boolean's cones inherit.** The constructors, and no `drawn`: a bisector is among its sector's two bounds (the span, not "its sector's arm"), and a line cone's opposite ray is a bound at its edge's own reach that way. `reads_given` keeps taking a given side at the bound's own reach. Under the cap, the cone's own reading of a bound over a short face reads Zero more often and defers to the given side, and a whole plane gathered with no ray needs its face's reach from the point. The bound-side reading of part B (a bound against a face at the bound's own reach) is the second decision again and should get one answer with it.

**Confidence.** The span rule over the lesser: likely. Monotone arm, the counterexample, the nappe as the same question, the sentence's history: sure. The refusing decisions named in the two tables: likely. The second body's 3e-8 row and the second decision's lean: unsure.

## For the orchestrator

**Errors in the brief.**

- "What stands behind the build's answer" cites the approved text and the 11:52Z ruling as one line of authority. They conflict: the ruling's "a drawn direction takes the arm of what it was drawn between" is the 2026-11-23 clause that `7a2fc7f949` struck after Ev's question. The log entry's "it changes no ratified sentence" is wrong on that point. Ev's section says so; the PR body should too.
- The statement lists "a ray of one face placed in another face's wedge" among directions with no extent of their own. It is a bound.
- "The class above is that cost come back sector by sector" misplaces it: the decisions' lesser is not the cause.

**What I assumed, and could not check.**

- The trace was not in hand. I reconstructed the first body's refusing decision as `rest::crosses`' meet of the wall's piece with the box face `(e3, e1)`, placed against `e1` (`place != Outside` notes `in_band`). The numbers fit the first table to its grid (a predicted threshold of `2.85e-9/h` against the table's `3.0e-9/h`, on a sweep whose steps look like a factor of about 1.7). If the trace names another decision, the recommendation does not change, but the worked lines do.
- The second table: (a) is the box piece `(e3, e1)` against the seat's chord plane, turn `0.563·lift/0.3` at `0.04·s`; (b) is `cut`'s `self` term (0.3) carried into the middle of the bottom face's sliver piece, read against the box faces' normals `(0, −0.645, 0.764)` and `(0, 0.49, −0.871)`. Both computed by hand from `class.rs`'s edges; the `Reading`'s slack on those rows is not included, and the 3e-8 row's margin (1.2e-8 against 1e-8) may not survive it.
- I took the half circle's reach from the corner vertex as 1.6, exact.
- Nothing was built or run.

**Consequences for the lane, beyond the constructor.**

- `geom_brep::LeverBounds` needs one more combinator beside `min`: the span of several bounds with weights (all-below, all-above). It mints a lever from levers, as `min` does; check it against the lever gates the row's acceptance says "fall and rise nowhere", and against the README's "a dimensionless factor belongs to the reading, not the arm" (with equal arms the span is `l·cos(θ/2)`; it is the far distance of a region along a direction, not a factor on a lever, but a reviewer will ask).
- Linear readings (`side`, `turn`, `ahead`, `side_along`) of a spanned direction are best computed as `Σwᵢ(ûᵢ·n) / Σ(wᵢ/lᵢ)`, which never divides by the sum's norm. That answers the review's finding 6 (row R3, the middle of nearly opposite rays reading Negative) by construction.
- `rest::crosses` calls `meet` before it knows the two offsets differ in sign; with one sign the "meet" lies outside its two ends and is among nothing. `among` must refuse it (an `Option`), and the reader must treat that as it treats an unplaced point. Today it places an extrapolated direction.
- `Picture::zero_over` divides by the lesser of the arc's two arms from below. Under the span the least arm along the arc is the chord's clearance of the vertex (`Distance::chord_clearance` exists); the widened stretch should use that.
- The reviewer's probe P5 (`Dir::drawn(far.unit(), far, a)` lowering a long probe's arm) has no counterpart once `drawn` is gone.
- Text to reword with the change: the unit row's "A drawn direction … takes the arm of what it was drawn between"; the sibling row's "a bisector takes its sector's arm; a drawn direction takes the arm of what it was drawn between"; `Dir`'s doc and `picture.rs`'s header. The acceptance line "each reader's lever is named in its doc as the lesser of its operands' arms" stays true of decisions.
- The acceptance's two lever functions (the operands' lesser; the cone's least) should gain the span as a third, and the report should carry moves in both directions: the head also newly decides, against the base, wherever it read a middle or an axis past the span.

**Off the question.**

- A corner past half a turn reads its turned rays at the lesser of its two bounds; a half or whole plane reads its turned rays at the face's reach. They are one case (a ray of a face that no edge runs along) read two ways, and the census has the face's reach in hand for both (`tangent_sectors`' `reach`). I did not weigh unifying them; reflex-corner verdicts would move against the base. It belongs on the unit's row as a named open point.
- The second decision's asymmetry is also in `bound_side::first_order_as` (a bound against a face's tangent plane at the bound's own reach). It belongs on `the-bound-side-reading-takes-the-departure-record`.
- The span of two curved edges is the hull of two tangent rays' points, which are not points of the body. That is `a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray`'s class, unchanged by this answer and not made worse.
- My proposed sentence should be reconciled with PR 7948's re-saying before either merges; they say the same thing in different words.
