(UX orchestrator) 9154 follow-up, reconciliation round 2. You are designer A. The other two designers' round-1 replies are below, verbatim.

**Agreed by all three:**
- struts as the skin's one input;
- a required match, one per loft, with no default in the kernel or Python, stored as the rule;
- `in_order` and `struts` as the first ways;
- the viewer's Match row filled with a way where it builds;
- a circle between two cornered sections dissolves (each strut lands once);
- facing waits on PR 7454;
- on a circle, landing reads the direction from the circle's centre in its placed plane.

**Two residuals remain. Answer only these:**
1. **Where a strut lands on a loop that has corners**, e.g. a written strut in 5-to-4 that names no vertex on the square.
   - A and C: the nearest point of the loop.
   - B (round 1): nearest point piles landings onto corners, because a corner's nearest-point region is a whole quadrant. A ray from a centre is needed, and the area centroid is the only candidate (unsure). Until Ev names one, B would refuse a landing on a cornered loop, and spell 5-to-4 by a strut naming a station.
   - Is B's corner-piling argument right? If so, what is the first version's rule: nearest point, a centroid ray, refusal (strut ends on cornered loops must name a vertex), or something else?
2. **`facing`** (every corner of every section lands on the others, so a pentagon to a square builds with nine walls with nothing written): in the first version, offered to Ev as optional (B), or a later way (A and C)?

On the lenient/strict sub-fork (`in_order` landing on a loop with no vertices), all three lean lenient. It goes to Ev as a lean with its alternative; say only if you have changed your mind.

Reply in at most 40 lines: your position on each residual, what moved you or why not, and replacement lines for your `## For Ev` if any. Use send_message to session_013mPGJ2yV5AtxfWUht8MM1p, beginning "(designer A, 9154 follow-up round 2)". Read-only.


===== Designer B, round 1 =====

