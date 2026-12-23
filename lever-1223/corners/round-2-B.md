# Corners fork, round 2: B

**A and I propose the same design.** One real difference is left: how far a point may stand off the other side first (section 4).

## 1. Recommendation, whole

**The side between two edges out of a corner is read off the edges, not their tangents: it is the side on which one first stands past the band of the other, going out over the part where both run.** *Stand-off* is distance to the other edge in the face, signed about the face's normal. That part runs out to the lesser of the two far distances.

- **Side** (definite). On an initial part, from the corner to a point known on the edge: no point stands more than ε off on the other side, and the known point stands past K·ε on this side. The verdict holds that part and claims nothing beyond it.
- **Together** (Zero). `AllZero` over the whole part where both run. On less it proves nothing, since any two curves out of one point are Zero near enough to it.
- **Refused** otherwise: in band, or unread where no bound is known.

**The one-sided half is a claim of its own, and it serves both forks:** *no point of this extent stands off this carrier toward that side by more than the zero.*
- It is proved by the end of the cover's range on that side, decided Zero or of the other sign. `AllZero` proves it for both sides, `AllNonzero` for one.
- It proves no contact and no definite side. A reader who needs "and it does leave" adds a `SomeNonzero`.
- A corner uses it over an initial part of an edge. A curved wall against the split plane uses it over the whole face.

**One reading at the pinch, the split's cone corners, the census and the cut.** The order of three sides comes from their pairs: pairs clearly apart by tangent, pairs leaving the same way by Side. A cycle refuses.

