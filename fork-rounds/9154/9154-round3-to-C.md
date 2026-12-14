(UX orchestrator) 9154 follow-up, reconciliation round 3. You are designer C. It covers residual 1 only, since `facing` as a later way is now agreed by all three. The other two designers' round-2 replies are below, verbatim.

In round 2 the positions crossed:
- A and C moved to landing by rule only on a whole circle. On a loop with corners, a strut end must be written: a vertex or station, or (C) a side plus a fraction along it, in the first version or later.
- B moved to nearest point on any loop, refusing where it would land on a corner, with "name a station on the side" as the way out.

Moving without meeting usually means a question underneath has not been asked. This one, I think: **on a loop with corners, should the first version derive a landing point at all, given that `struts` is already a list the author writes?**

Answer directly:
- B: do A's and C's points (nearest point breaks cyclic order; it jumps on concave loops) and C's side-plus-fraction answer your objection that refusing is "more restrictive than the geometry requires"?
- A and C: does B's point stand, that nearest point reads nothing unwritten and refuses loudly where it bites?
- All: is the side-plus-fraction end first-version or later?

Reply in at most 30 lines: your position, what moved you or why not, and replacement lines for your `## For Ev` if any. Use send_message to session_013mPGJ2yV5AtxfWUht8MM1p, beginning "(designer C, 9154 follow-up round 3)". Read-only.


===== Designer A, round 2 =====

(designer A, 9154 follow-up round 2)
    
    **1. Landing on a loop that has corners. B is right, and I move to refusal.**
    - **Corner piling is real.** Take a regular pentagon of radius R around a square of half-width a, with 0.81R &gt; a.
      - The pentagon's corner at −54° projects to (0.59R, −0.81R). That point lies beyond the square's corner in both x and y, so its nearest point is the corner itself.
      - Two such corners land on the square's corners. They tie with the square's own vertices and fall out of order.
    - **Nearest point breaks two other ways.** It does not preserve cyclic order in general, and on a concave loop it jumps.
    - **A centroid ray does keep the order**, for a loop that is star-shaped about its centroid. But it is the one derived, unwritten quantity left in the design, and all three of us marked it unsure.
    - **First-version rule:** a strut lands only on a loop with no corners. That is a whole circle, read from its own centre in its placed plane, a centre the author wrote. A strut end on a loop with corners must name a vertex there. A station counts, since `struts` may name one.
    - **What that buys:**
      - nothing in the first version derives a centre;
      - `in_order`'s landing (circles only) is unaffected;
      - 5-to-4 builds by writing a station on the square and naming it.
      - Under by-run the station adds no extrude wall, so it does not leak the loft's choice into the other verbs. That was 9154's objection to re-authoring the circle, and it does not reach a station.
    - **Later, additive:** a strut end written as a point along a segment, at a stated fraction. It is written too, needs no centre, and spares the station.
    - **I withdraw** "nearest point of the loop" from my round-1 reply.
    
    **2. `facing` (every corner lands on every other): later, not optional now. My position stands.**
    - It is the only way that needs both open pieces at once: a centre for loops with corners (residual 1, unsure) and a coincidence decision. B's own numbers show the cost: a 20 × 10 rectangle to a 20 × 11 one gives four sliver walls, and rectangles an ulp apart refuse.
    - Offering it now would put an unsure definition in front of Ev for a case that already builds with `struts` plus a station.
    - Adding it later moves no body, and the relay row carries its coincidence decision.
    
    **The lenient/strict sub-fork:** unchanged, I lean lenient.
    
    **Replacement lines for my `## For Ev`:**
    - **Landing.** A strut lands, meaning it cuts a loop where it names no vertex, only on a loop with no corners: a whole circle, at the direction from its own centre, in its placed plane. On a loop with corners, every strut names a vertex. A station on a side counts, once a strut names it.
    - **The table's pentagon-to-square row:**
      - `in_order` refuses: "Profile 1 has 5 corners and Profile 2 has 4. Matching in order needs the same number." Lever: write struts.
      - `struts` builds: four struts through corners on both, and one through the fifth pentagon corner and a station written on a square side.
    - **Later, additive, moving no body:**
      - a strut end at a stated point along a side, sparing the station;
      - `facing`, where every corner lands on every other section, the 9-wall transition piece. It needs a centre for loops with corners (the area centroid is the candidate) and a coincidence decision, and it slivers near-equal rectangles.
      - equal shares by length.
    - **Confidence:**
      - landing only on corner-free loops in the first version: likely;
      - nearest point piling onto corners: sure (by construction above);
      - `facing` later rather than optional now: likely.


===== Designer B, round 2 =====

(designer B, 9154 follow-up round 2)
    
    **1. Landing on a loop with corners: I move to A and C. First version: the nearest point of the loop.**
    - My corner-piling argument is right as geometry, but it bites the wrong thing. Projected into the loop's plane, a point outside both slabs of a square (beyond a corner in x and in y) has that corner as its nearest point. So nearest point sends many landings to corners.
    - That is fatal for a way that lands *every* corner of every section (the later `facing`): most pentagon corners would land on square corners. It is not fatal for a written strut, because the author chose which corner has no partner, and the natural choice is the one standing over a side. A pentagon corner at the top of a coaxial square projects inside the top side's slab and lands in the side's interior.
    - Where the author picks a corner that stands beyond a square corner, the landing is that corner, which another strut already names. That refuses as an ordinary "two struts meet" value, naming both, with the lever "name a station on the side". It is a loud refusal with a way out, not a silent bad body.
    - Nearest point needs nothing unwritten (no centre), is one rule for circles and cornered loops, and agrees with the circle's-centre direction on a circle. A centroid ray needs a centre nobody wrote and a star-shaped loop. Refusing all landings on cornered loops would make the station spelling the only 5-to-4, which is more restrictive than the geometry requires.
    - Refusals this rule carries, each decided under the band: the landing is within the band of a corner of the landed loop; the nearest point ties (a concave loop, or a corner on a circle's axis); the landings fall out of cyclic order.
    - So I withdraw "until Ev names a centre, refuse". No centre question goes to Ev in the first version.
    
    **2. `facing` (every corner lands on the others): I move to A and C. A later way, not offered in the first version.**
    - It needs two decisions the first version does not: the coincidence rule (the relay row), and a landing rule other than nearest point, since residual 1 shows nearest point piles its landings onto corners. That second one is the centre question, and it belongs with this way, where it is actually needed.
    - Nothing in the first version needs it: `struts` builds 5-to-4, and `in_order` builds square-to-round and rectangle–circle–rectangle.
    - It stays additive: adding it moves no body.
    
    **Lenient/strict:** unchanged, lenient.
    
    **Replacement lines for my `## For Ev`:**
    - **Ways in the first version:** `in_order` and `struts`. Later, additive: every corner of every section landing on the others (a pentagon to a square in nine walls with nothing written), which needs a rule for coinciding cuts and a centre to face from.
    - **Landing:** where a strut names no vertex on a section, the loft cuts that loop at its nearest point to the strut (current means). On a circle that is the direction from the circle's centre in its placed plane. On a loop with corners it lands inside a side when the strut stands over that side; where it would land on a corner, it refuses and names the two struts that meet, and the way out is a station on the side, named by the strut.
    - **Withdrawn:** the question of which centre a landing reads, and `facing` as a first-version option.
    - **Confidence:** nearest point as the first rule: likely (the slab argument is geometry, not run). That a written 5-to-4 strut normally stands over a side: likely.
    
    Read-only; nothing edited or pushed.

