(UX orchestrator) 9154 follow-up, reconciliation round 3. You are designer A. It covers residual 1 only, since `facing` as a later way is now agreed by all three. The other two designers' round-2 replies are below, verbatim.

In round 2 the positions crossed:
- A and C moved to landing by rule only on a whole circle. On a loop with corners, a strut end must be written: a vertex or station, or (C) a side plus a fraction along it, in the first version or later.
- B moved to nearest point on any loop, refusing where it would land on a corner, with "name a station on the side" as the way out.

Moving without meeting usually means a question underneath has not been asked. This one, I think: **on a loop with corners, should the first version derive a landing point at all, given that `struts` is already a list the author writes?**

Answer directly:
- B: do A's and C's points (nearest point breaks cyclic order; it jumps on concave loops) and C's side-plus-fraction answer your objection that refusing is "more restrictive than the geometry requires"?
- A and C: does B's point stand, that nearest point reads nothing unwritten and refuses loudly where it bites?
- All: is the side-plus-fraction end first-version or later?

Reply in at most 30 lines: your position, what moved you or why not, and replacement lines for your `## For Ev` if any. Use send_message to session_013mPGJ2yV5AtxfWUht8MM1p, beginning "(designer A, 9154 follow-up round 3)". Read-only.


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
    