**A direction with no edge** (a divider, a chord's aim) is a line the edge's points are held against. Its own side of a surface is read at a point decided to lie in the face.

**The principle is not new.** It is `[tolerance.epsilon]`: a reading is right where what it decides is true of the geometry to within ε. On PR 9727 Ev said two such rules "seem to follow directly from 'geometry has to be correct to within epsilon'" and were design questions only because means "were made into rules when they shouldn't have been". So the README bullet should state this as how corners meet ε, not as a new rule.

## 2. What moved me in A's report, and what did not

**Moved:**
- **Uniqueness is proved, not assumed.** Initial parts are nested, so a smaller part's known point lies in every larger one and two proved Sides cannot disagree. "First" is then well defined without finding the first point.
- **A drawn direction is held against, never levered.** This is cleaner than my "read it at a face point", which I keep only for its side of a surface.
- **A surface through the edge as today's means.** The claim doors (`all_points_as`, `some_point_as`) take a `Surface` and no curve, which I had not checked.
- **Spline hulls give ranges.** A spline edge against a line or circle edge is readable, so my "spline pairs refuse" was too broad.

**Did not move me:**
- **"Decided not past the band" on the other side.** See 4.
- **"An oblique surface is sound for Side and unsound for Together."** It is unsound for half of Side too. An oblique surface under-reads the in-face distance, and the one-sided half is a bound from *above*. Only the known point survives obliquity. Both halves from above need a surface square to the face, or an in-face distance.

## 3. My earlier arguments

- **`SomeNonzero` alone is not enough; no lever on a tangent works; `wedge_holds_named` and `corner_holds` become one:** A agrees, on the same reasons.
- **Two-stage jet loses on the ellipse:** stands. A rejects it as "third order fails as second does now".
- **Half-turn sign needs no claim; the census's `middle` probe goes:** not answered. A is unsure every reader can drop the turn. I hold it as likely, to be checked reader by reader in the unit.
- **Near-tangent horn is refused by the star as a spike:** not answered. A gives its Side but not what the star then does. It stands.
- **Dihedral related, carrier not tangent plane, separate unit:** A agrees. PR 9727's parting is this reading cut off at second order.
- **PR 8972 decision 2 is this rule with a face as second party:** I overstated it. Its exception (a direction whose foot lies decidedly outside the face keeps its own extent) is not covered here. Keep that text as Ev approved it.
- **DESIGN item 3 "can wait":** withdrawn; see below.

## The five points

1. **How far off the other side first: within ε.** Section 4.
2. **Edge's curve or a surface: the claim is against the edge's curve.** A surface through it, square to the face, is today's means:
   - In a plane face, a line gives a plane and a circle a cylinder, and both are exact.
   - An ellipse has no such surface, so hold the other edge's surface against it. For two ellipses, bound the distance from both covers.
   - If the claim named the surface, its choice would change what is claimed.
3. **Edges that separate and later cross: the reader is owed the order on the part the verdict holds, and nothing past it.** The crossing is the crossing check's finding. In the census it is a legitimate later meeting. If they cross back before either stands past the band, that stretch belongs to the corner's own meeting. The crossing check must not report it separately; neither of us checked that it does not (the pinch's arcs do this at 4e-6 m).
4. **Spline pair with no bound:**
   - Refuse it typed, as *not built*: never as in band, never Zero, never by its tangent. This covers only pairs leaving the same way.
   - A bound can always be built from the two edges' covers, so this is a stage, not a limit.
   - Count it on the demos before landing. On PR 9374 Ev set the measure: up to 2 broken demos is a P0 to file, more comes back.
   - Tier 3's pinch check skips spline sides silently today. DESIGN item 3 says it refuses where it cannot read a meeting's sectors, so this moves toward the ratified text.
5. **DESIGN `[topology.tiers]` item 3 has to change with this, in wording, not principle.** Two sentences become false at a vertex:
   - "First order settles it wherever they leave along different directions" gives the pinch the wrong side.
   - "Reads the side one order down" gives the ellipse pair the wrong side (1.25e-7 m inside by the jet, 5.1e-13 m in truth).

   Keep "tier 3 settles, once for every reader, the side". At a vertex, say the side is the one on which one first stands past the band of the other, and the body is legal there only where that is decided. Mark the orders as today's means. The ends of an edge (cusp, slit) keep their jet-determinate rule; this fork does not touch them. Ev approved this text on PR 9070, so it goes in the same `[ev]` PR as a consequence, not a separate question.

## 4. What still separates us

**Question for Ev: "When one edge first strays to the other side by more than ε but not past K·ε, and then stands clear on this side, does the kernel read this side, or refuse as in band?"** I say refuse; A's text reads this side.

*Example, ε = 1e-9, K = 10.* Two arcs leave a corner 1e-4 rad apart with relative curvature 1/m. One runs inside the corner for 2e-4 m, by at most 5e-9 m, then stays outside for good. A reads "outside". I refuse.

**For refusing:**
- "Outside" is false of that body by 5ε, and `[tolerance.epsilon]` allows ε.
- `[verdicts]` makes a length between ε and K·ε indeterminate, so whether that excursion is real is exactly what cannot be said. Dropping it acts as if it were Zero.
- The same claim has to serve the wall. A face bulging 5ε through the split plane, called "on one side", leaves 5ε of material on the wrong side uncut.

**For A's:** `[verdicts]` says "not past K·ε" is itself a decided statement, and uniqueness holds under either bound. So A's version is coherent. It is a weaker claim, true to K·ε and not to ε.

**Cost of refusing.** Tilts of about 4.5e-5 to 1.4e-4 rad at relative curvature 1/m. In a valid body an edge must also end before the two cross back, within about 0.3 mm. I do not expect anyone to write that (likely).

If A accepts this on the wall's account, nothing is left to rule on here, and Ev's question is the design itself: "Is the side between two edges leaving a corner the side on which one first stands clear of the other, rather than the side its tangent points to?"

## Confidence

- **Sure:** the claim; both halves of its proof; that obliquity breaks the one-sided half; that DESIGN's two sentences are false on the pinch and the ellipse.
- **Likely:** ε over K·ε; no natural class newly refuses apart from spline pairs, which are uncounted.
- **Not checked:** how tight the cover ranges are on arcs (A's point, and the main feasibility risk); the crossing check near the corner; whether two vertices on one point key hand on a coincidence.

