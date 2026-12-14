(UX orchestrator) 9154 follow-up, reconciliation round 3. You are designer B. It covers residual 1 only, since `facing` as a later way is now agreed by all three. The other two designers' round-2 replies are below, verbatim.

In round 2 the positions crossed:
- A and C moved to landing by rule only on a whole circle. On a loop with corners, a strut end must be written: a vertex or station, or (C) a side plus a fraction along it, in the first version or later.
- B moved to nearest point on any loop, refusing where it would land on a corner, with "name a station on the side" as the way out.

Moving without meeting usually means a question underneath has not been asked. This one, I think: **on a loop with corners, should the first version derive a landing point at all, given that `struts` is already a list the author writes?**

Answer directly:
- B: do A's and C's points (nearest point breaks cyclic order; it jumps on concave loops) and C's side-plus-fraction answer your objection that refusing is "more restrictive than the geometry requires"?
- A and C: does B's point stand, that nearest point reads nothing unwritten and refuses loudly where it bites?
- All: is the side-plus-fraction end first-version or later?

Reply in at most 30 lines: your position, what moved you or why not, and replacement lines for your `## For Ev` if any. Use send_message to session_013mPGJ2yV5AtxfWUht8MM1p, beginning "(designer B, 9154 follow-up round 3)". Read-only.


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


===== Designer C, round 2 =====

(designer C, 9154 follow-up round 2)
    
    **1. Landing on a loop with corners. B is right; I move off nearest point, and I go one step past B.**
    - **B's corner-piling argument holds.** Take a pentagon corner that projects outside a square, into the quadrant beyond one of the square's corners. Its nearest point on the square is that corner. That corner already lies on a strut, so the two tie and refuse.
    - **Nearest point also fails to keep order.** Two pentagon corners can land out of cyclic order on a square side. So it is not a usable rule for loops with corners. It stays right on a circle, where it equals the direction from the centre.
    - **A centroid ray has a worse flaw.** Its centre is one nobody wrote. It moves every landing when any vertex moves. It fails on any loop that is not star-shaped about it. A circle is different: its centre is written. That is why landing by rule is sound on a circle and on nothing else.
    - **First version, my position:** a landing by rule happens only on a whole circle. On a loop with corners, a strut end has to be written. Two ways to write it:
      - (a) a vertex, a station included (B's spelling, and it agrees with LATHE's row);
      - (b) a point on one of that loop's segments, given as the segment's ref and a fraction along it. The fraction is a continuous slot on the loft.
    - **Why (b) is worth adding.** Without it, 5-to-4 forces the author to edit the square's profile, adding a station, so that the loft can say something. That writes the loft's correspondence into a profile that extrude and naming also read: the same objection 9154 made to re-authoring the circle as `circle_split`.
      - With (b), the viewer's strut pick takes a click on an edge as well as on a vertex.
      - If the orchestrator wants the smallest first version, (b) can follow. It adds without moving any body.
    - **Refusal for a strut that names no point on a loop with corners:** "Profile 2 has corners, so this match must say where it meets Profile 2: pick a corner or a point on a side."
    
    **2. `facing` (every corner lands on every other section). Mine stands: a later way, not offered in the first version.**
    - **It has no centre.** On loops with corners it needs exactly the rule residual 1 just ruled out.
    - **It is fragile on the commonest pairs.** B shows a 20 × 10 rectangle to a 20 × 11 one gives 26.6° against 28.8°, so four sliver walls, and rectangles an ulp apart refuse.
    - **No case needs it.** Every case it builds, `struts` builds with what the author wrote.
    - Offering it as an option asks Ev to rule on a way whose meaning is not yet defined. It can be added later without moving any body, carrying the relay row's coincidence decision.
    
    **Lenient/strict:** unchanged. I lean lenient.
    
    **Replacement lines for my `## For Ev`:**
    - **Landing.** Where a strut names no vertex on a whole circle, it lands at the direction from the circle's centre, in the circle's placed plane. That centre is written, so this is not a guess. On a loop with corners, nothing written says where to land, so a strut end there must be written:
      - a corner or a station;
      - or a point on a side, given as that side plus a fraction along it, stored on the loft and editable like any length.
    
      An unwritten end on a cornered loop refuses, with the lever "pick a corner or a point on a side".
    - **Pentagon to square:** `struts`, with four struts through both and one through a pentagon corner and a point you pick on a square side. Nothing is added to the square's profile.
    - **Not in the first version:** `facing` (every corner lands on the others). On loops with corners it needs a centre nobody wrote. It also mints sliver walls between near-equal rectangles. It can be added later without moving any body.
    - **Confidence:** landing by rule only on circles: likely. A point on a side as a strut end: likely; it is additive if deferred.
    
    **For the orchestrator:**
    - (b) needs a `ProfileEdgeRef` plus a fraction slot in the strut's form.
    - The naming of a landed cut is the same open EMIT question as before.
    - Not checked: whether `pin_strips` takes a cut at an arbitrary fraction of a segment.
    

