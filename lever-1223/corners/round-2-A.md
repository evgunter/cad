# Corners fork, round 2: designer A

## 1. Recommendation now, as a final state (likely; unchanged in substance, three points sharpened)

The order of two edges round a point is read from the edges' own points, never from their tangents. It is one reading, used at every site (tier 3's pinch, the split's cone corners, the census, the cut):

- **Side.** Going out from the corner over the part where both run, a known point of the shorter edge stands past the band (K·ε) off the other edge, and no point before it stands more than the zero (ε) off on the other side. The claim holds the part it was proved on, and a reader may not use it past that part.
- **Together.** Every point of the shorter edge is within ε of the other, over the whole part where both run (`AllZero`).
- **Refused** otherwise: in band, or unread where no bound exists.

Sharpened since round 1:

1. **The stand-off is from the other edge's curve where that edge runs**, signed about the face's normal. A surface through the curve is a means, usable only where it is shown to cut the face squarely enough.
2. **The other-side tolerance is the zero, not "not past the band".** An excursion between ε and K·ε the other way refuses.
3. **The every-point half is a claim of its own**, held against either a curve or a surface, so the wall-against-split-plane fork uses the same type:
   - `NoneAcross(side)`: no point of the extent stands past the zero on the other side. Proved by a bound over the cover, decided Zero or beyond.
   - Side is `NoneAcross` plus `SomeNonzero` at a point of the same extent.
   - `AllNonzero` is the case where the bound itself is past the band; `AllZero` is `NoneAcross` both ways.

Straight edges are unchanged: the shorter edge's far vertex is the known point, and its stand-off is today's number.

## 2. What in B's report moved me, and what did not

**Moved:**

- **Curve, not surface.** In round 1 I noted an oblique surface was unsound only for Together. It is unsound for Side's every-point half too: a point within ε of an oblique surface on the wrong side can be far from the curve. So the claim is against the curve, as B says.
- **The census.** B points out that two solids' edges can legitimately cross again. There no crossing check stands behind the corner reading, so my "the crossing check owns later crossings" is not a backstop at that site. The rule itself survives: Side is the first definite side and holds its part.
- **PR 9727** (the orchestrator's fact, also B's point 4). Tier 3 on this tree already classes an edge by the greatest parting over the narrower run, held against the band. So the Crease/Tangency half of the dihedral question, which I called separate and unanswered, already has a ratified principle. What is left for the dihedral is its means and the convexity half.
- **PR 8972 decision 2** confirms the per-pair extent. A side is read no further than the other party runs, which is why `wedge_holds_named`'s own-length lever is the wrong extent.

**Did not move:**

- **B's "one point proves both halves" for line and circle pairs.** It is overstated. One other zero can lie between the corner and the known point, so the means must also show the zero is not before the point. This is a means-level correction, not a design difference.
- **B's "edges leaving at clearly different angles are ordered by their tangents".** I accept it only as a means where the remainder is bounded. The claim is the same Side claim, and a spline with no bend bound does not get it from a tangent.
- **One type for the whole verdict** (B's suggestion). The wall fork needs the every-point half without a witness, so I hold the two-piece form in point 3 above.

## 3. Whether my round-1 arguments are answered

- A fourth, one-sided claim is needed: B agrees.
- The sign is unique whichever nested part proves it: B's "first stands past the band" is the same rule.
- Together only over the whole common part: B agrees.
- One predicate replaces `corner_holds` and `wedge_holds_named`, and the gap machinery goes: B agrees.
- A drawn direction is held against, never levered: B instead reads a divider at a point decided to lie in the face. The two are compatible. An edge against a divider needs no divider point; a divider against a face's plane does.
- The corner's own turn at a near-straight join: B's point 3 answers it (that rung only picks whether to subdivide).
- Feasibility of the cover bounds: still unmeasured by either of us.
- The dihedral's class as a separate question: superseded by PR 9727, as above.

## 4. The five points to settle

- **How far off the other side before the definite point:** within ε (decided Zero). Between ε and K·ε refuses. The uniqueness of the sign depends on it, and a 5ε excursion is not one the band can call nothing. B and I now agree.
- **Curve or surface:** the curve, over its span. A surface is a means under a squareness bound. Agreed.
- **Separate, then later cross:** the reader is owed the first definite side, with its part. The later crossing is not the corner's finding. Where a crossing is illegal (one loop), the crossing check reports it; in the census it is legitimate. Agreed.
- **A spline pair with no bound:** it refuses as unread, never on its tangent. A control-hull bound against a line or plane may already serve many of them (not measured). Both of us say: count them on the demos before landing. If the count is not small, that class goes to Ev under PR 8299.
- **DESIGN `[topology.tiers]` item 3, "one order down":** it has to change with this, in the same PR. Its sentence "legal there only where that reading decides it (jet-determinate)" is a rule about which bodies are legal, not a description of a means:
  - Under it the ellipse-against-circle pair keeps the wrong side as a tier-3 fact (B's `read_tie` finding).
  - Left alone, the README and DESIGN would state two different rules for the same side.
  - The principle, that tier 3 settles the side once for every reader, stays. "First order" and "one order down" become today's means where the remainder is bounded.
  - B would allow this to wait; I would not.

## What still separates us, as questions Ev could rule on

1. **Does tier 3's legality at a common tangent change now?** That is: "legal where the edges' points decide the side", in place of "where the second-order reading decides it". The alternative is to change only the README bullet and leave DESIGN for later. A says now; B says either.
2. **Is the every-point one-sided claim its own type?** A says yes (`NoneAcross`, composed with `SomeNonzero`), so the wall fork uses it bare. B says one type for the whole corner verdict. This is a structure question the orchestrator can settle if the wall fork's designers agree it needs the bare claim.

Nothing else separates us on the corner itself.

**Not checked this round:** Ev's own words on PR 9727, PR 8972 and PR 7634 (GitHub is unreachable from here; B reports a reservation from Ev on 7634). I did not rerun B's numeric rows.
