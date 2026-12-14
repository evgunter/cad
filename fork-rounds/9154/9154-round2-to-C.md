(UX orchestrator) 9154 follow-up, reconciliation round 2. You are designer C. The other two designers' round-1 replies are below, verbatim.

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

Reply in at most 40 lines: your position on each residual, what moved you or why not, and replacement lines for your `## For Ev` if any. Use send_message to session_013mPGJ2yV5AtxfWUht8MM1p, beginning "(designer C, 9154 follow-up round 2)". Read-only.


===== Designer A, round 1 =====

(designer A, 9154 follow-up round 1)
    
    **Where I moved, split by split.**
    1. **The value the kernel takes: I move to B.**
       - The skin takes *struts* and nothing else. A strut is one seam through the loft, naming a vertex in at least one section.
       - The ways are functions from sections to struts, and the node stores the way, not the struts it produced. My "store the rule, not the points" stands, and B and C agree with it.
       - What I missed: B's interface puts a single form under every way, so `SectionShapeMismatch{"segments"}` has no producer left. `LoftSeam(Vec&lt;(SectionId, ProfileVertexRef)&gt;)` already names exactly that thing.
       - I no longer insist that written struts wait. Shipping `Match.struts` in v1 is sequencing; either way it is additive.
    2. **Facing's reach: I withdraw my "every corner of every section lands on every other" as a first-version way.** B's argument answers it.
       - That union needs a coincidence decision on every pair of sections, not only at a circle.
       - Two rectangles scaled from one another have corner directions exactly equal, and the band cannot decide equality. So my rule would refuse, or mint slivers, on the most common loft of all.
       - B's landing (a strut cut once into a section where it names no vertex) has no union, so there is nothing to coincide.
       - B is also right that "cut at the facing points" is the mechanism under every way, not a peer of the others.
       - The union becomes a later way, carrying the relay row's coincidence decision.
    3. **Granularity: I stand, and stand with B, on one choice per loft.**
       - A strut is one seam across every section, so a choice per section cannot express it at v-degree 2 or more.
       - Naming is already per loft (`LoftSeam` lists every section).
       - C's per-loop case (a square with a round hole to a square with a hexagon hole) builds under a single in-order choice. The outer loops pair corner to corner, and the hexagon's six corners land on the round hole. So the per-loop need does not arise.
    4. **The viewer's row: I stand on a fill, now narrowed to fill only where it builds and leave it empty otherwise.** C's version is the same. B's worry is fair, so it is put to Ev as a sub-question.
       - Why it is not the implicit pairing back: the value is written into the node, shown before Commit, and changeable afterwards.
       - The 10 mm station step is the precedent.
       - An empty row blocks Commit with a G6 account.
    5. **Details: I move on all three.**
       - **A circle between two cornered sections:** it dissolves under B, since each strut lands on the circle once. That holds where the two cornered sections have equal corner counts; otherwise it is the in-order refusal, and its lever is struts.
       - **The landing point:** I drop the centroid, which was unsure and needed a centre nobody wrote. Current means: the strut's line between its two nearest named ends meets the section's plane, and the point is that meeting point's direction from the circle's centre. On a loop with corners it is the nearest point of the loop. That reduces to B's 3-D nearest point and to C's direction from the centre for the circle.
       - **PR 7454:** it is needed (sure). I was wrong that facing does not wait. Under struts, today's `circle` has two vertices and refuses in order against four.
    
    **The one remaining fork, B's sub-fork.**
    - **(a) Lenient** (B's lean, and now mine): under in-order, a loop with no vertices is simply where every strut lands.
    - **(b) Strict:** in-order refuses a circle, and Ev's second way becomes `Match.facing(section)`, with struts from that section's corners only.
    
    I lean (a). It is not a check on kind: landing is the same mechanism `struts` uses, and the leader (b) names is derivable, so naming it carries nothing. Under (b), a rectangle, then a circle, then a rectangle needs written struts.
    
    Against (a): it is the closest thing left to Ev's "special case", since 0 against n builds while 5 against 4 refuses. Now, though, 5 against 4 has a lever (struts), and the refusal states which way it is. Both forms are generators over the same struts, so switching later moves no body. Ev should see both.
    
    ## For Ev
    
    **Recommendation (likely).** The loft carries a required **match**, one per loft, with no default in the kernel or in Python.
    - The skin builds from struts. A strut is one seam of the loft, naming the corner it passes through in each section that has one. One wall runs between consecutive struts.
    - On a section where a strut names no corner, the loft cuts that loop at the point facing it. That is your "cut at the points facing that loop's vertices", and it is the mechanism every way uses.
    
    Two ways ship:
    - **`in_order`.** Strut i passes through corner i of every loop, counted from its written start: your PR 3102 ruling, by run per LATHE's row.
    - **`struts`.** The author's own list: connectors, no longer deferred.
    
    More ways (equal shares, every corner facing every other) are additions that move no existing body.
    
    | Sections | `in_order` | `struts` |
    |---|---|---|
    | n corners to n | as today | any pairing, cyclic and in order |
    | 20 × 10 rectangle to a centred circle | 4 struts land at ±26.6° and ±153.4°, giving 6 walls, the circle's seam never read | same, written out |
    | pentagon to square | refuses: "Profile 1 has 5 corners, Profile 2 has 4; matching in order needs the same number". Lever: write struts | 4 struts through both, 1 landing on a square side, or naming a station there |
    | rectangle, circle, rectangle | each strut lands once on the circle, so no coincidence | same |
    | two circles | no struts; they pair whole to whole | — |
    | holes | loops pair in written order (PR 3102), then as above, loop by loop | — |
    
    **Still refusing**, each as one G6 value in the pane's names:
    - `in_order` with unequal counts;
    - struts that leave a corner unreached, cross, or land where the band cannot decide;
    - different hole counts, which have no lever.
    
    "Supply sections with the same shape" is retired.
    
    **For LATHE's by-run row:** a station on a side stops being a corner, but a strut may name it. So 5-to-4 has two honest spellings, and nothing is read from spelling.
    
    **Waits on PR 7454** (sure): until then a `circle` is two arcs with vertices.
    
    **You are asked.**
    1. A required match on the loft, built from struts, with `in_order` and `struts` as the first ways?
    2. Does `in_order` land on a loop with no corners (a circle), or refuse it, with `facing(section)` as a third way? I lean towards landing. Either is reversible without moving a body.
    3. Does the viewer's Loft tool fill the Match row with `in_order` where it builds, or leave it empty until you choose? I lean towards filling.
    
    **Confidence.**
    - Struts as the kernel's one input: likely.
    - Landing once removes the in-between refusal: likely, argued rather than built.
    - The landing point's current means: unsure for v-degree 2 or more.
    
    ## For the orchestrator
    
    - **Naming is the largest open build cost**, and EMIT should rule on it before Ev does. `LoftWall` needs a rule for a landed section, and `LoftSectionEdge` and `LoftSectionVertex` need roles for a landed cut. B's "list the whole piece it lies on" is untested on a one-vertex loop.
    - **Not traced:** whether `pin_strips` or the sub-arc path takes an arbitrary point as a cut, and whether a station survives in `ValidatedLoop` once by-run lands. B flags both too.
    - **The relay row** becomes the row for the later all-corners-facing way, with its coincidence decision intact.
    - I edited and pushed nothing.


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