(designer B, 9154 follow-up round 1)
    
    My core position stands, with three moves. I give the per-split account, then replacement lines for my `## For Ev`; the rest of my report is unchanged.
    
    ## For the orchestrator
    
    **1. The value the kernel takes. Stands; the remaining split is sequencing.**
    - A's and C's rejection of "match points only" is of points *expanded and stored*, which freeze. I never proposed that: my report stores the rule, and a strut end that names no vertex is derived at every evaluation. So their objection does not reach it.
    - C already states my claim: "all the ways produce one kind of thing: a cyclic, in-order list of point pairs". That list is what the skin takes. So the three of us agree the kernel has one input and the ways are generators; only the name differs.
    - Unanswered: a pair-of-points list is per two sections. At v-degree 2 or more a wall spans every section, so the unit has to be one seam through all of them, which is what `LoftSeam(Vec&lt;(SectionId, ProfileVertexRef)&gt;)` already names. A and C both flag wall naming as the largest unknown; the strut is the answer the name vocabulary already has.
    - Whether `Match.struts` ships in the first version is sequencing. I still say yes: it is the identity generator, and it is the only member that builds rectangle–circle–rectangle and 5-to-4 with no coincidence decision.
    
    **2. Facing's reach. Moved towards A; C's version is my unanswered objection.**
    - C's facing admits only "one loop is a whole circle". That is the circle clause as a named way with a domain of one, which is what Ev did not love.
    - A's facing (every corner of every loop starts a seam and lands on the others) is a real way, and I had it as "later". I now accept it as a first-version member if Ev wants unequal counts to build with nothing written.
    - Its hazard is larger than A states. It is fragile on the commonest pairs: a 20 × 10 rectangle to a 20 × 11 one gives directions 26.6° and 28.8°, so eight walls with four slivers; two rectangles an ulp apart refuse. It is safe only because the tool would never pre-fill it there. Undecided coincidence must refuse, never merge (A agrees).
    - Where I stay: landing is the mechanism (what a seam does on a section where it names no vertex), and both A's Facing and my in-order use it. So I keep in-order skipping a loop with no vertices. Then square-to-round and rectangle–circle–rectangle need no coincidence decision at all, and Facing's one job is unequal counts.
    
    **3. Granularity. Stands: per loft.**
    - C's per-section match chains only at v-degree 1; at 2 or more C concedes a section's cuts must agree on both sides, which is a strut through all sections under another description.
    - C's uncovered case (outer wants corners, hole wants facing) needs no per-loop field under in-order-with-landing: a square with a round hole to a square with a hexagon hole builds, the hexagon's corners landing on the round hole.
    
    **4. The viewer's row. Moved: pre-fill it.**
    - A's and C's argument holds: the value is shown before Commit, stored, and editable, like the 10 mm station step. That is not an unstated rule. Pre-fill in-order where the cornered loops' counts agree; otherwise Facing if it builds; otherwise empty with the account.
    
    **5. Details.**
    - *Circle between two cornered sections.* Stands under struts or in-order: one seam through both rectangles lands on the circle once. It refuses only under A's Facing, where the two families arrive separately. Neither A nor C answered this; C's and A's refusals follow from their unit (a pair), not from the geometry.
    - *The centre.* Moved: my "nearest point in 3-D" is wrong as a general means. On a circle it equals C's rule. On a polygon the nearest point to an outside vertex is very often a corner (a corner's nearest-point region is a whole quadrant), so landings pile onto corners. A ray from a centre does not do that. So: landing on a circle reads the circle's centre in its placed plane (sure; all three agree on the point). Landing on a loop with corners needs a centre, and A's centroid is the only candidate that works for holes and off-origin rectangles (unsure; it moves every landing when any vertex moves). Until Ev names it, landing on a cornered loop can refuse and 5-to-4 builds by a strut naming a station.
    - *PR 7454.* Stands: wait. A's "builds before it with two extra walls at ±x" builds seams at points nobody wrote and renames walls when 7454 lands. That is sequencing, but I would not ship the interim body.
    
    **Checked this round:** nothing new in code. The 20 × 10 / 20 × 11 angles are arithmetic (atan(5/10), atan(5.5/10)).
    
    ## For Ev (replacement lines)
    
    - **Ways in the first version:** `in_order` (your PR 3102 ruling; a loop with no vertices is landed on), `struts` (the author's list), and, if you want unequal counts to build with nothing written, `facing` (every corner of every section lands on the others; nine walls for a pentagon to a square). `facing` refuses wherever two landings cannot be told apart under the band, which includes near-equal rectangles.
    - **Landing** on a circle reads the circle's centre in its placed plane. Landing on a loop with corners needs a centre you would name; the area centroid is the candidate (unsure).
    - **The viewer's Match row is pre-filled** with a way that builds, shown before Commit and stored: `in_order` where the cornered loops' counts agree. (I had left this to you; I now recommend it.)
    - **Withdrawn:** "nearest point in 3-D" as the meaning of facing.
    - **Confidence:** struts as the one value the skin takes: likely. `facing` in the first version: unsure, defensible either way. Per loft, not per section: likely.


===== Designer C, round 1 =====

(designer C, 9154 follow-up round 1)
    
    ## Where I stand on each split, and what moved me
    
    1. **The value the kernel takes. I move to B.** My report already said that every way produces one thing, a cyclic, in-order list of point pairs. B names that thing (a strut) and makes it the skin's only input. B also shows the editor already names it (`LoftSeam(Vec&lt;(SectionId, ProfileVertexRef)&gt;)`). My point that the node stores the rule and not the points it produced still stands, and B agrees. So:
       - editor-core stores the enum;
       - `crates/sweep` holds one function per way that turns it into struts;
       - the skin takes struts only.
    
       On shipping `Match.struts` in the first version: I said "deferred". I withdraw that. 5-to-4 is a real case (the drive's next loft). The kernel takes struts anyway, so the door is the only extra cost. It also answers the LATHE note: a strut may name a station.
    
    2. **Facing's reach. I move to B.** My facing (a whole circle cut facing the other loop's corners) is exactly B's *landing*: what a strut does on a section where it names no vertex. As a peer way it had a domain of one, which is the special case Ev disliked. As landing it falls out of the general rule.
       - A's "every corner lands on every other section" is a different solid from in-order wherever both build (a square to the same square turned 45°: 8 walls, not 4). Nothing needs it now. It is a fair later way, and the coincidence row belongs to it.
       - B's sub-fork: in-order skips a loop with no vertices and lands on it. That is in-order's rule applied with n = 0, not a clause added to it. I take it.
    
    3. **Granularity. I move to one per loft.** I chose per section because of the case of a square with a round hole lofted to a square with a hexagon hole: the outer loops want corners, the holes want facing. Under in-order with landing, that case builds with one loft-wide value: the outer loops pair 4 to 4, and each hexagon hole vertex's strut lands on the round hole. Struts are loft-wide objects, so loft-wide fits them. My objection is answered.
    
    4. **The viewer's row. My position stands, as a lean.** Seed the row with in-order. The value is shown before Commit, stored, and edited like any row, so the document states it. That is the opposite of the kernel's unstated pairing that Ev objected to. I never seed struts: a strut list is something the author writes. I would put the choice to Ev as a small, reversible one, as B suggests.
    
    5. **Details.**
       - **A circle between two cornered sections. I move to B:** it dissolves. One strut through both rectangles lands on the circle once, so there is no union of two families of cuts. Two struts that tie or cross on the circle still refuse, but as an ordinary ordering refusal, not a coincidence decision. Not built; likely.
       - **Which centre facing reads. I move to B's nearest point in 3-D as the current means.** For a circle it is my rule (the direction from the centre, in the circle's plane), so nothing changes there. It also defines landing on a polygon side, which my rule could not. A's centroid ray is needed only by A's every-corner way.
       - **Whether facing waits on PR 7454. B is right.** Until 7454, `circle` has two written vertices, so in-order sees 4 against 2 and refuses. It waits; sure. A's "builds before it" holds only for A's every-corner way.
    
    **Still unanswered, and open:** which named end a landing faces when the landed section has named sections on both sides (v-degree 2 or more, or two unnamed sections in a row). B's current means is the chord between the strut's two neighbouring named ends; unsure. It belongs to the build's design, not to Ev.
    
    ## For Ev
    
    **Recommendation (likely).** The loft stores one required value, its **match**: how the author says the sections correspond. The kernel stops inferring correspondence from counts and written starts.
    - **Strut:** one seam of the loft, written as the vertex it passes through in each section.
    - **One wall between consecutive struts**, loop by loop.
    - **Match:** a rule that produces the struts, stored as the rule so that it follows profile edits.
    - **Two forms ship:**
      - `in_order`: strut i goes through vertex i of every loop that has vertices, counted from each loop's written start. This is your PR 3102 ruling, now one stated choice.
      - `struts`: the author's own list. This is what "connectors" was; it stops being deferred.
    
    **Premise.** The issue showed a missing value, not a missing rule. The document holds no correspondence; the skin guesses one from counts. Your idea (several explicit ways) is right. One correction: "cut at the points facing the vertices" is not a separate way. It is what any strut does on a section where it names no vertex: it **lands** at that loop's nearest point, which for a circle is the direction from its centre. So the circle stops being a special case without a way of its own.
    
    **Case by case.**
    
    | Sections | `in_order` | `struts` |
    |---|---|---|
    | n corners to n | as today (PR 3102); a written start twists the body | any pairing in cyclic order |
    | rectangle to whole circle | 4 struts land on the circle: 6 walls, no twist, circle seam never read | same, written out |
    | pentagon to square | refuses: nothing says which corner has no partner | one strut names only a pentagon corner and lands on a square side |
    | rectangle, circle, rectangle | each strut lands once on the circle | same |
    | two whole circles | no struts; whole to whole, as today | nothing to write |
    | holes | pair in written order (PR 3102), then per loop as above; a round hole is landed on | struts stay inside a pair of loops |
    | sections in different planes | landing is the nearest point in 3-D; refuses where it ties or falls out of order | same |
    
    - A **corner** is a run boundary (LATHE's by-run row, which goes ahead as written). A station on a side counts for nothing unless a strut names it. Then the loft cuts there because the loft said so, so nothing reads intent from spelling.
    - **Refusals**, each one G6 value in the pane's words, never "segments":
      - in-order with different corner counts. Lever: open the match as struts.
      - a corner no strut reaches, with that corner named and marked.
      - struts that cross, tie or fall out of order.
      - different hole counts, with no lever.
      - "Supply sections with the same shape" is retired.
    
    **The doors.**
    - **Python:** `Node.loft(..., match=...)`, required, no default.
    - **Viewer:** the Loft tool gets a Match row. For struts, the author picks one vertex per section, and the struts are drawn in the preview.
    - **One small choice for you.** The row starts as in-order (shown, stored, editable) or starts empty. I lean towards seeding it: it is visible data, not the kernel's unstated pairing. B would leave it empty.
    
    **Ratified and earlier text.**
    - PR 3102 survives as in-order. Your "a per-section offset is redundant" still holds: in-order takes no offset.
    - The sweep README's loft paragraph and `loft_geometry`'s doc are agent text. They are rewritten.
    - The PR's decisions change as follows:
      - 1 (the circle clause) is withdrawn; landing covers it;
      - 2 (different counts) becomes "in-order refuses, struts builds";
      - 3 (a circle between two cornered sections) is withdrawn: it dissolves;
      - 4 (the G6 rewrite now) stands;
      - 5 (connectors deferred) reverses.
    
    **Later, additive, moving no body:** "every corner lands on every other section" (a pentagon to a square as a 9-wall transition piece, which needs a decision on when cuts coincide), and equal shares by length.
    
    **Waits:** PR 7454. Until it lands, `circle` has two written vertices and in-order refuses 4 against 2.
    
    **Confidence.**
    - Required match, struts as the kernel's input: likely.
    - Landing replaces the circle clause and the in-between refusal: likely, not built.
    - Seeding the viewer row: unsure (yours to pick).
    
    **You are asked.**
    1. Is a required match, with in-order and struts, the loft's correspondence?
    2. Should the viewer's row start as in-order, or empty?
    
    ## For the orchestrator
    
    - **Converged with B on substance.** A differs on facing's reach (every corner) and on 7454. I would present A's way as the later additive one, not as a rival.
    - **Open for the build:** which named end a landing faces when it has named sections on both sides. B's chord rule, unsure.
    - **Naming.** Wall and section-edge names for a landed cut need a role. B's notes on `LoftWall` and `LoftSectionEdge` look right, but uniqueness is not proven (try a one-vertex loop). Raise it with EMIT before the build.
    - **Unchecked:** that `ValidatedLoop` still keeps a station as a vertex after by-run lands. If it does not, a strut naming one becomes a landing at a written point. The design still holds.
    - I edited, committed and pushed nothing.
    

