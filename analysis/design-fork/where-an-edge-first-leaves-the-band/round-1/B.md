## Designer B report: where an edge that meets what two faces share leaves the band

### Recommendation (likely)
Keep what the clause means, and change how the leave is read. The rule stays: an unshared edge that meets what two faces share may lie within the band of the other face on one piece at each such end, and nowhere else. The point where the edge leaves the band is not decided by a distance. It is decided by a **sign**: over a piece of the edge that holds the leave, the edge's distance to the other face is shown to be **rising**.
- Before that piece, the edge is shown **within** the band, bounded from above by points decided on the face.
- Past that piece, the **rest** is asked its least distance, as a part is.
- No reading is ever decided at the band itself.

What this certifies: the edge's points within the band of the other face form one piece at each end on what is shared. What it refuses:
- (a) a return into the band, named with its gap;
- (b) an edge that never leaves the band;
- (c) an edge whose distance stands still, or peaks at a kink, exactly at the band. This is a reading inside the band: same story and recourse as (a), "move the geometry", or "tighten ε" conditionally, since a smaller ε decides it.

This splits the work the way the clause already splits its proof: a **sign** where a distance cannot decide, a **distance** where it can.

### Premise check (sure)
- **The clause as written does not leave the leave undecided. It refuses every such edge.** "How those distances are read" says "a part, or a rest of an edge, is asked its least distance". The rest runs from the leave point, where the distance is exactly the band. So its least distance (infimum) is exactly the band, never "more than the band". Read literally, every cube refuses: a side face's vertical edge against the top face has distance `d(s)=s`, so its rest's least distance is exactly K·ε. The lane was right to stop. The fault is that one sentence, not a missing rule.
- **Readings of bounds alone can never certify the leave (sure).** Any piece holding the leave point has its lower bound ≤ band ≤ its upper bound. So that piece is neither within nor past, and no bound excludes a second crossing inside it. Concluding anything about that piece takes shape information: a sign (derivative-like) reading. Refining harder never helps. So the fork is between (1) adding a sign, (2) changing what is conceded so that bounds suffice, and (3) a resolution-dependent concession.
- The lane's measurements stand as stated. I did not rerun them. I checked by reading `Keyed::parts_beside` (`near_run.rs`), `part_distance.rs` (`Read`, `past_the_band`, the upper bound from points decided on the face) and the stall unit.

### Ratified text and its provenance
- The second distance and "a part, or a rest of an edge, is asked its least distance" came from `[ev]` PR 8521. That was designer text, recorded in `DESIGN-FORK-LOG.md` row 8521. Ev approved it in passing: "this is probably good, but some of the sentences … extremely long". PR 8608 re-cut it into short sentences and changed no decision. Its principle ("every face is thin at its corner"; the same near-touch must not be refused or certified according to whether the edge touches a shared vertex) is from the PR body. Ev did not address it in Ev's own words. On PR 8452 Ev left "say if you want it refused" unanswered.
- "So nothing asks where on the face the least is attained" was the orchestrator's text after Ev's PR 8452 question ("do we actually need the nearest point…"). Ev's point was that a bound needs no nearest point. The sign at a leave needs no point either, but it does enclose where the face may be nearest. That sentence should be narrowed: "no distance asks …; the sign at a leave encloses where it may be and finds no point." **Ev may push here.** Say so in the PR.

### Proposed `[topology.tiers]` text (principle first, means marked)
Second distance:
> **The rest of an edge that meets what they share.** An unshared edge that does meet what they share is within the band of the other face beside each of its ends there, since every face is thin at its corner. Followed from each such end, it leaves the band once, and the rest of it is more than the band from that face. An edge that never leaves the band refuses. An edge of no extent is its vertex and is asked nothing here.

In "How those distances are read":
- Change "A part, or a rest of an edge, is asked its least distance…" to "A part, or the rest of an edge past where it leaves the band, is asked its least distance…" (rest of the bullet unchanged).
- Add:
  > Where an edge leaves the band, its distance to the other face is the band itself, so no distance decides it there at any resolution. The leave is read by a sign: over a piece of the edge that holds it, the edge's distance to the other face rises. Before that piece every point of the edge is decided within the band, bounded from above by points decided on the face; past it the rest is a distance, as above. So no reading is decided at the band itself. Today's means for the sign: the edge's tangent read against the face's normals, or against the directions from the face's boundary, over each piece of the face not decided more than the band from the edge's piece. The least of rising distances rises. Where no piece shows the distance rising through the band (it stands still or turns at the band itself), the reading is inside the band and refuses as a rest within the band does, naming the edge, the face and the gap.

