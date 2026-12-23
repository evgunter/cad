# Fork 5, the lens node: Designer B

## Recommendation

**Tier 3 keeps the lens as a fact of the vertex, the embedding question reads it, and the text stays as PR 9753 left it but for one clarifying sentence.** The fact is one per pair of faces whose corners overlap in one tangent plane at V: which end of the wedge they close to (cusp, wedge 0, or slit, wedge 2π), and their relative curvature. The question stops levering a curvature at the pair's extent. Confidence: likely.

The reason is that tier 3 already reads this number and then drops it. Check 4 reads a crease whose sine closes at an end of its edge "one order down there" (`geom_brep::contact::end_read`, `decide_cover`). `WedgeWalk::contact_class`'s doc says "whether its faces close flat or folded at that vertex is the vertex's to read". The test `a_fillet_mitre_closes_flat_at_its_corner` says that when they close folded, "the vertex reads the tie". Nothing at the vertex does: `tied_vertex` pairs edges, and no two edges are tied at a lens.

## Premise check

The statement's facts hold, but "tier 3 keeps nothing at a lens node" understates it: tier 3 decides the lens's second-order fact twice, once per arc, and keeps neither.

- **The closing rate is the lens's curvature.** Along a shared arc the faces' normals part at the rate of the relative second fundamental form q, taken between the arc's direction and the direction across it. For q = μ·ℓ_e·ℓ_f (ℓ the two arcs' linear forms) that rate is nonzero exactly when μ ≠ 0.
- **Checked numerically** on the unit bicylinder: sine/s → √2 along the arc, and (x_A − x_B)/(ℓ_e·ℓ_f) → 0.5 across the whole sector.
- **What the issue is evidence of:** DESIGN defines the body's tangency over pairs of *cells*, and the code's `TiedVertex` is a pair of *half-edges*. The face–face kind has no home, so its reading was built in the question (`lens` finds it again by `curves_lean`; `pencil` decides it by `curves_off`).

I do not reject the framing. One sharpening: the question is where the fact check 4 already decides is kept, not whether tier 3 should start reading something new.

## Why it is the body's, and tier 3's

- **By PR 9753's test it is the body's.** With μ of the other sign the two sheets swap sides and the material between them inverts, so the body is not valid whichever way it bends.
- **Every ruling points the same way.** PR 8059 (Ev: "sounds good!") says tier 3 decides a tied vertex. PR 8077 (Ev: "the proposal sounds good!") says the lens is one. PR 9070 (Ev: "tier 3 sounds good!") repeats it. All are agent-written text that Ev approved; Ev's own words on 9070 asked for "what tier 3 is for", which is the cell-pair definition.
- **`[topology.tiers]` item 3** says tier 3 settles the side "once for every reader". A door returning tier 3 alone passes a lens today with nobody having kept which way it bends.

## The final state

**Tier 3.** Where check 4 reads a crease closing at vertex V and the faces' outward normals are opposed there (folded), it hands the vertex that reading. Tier 3 then keeps one face tie per (V, face pair):

- the end (cusp or slit);
- the relative curvature as an enclosure, for the depth and the recourse;
- no arm.

At a lens both arcs report, and they must agree; a disagreement refuses. Flat closing (normals equal, the fillet mitre) is no tangency of overlapping corners and keeps nothing. A closing rate that does not decide refuses at tier 3, naming the vertex and the two faces, as `TiedVertexUnread` does for edges.

**The one-shared-arc shape (PR 9903).** There q = ℓ_e·m, and it is one sign over the corner only if m has no root inside it. Two facts tier 3 already decides give that:

- m at the shared arc is the arc's closing rate;
- m at the far rim is the normal component of the edge tie's `parting` (Meusnier).

Tier 3 composes the face tie from those two and refuses where their signs differ. The question then reads one kind of fact in both shapes. `arc_pencil`'s "P₂ clears the corner", levered at the pair's extent, is that same check done in the wrong place.

**The embedding question.**
- `lens` and `one_arc_node` look the face tie up; they no longer infer the tangency from classes and lean.
- `pencil` and `arc_pencil` keep their proof work: the planes signed at first order over the cell, and R conceded as a distance.
- `curves_off` and `extent_of` go. The pencil's side is held to the fact as `held_to_turns` holds it to the arcs' classes; a contradiction refuses.
- With no face tie at a vertex where both faces are stuck, it refuses `SecondOrder`, naming the vertex and "tier 3's face tie", as the text already requires.

**How 8533's two readings fit the lens.** In the arcs' own coordinates (a = P_e, b = P_f) the separator is μ·a·b + R. The first derivative across either arc vanishes at V, so order two is read. The order-two derivative is the mixed one, ∂_a∂_b = μ, one number over the whole piece. It is not the curvature along a ray, which falls to zero at the rim and would make the depth unbounded. That is why the product form is the right reading, and it is what the clarifying sentence states.

## DESIGN text

No decision changes. I propose one addition, after the "two faces at a vertex" bullet's paragraph ("There the second derivative is…"):

> Where the two faces share an edge at that vertex, their relative curvature is zero along it, and past the vertex they part across it at first order. So there the relative curvature is read across each shared edge: it is one number over the corner, and its sign is the side.

And in the sentence "tier 3's fact where it holds one (an end, a tied vertex)", say "a tied vertex, of two edges or of two faces". `rest_facts.rs` and `tied_vertex.rs` docs follow the code.

## What it costs and what it refuses

- **Cost:** a vertex-keyed map in `Tier3Facts` (carried by `moved`: the end is material, so isometry-invariant); check 4's closing read returned instead of dropped; a refusal rung; the question's two finders and two levers replaced by a lookup.
- **Still certified:** equal-tube copes (cylinder lenses).
- **Refuses:**
  - a closing rate tier 3 cannot decide (third-order contact);
  - a lens of cones or spheres. Tier 3 now holds the fact, so the refusal is correctly the question's missing reading rather than an unread corner;
  - two faces tangent at a vertex with overlapping corners and no shared edge there. No witness; not built; must refuse typed.

## Alternatives

- **Carve the lens out as the question's own reading** (restore "the only reading" for face–face). Coherent, but it calls a body's tangency the proof's, contradicts three approved rulings, and leaves check 4's promise to the vertex unmet.
- **Keep nothing; derive the side from the arcs' crease turns.** The turn is the sign past V, not that the rate is nonzero at V. The question would still decide jet-determinacy over a cell.
- **Force the two arcs into `TiedVertex`.** They cross at a right angle; the type would then mean two things.
- **A fact per edge end** (the crease "closes folded at its start"). This is where the code decides it, and it is the close second. It keeps one number twice at a lens and has no home for a rim that is not shared. My recommendation builds the face tie from exactly these reads, so reversing to this later is cheap.
- **Refuse every lens** (the text as it reads, with no build). Honest as an interim for the gate branch, but not a final state.

## Confidence and unchecked claims

- Tier 3 owns it: **sure**.
- One fact per face pair rather than per edge end: **likely**.
- The far-rim composition for PR 9903: **likely**. The mathematics is checked; I did not read 9903's tier-3 side.
- **Unverified:** that check 4's closing read is what passes the lens arcs as `Crease(Convex)` on the bicylinder. I read `end_read` and the mitre test, not a lens row. If lens arcs pass by another route, tier 3's cost grows.
- **Off the question:** `end_read_factor` and `tied_vertex::read_tie` still decide by a rate levered at an arm. PR 8533's "no rate multiplied by a length" is written for the certified pair of cells, so whether it binds tier 3 is unstated. That is a separate clarification for Ev.

Designer B
