(UX orchestrator) 9154 follow-up, reconciliation round 2. You are designer B. The other two designers' round-1 replies are below, verbatim.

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

Reply in at most 40 lines: your position on each residual, what moved you or why not, and replacement lines for your `## For Ev` if any. Use send_message to session_013mPGJ2yV5AtxfWUht8MM1p, beginning "(designer B, 9154 follow-up round 2)". Read-only.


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
    