### Each answer as a final state
**1. A sign at the leave (recommended).** Three readings, in order from each shared end: within (upper bound) → rising (sign) → past (lower bound).
- *Makes true:* the clause's meaning exactly. Nothing is decided at the threshold. The handover points are the reader's choice, and the verdict does not depend on them, so the verdict is a fact of the faces. No order of contact is read at the tie: near the end, "within" is the trivial bound `|E(s)−v|`. So tangent ties of any order (order 2 fillet ends, an inflection ruling) cost this distance nothing. The order question stays the side reading's alone.
- *The two things the brief says the choice decides:* a return near the leave is caught whenever any excursion past the band separates it from the leave. As that excursion's margin goes to 0, the reading runs out and refuses; it never passes. A valid edge leaving tangentially, or through a kink, passes unless its stationary value sits exactly at the band. That is codimension one, i.e. a coincidence with the number K·ε, and it refuses as in-band. A ∨-kink, or a ∧-kink with both slopes positive, reads as rising, because each kept cell's distance rises.
- *Leaves possible:* inside the conceded piece, the edge's distance may wiggle or turn back toward the face (e.g. the face bumps toward a shallow edge 1 cm from the tie) and nothing refuses it. I judge this right: it is all inside the corner's thinness, and the variation is below the band. Reversible: yes, it only adds readings.
- *New in the code:* a whole-piece "every point within" upper bound (lane item 2: none exists today), and the rising sign.

**2. Concede only while the edge is leaving (alternative; I lean against).** Text: "from each end the edge's distance rises until it is past the band; past that, more than the band." It is read rising from the tie, at the tie's order of contact, then past.
- *For:* it also refuses an edge that turns back, or stands still, inside the band, including an approach to another sheet of the face, which option 1 concedes. Its principle reads well: the tie excuses closeness only while the edge is getting away.
- *Against:* it changes approved meaning. It asks the order of contact along the whole near run. At order three, at a tie where the edge leaves at an inflection, `d′ ~ c·s²` is about 1e-16 one band from the tie. That cannot be resolved, so valid tangent ties refuse: the EMBEDCORNER inflection witness's class, likely. It also refuses sub-band wiggles at steep ties, a verdict that turns on shape below the band.

**3. Hysteresis: concede the piece within T₁ > band, refuse any later point within the band (rejected).** Its one merit: two bound readings suffice, and both exist today, with margin T₁−band at the handover. But T₁ is a second distance threshold that decides verdicts. That is a third dial beside ε and K (`[tolerance.recourse]`: "K stays the one knob"). It must be well above ε, or edges whose certified error is near ε floor out, so it cannot be derived as band+ε. It also concedes returns after any excursion under T₁.

**4. Concede the piece holding the leave once the walk has cut it small (rejected).** The verdict would depend on the cuts, not on the faces ("facts of the two faces … whatever cells the reading refines"). It is a length gate.

**5. Refuse the piece holding the leave (rejected).** It refuses every body, because every such edge has a leave.

**6. Ask nothing; leave it to the walk (rejected).** The pinch at pair X/Z is `Embedded` on both trees (lane table). The walk certifies a gap of 0.5 band by sign. Slivers between two shared ends would go unnamed. PR 8537 removes main's gate.

### Worked examples
- *Cube:* `d(s)=s`. Within for s < band/2, rising over [band/2, 2·band] (tangent·normal = 1), then past. Clears. Today's text refuses it.
- *Neck prism, X/Z, edge P–A from A:* the distance to the wall rises at slope about 1 from A, crosses the band near `x≈−band`, and is past it until it dips to `d` at Z's vertex B (shared, x=−1). At d = 0.5·band: refused, naming P–A, Z and gap 0.5·band. At d = 100·band: clears. Lines, arcs and planes need no rising piece longer than one piece. A line against a plane is one rising piece (E′·n constant).
- *Fillet end (order-two tie):* `d≈κs²/2` crosses the band at `s*=√(2·band/κ)` with slope `√(2·band·κ)>0`. Within up to there, then rising. Option 1 needs no order reading; option 2 does.
- *Peak exactly at the band:* in-band refusal, like the slit ring. It should refuse at the band (the stall stop of `the-part-reading-has-no-stop-for-a-bracket-that-has-stopped-narrowing`), not by budget.

### Confidence
- Recommendation: likely.
- Today's text refuses every such edge: sure.
- Bounds alone cannot certify the leave: sure.
- Option 1 never passes a return: sure (bounds and signs are certified).
- The means of the sign, and its cost at shallow angles: **unsure**. A radial test against points needs face cells about band·sinθ wide, too fine. Normals (a plane is exact in one piece, closed-form carriers via `signed_forms`' gradients) are cheap. Directions from the face's boundary at a shallow edge-against-edge departure may be costly. The lane should measure it on the cube, the neck prism and the EMBEDCORNER witnesses before the PR claims a cost.
- Option 2 refuses order-3 tangent ties: likely. I did not check what the inflection witness's order of contact actually is.

### For the orchestrator
- Not run. No scratch worktree was built. Everything above is from reading `a2e32723fa`, `DESIGN.md`, and the bodies and comments of PRs 8452 and 8521, with the fork-log row.
- Null edges: the sentence "an edge that never leaves the band refuses" would refuse a pole's null edge at a shared vertex. The proposed text says an edge of no extent is asked nothing here. `parts_beside` already reads such an edge at its vertex.
- Off-question, unchecked (a possible issue to file): the PR 8521 consistency argument also applies to a face's **interior** bowing into the band of the other face away from what they share. If the walk certifies a gap like that by sign, as it does X/Z's 0.5·band, then no distance asks it. Worth one fixture.
- Option 1 handles the brief's two shapes: the shallow pinch, and an edge with both ends shared that bows into the band between them, read from each end.
