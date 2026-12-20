# Moving corner, round 4: designer A

**One rule answers 1 and 2: a corner is read from the spelling its separator is built through.** A face's corner at a vertex has three spellings that tier 3 ties together: the end of either of its two edge carriers, and the stored vertex. Today `two_edges` takes the first edge's, whatever separator reads it. Under a plane through edge E the corner is E's end; under a vertex-alone plane it is the stored vertex. Each read then has one residual and one recorded fact, and no sum arises.

## 1. The off-edge corner on a line plane (S2)

**Covered, by re-presenting from E.** (`likely`)
- E is always one of the corner's two edges on that face: the plane lists an edge of the pair, the corner is at an end of it, and the loop passes the vertex once. So the choice is always available.
- The read is then the agreed one: along-part zero by construction, residual from check 5 on E.
- I would not take the other route (the other edge's end, plus both ends' residuals at the vertex). It is three facts where one is to be had, and it needs a sum.
- *What re-presenting costs, to check before building:* the frame's second axis runs from E's end toward the other edge's far end, so the other edge's line misses the origin by its end residual. Today's frame has the same miss with the edges swapped. If the presentation's containment claim already concedes that (the module docs' ε concessions), nothing is added. I did not verify that it does.

## 2. The vertex-alone plane (S3)

**As presented today, it is two parts, both bounded, neither unrecorded:**
- `n·(P(L_e(t_v)) − L_e(t_v))`: the edge on the face. Check 5, at `T`, at the band.
- `n·(L_e(t_v) − v)`: the carrier's end at the vertex. The edge certificate's `carrier_endpoint_start`/`_end`, at `T`, at the band, with `max_residual` kept.

**The sentence covers the kind, not the count.** Both are "lies on … only to within its residual". But two band-zero facts side by side bound the offset by 2ε, and the sentence holds the concession "within ε on its own … not summed".

**So present the corner from the stored vertex under this plane.** (`likely`)
- The offset is then `n·(P(v) − v)`: the vertex on its face's surface. That is the sentence's own words, and one fact: check 3's point incidence (C's citation, `validate.rs` about 8970; I have not read it).
- This fits how the piece is used: a piece tagged with its vertex is read under planes through that vertex alone (`parted_at_its_vertex`).
- *Fallback, if the apex cannot move:* sum the two kept margins and decide the sum zero at the band. It keeps the level, but check 5 must then keep its margin, not only its pass.

## 3. The frame part

**Confirmed: it rests on a fact in the reals, and the enclosure's width is irrelevant.** (`sure` for the argument, `likely` for its two conditions)
- At each member the corner is exactly the plane's map of that member's carrier end. With an orthonormal frame, its distance from the carrier end is the carrier end's distance off the plane. Check 5 decided that zero at the band at `T`, so at every member of the leaf.
- The 5.5e-2 is two enclosures of one moving point subtracted. It measures the motion, not the residual. Nothing in the agreed read reads it.
- The lane's remark ("needs the corner taken as L_e itself") does not follow. The corner need not be re-spelled; its offset from L_e is conceded, not computed.
- Two conditions the unit must pin:
  - check 5 read the same carrier, the same end parameter and the same plane the presentation uses (the lifted values must be enclosures of the `T` values check 5 read);
  - the frame's orthonormality is by type or its slack is added. B named "frame rounding"; it belongs in the bound.

## 4. Anything for Ev?

**No, provided each read rests on one recorded fact, or on a decided sum.** (`likely`)
- Extending to S2 and S3 this way changes only the means. The principle's words and its level are untouched, and under S3 the means comes closer to the sentence than today's does.
- **It becomes Ev's only if the unit concedes two band-zero facts side by side.** That moves the level from ε to 2ε against "not summed", which is a change in what the clause decides.
- No part lacks a recorded bound for plane faces and line edges. Curved faces have no check 5, stay read by value, and are not in the measured asks.
- The "Today's means" sentence I gave in round 3 needs one more clause for the vertex-alone plane: "…and under a plane through the vertex alone, by tier 3's reading of the vertex on the face."

## Confidence, and what moved

- The rule (spell the corner from the separator's anchor): `likely`.
- That S2 ∪ S3 under it cures all seven asks: `likely`. The switches zero exactly the reads the rule replaces with a passed fact.
- No decision for Ev: `likely`.
- **Moved since round 3:** the measurement confirms the gap I flagged (S1 certifies nothing; the slot needs S3 alone). I had the decided sum as the unit for the chain case. I now put re-spelling first and the sum as its fallback, because re-spelling leaves one fact per read and matches the sentence word for word.
- **Did not move:** nothing is assumed zero but the along-part; every conceded part names the tier 3 fact that decided it.

Not checked: check 3's text; that the presentation already concedes the second edge's end residual; whether a `Zero::Point` piece under a line plane and under a vertex-alone plane can be one stored piece with two corner spellings, or must be presented twice.

designer A
