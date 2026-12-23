# Report: what a sign between two directions out of a corner claims

## Recommendation

**Read the two edges, not their tangents. The side between two edges out of a corner is the side on which one first stands past the band of the other, going out from the corner over the part where both run.**

- **Definite**: there is a known point of one edge whose own stand-off from the other edge's curve is past the band (K·ε), and no point between the corner and it stands more than ε off on the other side.
- **Zero**: every point of the part where both run stands within ε (`AllZero`). The two edges are one curve over the shorter.
- **Refused**: anything else (in band, or no bound is known).

*Stand-off* here is the distance to the other edge's curve, signed about the face's normal. *The part where both run* is each edge from the corner out to the lesser of the two far distances.

**Why.** Every reader uses the sign to order what leaves the corner: which sector holds this edge, which germs pair, whether two corners share material. That order is a fact about where the edges go.
- A tilt that lasts 4e-6 m and moves nothing by more than 1e-12 m orders nothing.
- A stand-off past the band orders the edges, provided they have not already stood apart the other way.

DESIGN `[tolerance.epsilon]` already asks for this: an angle's reading "is right where what it decides is true of the geometry to within ε".

**On straight edges nothing changes.** The first and greatest stand-off is the shorter edge's far point, tilt × length: today's reading at the lesser reach.

Confidence: **sure** on the claim and on both halves of its proof; **likely** on the consequences marked below.

## Corrections to the premise

1. **The lever is not the flaw; the tangent is.** The issue asks for a better length to multiply the tilt by. No length works: the pinch's tilt has the wrong sign at every length past 4e-6 m. The missing concept is an order of edges (sure).
2. **`SomeNonzero` alone is not enough.** A known point past the band gives the order only if the edges did not part the other way before it. The parked row's plan ("read at a known point of the edge") lacks that half. It matters where two solids' edges cross again legitimately, as in the census (sure).
3. **Two readings are asked of one sign.** Whether a corner is wider than a half turn (`sector_shape`'s second rung) only picks whether to subdivide. The module says subdividing is sound at every angle, so that choice needs no claim. What the lens needs is the *spike* question (do the two bounds part at all?), which is the order reading.
4. **Main already holds this idea for edges.** Since PR 9727, tier 3 (`crates/topo/README.md`) calls an edge a crease only where the faces' greatest parting over the narrower run, `max(sin θ·s − ½|κ_rel|·s²)`, is past the band. That is the same rule truncated at second order. Neither the brief nor the parked row mentions it.

## What each reader does with the answer (question 1)

| Reader | Uses it for | Definite | Zero |
|---|---|---|---|
| Tier 3 pinch, split's cone corner | does this corner hold another side | orders the sides | the edges are one curve over the shorter: a coincidence, not an order |
| Census, two solids' corners | do the sectors share material | orders the bounds | the bounds are the same bound |
| Cut (`corner_holds`) | which corner a chord starts in | orders | runs along that bound |
| `sector_shape` spike rung | do the bounds part | a thin corner, on a known side | refused as a spike, as today |
| An edge against a face's surface (`bound_side`) | which side the edge leaves on | the same definition, a surface in place of a curve | rides the surface over that part |

**Only edges leaving the same way need the reading.** Edges leaving at clearly different angles are ordered by their tangents, since both readings agree there. The order of three sides then follows from the pairs, as `wedge_holds_tied` already does for pairs handed to it `Ordered`. A cycle among the three pair readings is refused.

**What proves it.** Today's means:
- **Line or circle against a line or circle in one plane**: the stand-off is closed form and has at most one other zero per turn. So the edge keeps one side from the corner to that zero, and one point proves both halves.
- **Any other pair**: a bound over the cover of the part up to the known point, subdivided as needed.
- **A pair with no such bound** (spline, spiric) refuses as not built, never on its tangent.

**No rounding bound enters.** Each stand-off is a length decided against the band, so PR 8299 holds. The known point is a point of the edge inside its span, so PR 9596's rule is met without a new clause.

## Which reading, over which extent (question 2)

**One reading, over the part where both run, at all three sites and in the cut.** `wedge_holds_named` and `corner_holds` become one.

- **Pinch.** Levering at the tested side's own length compares its far point with the *extension* of an edge that has already ended. What the boundary does past that end is another cell's business.
- **Cone's corner in the split.** Its module says it is tier 3's check 9 reading, asked to choose which vertices fuse. That is a structural act, so in band refuses.
- **Census.** Two sectors share material where an end of one lies strictly inside the other, or where both pairs of ends coincide in the same sense. That follows from the order alone, so the probe direction `WedgeSide::middle`, whose length belongs to no geometry, goes (likely).
- **Band-coincident vertices.** The stand-off is measured from the other solid's edge directly, so the gap between the two vertices is already in it. "Within ε until definite" covers the start, and the carried gap (`gap_to`, `placed_at`) is not needed here.

## The dihedral along a curved edge (question 3)

**Related: the same claim, with one more quantifier. Keep it a separate unit.**

- **Same.** In the plane square to the edge at a station, the two faces are two curves out of a point. So the README's first Open item is half answered: hold each face against the other's **carrier**, not its tangent plane, which is nobody's stand-off once a face curves.
- **Different.** An edge has many stations, so its class also says "at every station" or "at some". A crease/tangency verdict also chooses a description, which a corner does not.
- **Still open.** Which stations, and the joint turn at a pole.
- **`lever/line-hinge` is unaffected.** For plane faces about a line, both definitions give the same number.

## What it decides on each body in the evidence

I checked rows marked † with a short numeric script at ε = 1e-9, K = 10. The rest are by hand or from the reports.

| Body | Today | Under this |
|---|---|---|
| † Pinch, radii 2 and 1, tilt 1e-6 | crossed (false) | outside: past the band at 2.0e-4 m, after at most 1.0e-12 m inside. Valid |
| † Lens of radius 1000 | definitely convex (false) | Zero (greatest gap 4.0e-10 m): refused as a spike |
| Ellipse 10×1 against a circle 1e-8 off its curvature | valid at the pinch; `corner_holds` would say inside | outside (5.1e-13 m inside, then 8.9e-3 m clear). Valid |
| Corner reaching 1e-3, line reaching 1, tilt 5e-9 | crossed at the pinch, tied in the cut | Zero over 1e-3 m: a coincidence of two edges, owed a record |
| Arc tilted out 0.9e-9 and bending back (the two-readings row) | In (false) | Zero: along the bound |
| † Arc past a half turn, tangent to a side but for ±5ε | reflex for one sign (false) | the same side for both signs, past the band at 1.4e-4 m: a thin horn |
| Two circles with centres 5.5e-9 apart | definitely convex | in band: refused |
| Link probe, tilt 1e-5, relative curvature 1/m | the tilt's side | the bend's side (the tilt lifts at most 5e-11 m) |
| Dome's equator | crease at margin 1.0 | still a crease, at a real point's stand-off (not recomputed) |

**What newly refuses.**
- Edges whose first excursion peaks between ε and K·ε and then turns back. At relative curvature 1/m that is a tilt of about 4.5e-5 to 1.4e-4 rad. In one valid body, an edge must end before the two cross back, within about 0.3 mm. I do not think anyone writes this naturally (likely).
- The near-tangent horn: the star refuses it as a spike, as it does an exactly tangent one.
- Spline and spiric pairs leaving the same way, until their bound is built. **Count these on the demos before landing**; it is the one class that could be natural.

## Ratified text to change

1. **`crates/geom-core/README.md`, "*Two directions*".** Ev let this through on PR 7634 with a reservation ("still not sure if it is fully sound"). Proposed text:
   > *Two edges out of one point.* Which side of one the other lies on is the side on which it first stands past the band of the other's carrier, going out from the point over the part where both run. It is proved by a known point standing past the band there, and a bound from above showing that no point before it stands off the other side by more than the zero. Zero is `AllZero` over that part. A tilt between their tangents proves neither where either edge curves. Between straight edges the known point is the shorter one's far end, and its stand-off is the tilt times that length.
2. **Same section, the claims.** The second half of the proof is a one-sided claim about every point. It needs a name beside the three types. I suggest one type for the whole verdict, holding its known point and its cover; the name is Ev's call.
3. **DESIGN `[topology.tiers]` item 3** ("reads the side one order down"; Ev approved it on PR 9070, "looks good!"). The principle, that tier 3 settles the side once for every reader, stands and is strengthened. "One order down" and "jet-determinate" should be marked as today's means: on the ellipse pair, second order gives the wrong side. Legality then reads "only where the two are decided apart". This can be a second question or wait.

## Alternatives, and why each lost

- **Two-stage jet**: does the tilt's excursion pass the band, and if not, take the curvature's side (PR 9727's shape). This is the closest rival. It is right on every circle and line row above and simple to build. It loses because a truncated jet has no bound over the extent: it reads 1.25e-7 m inside on the ellipse, where the truth is 5.1e-13 m. It is a fair *means* wherever the remainder is bounded.
- **Exact order at the point** (tangents, then curvature, with no length). It decides signs inside the band and keeps the false pinch.
- **Any known point past the band** (`SomeNonzero` alone). Two points can answer oppositely, so the choice of point decides the order.
- **Charge the bend against the tilt and refuse the remainder.** Sound, but it refuses the valid pinch and the horn, which have a clear answer.
- **`AllNonzero` over the part.** Never provable: the edges meet at the corner.
- **Leave it, and document the sign as the tangents' turn.** Readers act on it as an order, so they stay wrong.

**Reversibility.** Good. The definition sits behind one reading, and its means can change alone.

## What it does to the waiting rows

- **`sector-bounds-pack-…`**: a side holds its edge (curve, span, sense). No vector carries a length, so the row's subject goes for edges. A divider (a direction with no edge) is read at a point decided to lie in the face, which also answers the parked row's worry about a boundary cutting in before the arm.
- **`the-bound-side-reading-…`**: takes the edge, not the departure record. The non-monotone jet, the two-readings jet, `conic_bend_side`'s `extent` and the tie's separate witness all go.
- **`two-both-bounds-doors-…`**: corners stop using either door. Unify what remains for dihedrals and faces. The gap rule loses its corner callers; the slack rule in the link is untouched.
- **PR 8972, decision 2** (a direction's side of a face's plane is read no further than the face runs) is this rule's "part where both run" with a face as the second party. Build it on the same reading.

## For the orchestrator

- **Suggested single question for Ev:** "Is the side between two edges leaving a corner the side on which one first stands clear of the other, rather than the side its tangent points to?" The pinch is the worked example, and it wants a sketch.
- **Not checked:** the spline and spiric cost; whether tier 3 hands on a coincidence between two *vertices* sharing a point key (`tied_vertex_errors` pairs sides per vertex, so probably not, and the 1e-3 row needs it); the dome's 0.7071; Ev's approval of PR 9727's crease text.
- **Off the question:** `tied_vertex::read_tie` keeps a second-order side as a fact. If the ellipse and circle met at *one* vertex, it would keep the wrong side, by the same arithmetic as the pinch row (likely; no body built). It belongs on the parked row.
- **Brief:** accurate where I checked it. It omits PR 9727 and PR 8972's decision 2, which both bear on the answer.

