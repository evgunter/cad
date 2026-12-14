(UX orchestrator) 9154 follow-up, reconciliation round 1. You are designer B. The other two designers' reports are below, verbatim. Their labels are A, B and C, as in the PR; models are not named.

The three of you agree on the core: a required, explicit correspondence on the loft, no implicit pairing in the kernel, stored as a rule rather than expanded points. The splits I see:
1. **The value the kernel takes.** B: struts as the one form, with ways as generators over them and `Match.struts` in the first version. A and C: named ways as rules, with match points a later member.
2. **Facing's reach.** A: every corner of every section lands on the others, so a pentagon to a square builds with nine walls. C: only where one loop is a whole circle. B: facing is what a strut does on a section where it names no vertex, not a peer way; "every vertex lands on the others" is a later way.
3. **Granularity.** A and B: one per loft. C: one per later section, against the previous.
4. **The viewer's row.** A and C pre-fill it with a way that builds. B leaves that to Ev, since seeding may be the implicit pairing back as a default.
5. **Details.**
   - A circle between two cornered sections: A and C refuse it (coincidence); B says a strut lands once, so it dissolves.
   - The centre facing reads: A uses each loop's centroid, B the nearest point in 3-D, C the circle's centre in its plane.
   - Whether facing waits on PR 7454.

For each split: what moved you, which of your earlier arguments stands unanswered, and where you now stand.
- Then send a revised report in the same format (designer.md §5, at most 150 lines, `## For Ev` and `## For the orchestrator`).
- Or, if your position stands, say so and say why; you need not repeat the report.
- Reply with `send_message` to session_013mPGJ2yV5AtxfWUht8MM1p, beginning "(designer B, 9154 follow-up round 1)". Read-only: edit and push nothing.


===== Designer A =====

## For Ev
    
    **Recommendation (likely).** The loft node carries one required field, its *correspondence*: how the author says the sections match. It is a closed list that can grow, and it ships with two members.
    - **Vertices.** Corner k matches corner k, counted from each loop's written start. This is your PR 3102 ruling unchanged, now as one choice among others.
    - **Facing.** Every corner of every section is matched to the point facing it on each other section, as seen from that loop's centre. A whole circle has no corners, so it takes cuts only from the others. The circle clause becomes the general case of this choice and stops being a special case.
    
    The kernel no longer has an implicit pairing. A choice that does not apply to the sections refuses, and its lever is to switch choices. Match points (connectors) are a third member, added later without moving any body.
    
    **Premise check.**
    - *Ev's idea is the right shape, with one correction.* What 9154 rejected was the kernel picking a correspondence by a rule. Its designers rejected equal shares and relays because the document did not say them. A rule the author picks is something the document does say, so that objection is gone once the choice lives on the node. This settles your concern about decision 2: most of its refusals become builds under Facing.
    - *PR 3102 survives.* There you called a per-section offset redundant (sure: the written start already carries the twist), and Vertices keeps it that way. A mode is not an offset. It says which rule pairs the sections, and no section can say that.
    - *Nothing ratified needs retiring.* The sweep README's loft paragraph is rewritten. Its "read from the sections and never guessed" becomes "read from the sections under the correspondence the loft names". `SectionShapeMismatch`'s "no honest way to guess" becomes a per-mode refusal. All of this is agent text on an open PR.
    
    **What each choice means (the final state).** Loops pair outer to outer and hole l to hole l in the written order, under every choice (PR 3102). Different hole counts refuse under every choice, with no lever: no rule can make up a hole.
    
    *Vertices.* "Vertex" means a corner, the end of a run (LATHE's by-run row), so a station partway along a side counts for nothing.
    - Equal corner counts: builds as today, and a written roll twists the body.
    - Unequal counts (a pentagon to a square): refuses. The lead switches the loft to Facing.
    - A whole circle (no corner) against anything, two circles included: refuses with the same lead. No circle seam is ever read.
    - Three or more sections: every section needs the same corner counts.
    - Sections in different planes: placement does not enter, since pairing is by index.
    
    *Facing.*
    - **The cuts.** Each loop is cut at its own corners and at the point facing every corner of the matching loop on each other section. Then the loops pair piece for piece.
    - **"Facing".** The facing point is where the ray from the loop's centre, in the direction of the corner projected into that loop's plane, meets the loop. This is the circle clause's rule, applied to every loop.
    - **20 × 10 rectangle to a centred circle.** Cut at ±26.6° and ±153.4°. Six walls once the sub-arc ceiling splits the 126.9° arcs, the same body as 9154's worked example.
    - **Pentagon to square.** Builds with nine walls. Each corner sends a strut to the facing point on the other side, the classic transition piece. This replaces 9154's decision 2, and the station workaround that LATHE's by-run row removes.
    - **Two coaxial circles.** No cuts, no twist, whatever their seams.
    - **Two equal squares, one spun 45°.** Eight walls, an antiprism-like band, not a twist. Facing ignores the written start by design, so twisting needs Vertices.
    - **A circle between two cornered sections.** Cut at both neighbours' facing points. Where two of those directions cannot be decided equal or distinct under the band, it refuses: the coincidence decision, still on its own row (`a-circle-between-two-cornered-sections-takes-cuts-from-both`).
    - **Refuses** where a ray from a loop's centre meets the loop more than once (the loop is not star-shaped about its centre), or where a corner sits on the centre. Both are decided under the band. The lead switches to Vertices when the counts agree. Otherwise it says what match points will do.
    
    *Later members, built only when a case asks:* match points (struts the author places, at vertex refs or points along a segment), and equal shares by arc length. Each is additive, and an existing loft's body never moves.
    
    **Where the author chooses nothing.**
    - **The kernel and Python:** nothing is defaulted. `Node.loft(first, then, v_degree, correspondence)` takes it as a required argument, `loft_geometry` takes it as an argument, and the node stores it. Leaving it out fails as a Python call, never as a guess.
    - **The viewer's Loft tool** shows the choice as a row before Commit, so what the author commits is what they saw.
      - The row is pre-filled with Vertices when every loop pair has equal corner counts, and with Facing otherwise.
      - So the drive's rectangle-to-circle commits with Facing and builds.
      - After Commit the choice is a row on the loft in Properties, and changing it is an ordinary edit.
    - **Refusals** follow G6: one value in the pane's words, sections named as the pane names them, never "segments", a circle said as a circle. A lever is offered only where switching choices builds. "Supply sections with the same shape" is retired.
    
    **How it relates to the other work.**
    - *PR 3102:* kept intact as Vertices.
    - *LATHE's by-run row:* goes ahead as written. The 5-to-4 case it orphans builds under Facing, so 9154's note to you on that row is moot.
    - *Connectors:* a later member of the same list, no longer a deferred redesign.
    - *PR 7454:* Facing builds before it. Until then a `circle` is two half-arcs, so the cuts at ±x add two walls (not a twist). After it the walls are clean. So the circle work no longer waits on 7454 (likely).
    
    **Alternatives weighed.**
    - *Keep implicit index pairing plus the circle clause (9154 as written).* One fewer field. But the special case you dislike stays, and a pentagon to a square stays refused until connectors.
    - *Match points only (connectors as the single form, with the modes as editor sugar that writes them).* Rejected: the struts Facing produces move when a corner moves, so expanding them into stored points freezes stale geometry. A rule has to be stored as a rule.
    - *A mode per pair of consecutive sections.* Not now. One field per loft can become per pair later, additively, if a case needs it.
    
    **Confidence.**
    - That the choice belongs on the loft node, and that no kernel default exists: likely.
    - That Facing replaces the circle clause and decision 2: likely.
    - That Facing is defined about each loop's area centroid: unsure. The sketch origin is the alternative: it is written, but it fails on a rectangle drawn from a corner and on every hole.
    - That pre-filling the tool's row is not a picked rule: likely, because the author sees it and commits it, as with the `circle_split` count lead.
    
    **What you are asked.**
    1. Is the correspondence a required, author-chosen field on the loft, with no implicit pairing left in the kernel?
    2. Do Vertices and Facing ship first, with Facing as defined above?
    3. Is the centre each loop's centroid, or something you would rather name?
    
    ## For the orchestrator
    
    - **9154's decisions after this.** Decisions 1 and 2 are replaced. Decision 3 becomes Facing's relay case, with the coincidence row unchanged. Decisions 4 (the G6 rewrite now) and 5 (connectors) stand, with 5 reframed as a later member.
    - **Facing's struts pass the band twice.** They come from atan2 directions and ray–loop intersections. A pentagon/square pair whose directions nearly coincide mints sliver walls, the hazard of `skin-union-mints-a-hairline-span-from-knots-an-ulp-apart`. Facing should refuse an undecided coincidence, not merge it. This is not checked against `compatible_strips`.
    - **Not checked:**
      - whether editor-core has a precedent for an enum-valued, non-slot node field and its `DocEdit` setter. The Boolean op kind would be the place to look. Otherwise it needs a new edit arm, or `SetLoftSections` widened.
      - Naming: under Facing, walls are no longer one per segment of section 0. `name_swept_topology`'s one `ProfileEdgeRef` per wall needs a rule for a wall born between a corner and a facing cut, and that is an EMIT question. This is the largest build cost and should be raised with EMIT before Ev rules.
      - Where the viewer draws the rectangle: the drive's rectangle may be drawn from a corner rather than centred (the pane docs suggest centred at (50, 30)). That matters only if the centre is taken to be the sketch origin.
    - **Off the question:** `check_shapes` always uses section 0 as the reference and labels a vertex count "segments". The 9154 row already has it, and it is subsumed here.
    - **Ev's 3102 wording:** "(2) seems like it'd be redundant?" is about a per-section offset, not about modes. Do not let the body read it as Ev rejecting explicit correspondence.

===== Designer C =====

## For Ev
    
    **Recommendation (likely).** Every loft section says how it matches the section before it, and the loft node stores that choice. There is no unstated default. The choice is one value, the section's **match**, with these ways:
    - **corners**: the matching your PR 3102 ruling describes, now counted by run;
    - **facing**: the circle clause, demoted from a rule the kernel applies on its own to a choice the author makes;
    - **match points** (connectors): the general form, which comes later and adds to the others without changing them.
    
    Your idea is the right shape. One correction to its premise follows.
    
    **The premise.** The thing PR 9154 lacked is not a better rule. A loft's correspondence is information the document does not hold, and the PR tried to derive it from the sections' shapes. That is why it needed both a special case (decision 1) and a refusal with no lever (decision 2). Once the author names the way of matching, both go:
    - the circle clause becomes one of the ways;
    - "nothing says which side splits" stops being true, because the chosen way says it.
    
    All the ways produce one kind of thing: a cyclic, in-order list of point pairs between two loops, and the walls run between consecutive pairs. Corners and facing are rules that generate that list. Match points write it out. The node stores the rule, not the points it produced, so a resized rectangle re-derives its facing cuts instead of freezing old ones.
    
    **Where it lives.** The match goes on each later section, as a field of `LoftSection` in editor-core: "how this section matches the previous one". It is required. A loft node without one does not load, so the node always reads explicitly.
    - **Holes.** Loops still pair outer to outer and holes in written order (PR 3102). The section's match applies to each loop pair.
    - **Not covered by this shape.** A section whose outer loop wants corners and whose hole wants facing, e.g. a square with a round hole lofted to a square with a hexagon hole. This refuses for now. A match chosen per loop would cover it, and it can be added later.
    
    **What each way means.** A *corner* here is a run boundary: where two runs meet, which is where extrude puts a wall boundary. A station partway along a straight side is not a corner.
    
    - **corners.** Run k pairs with run k, counted from each loop's written start (your PR 3102 ruling, by run).
      - Admits loops with equal corner counts.
      - Two whole circles have no corners and pair whole to whole.
      - Different counts refuse. Example: "Profile 2 has 5 corners and Profile 1 has 4. Matching by corners needs the same number." Lever: match by points. If one side is a circle, a second lever: match by facing.
      - This is LATHE's by-run row (`loft-corresponds-sections-by-segment-not-by-run`): that row becomes this way's definition. A station on a side stops being a workaround for 5 to 4. Match points replace it, and they say what the station only implied.
    
    - **facing.** One loop of the pair is a whole circle. The circle is cut at the points facing the other loop's corners, then pairs piece for piece.
      - "Facing" means each corner's direction from the circle's centre, in the circle's own plane, after placement.
      - Rectangle 20 × 10 to a centred circle of radius 5: cuts at ±26.6° and ±153.4°, six walls, no twist, the circle's seam never read. This is the same body as 9154's worked example.
      - It refuses in these cases:
        - neither loop is a whole circle ("matching by facing needs a circle on one side");
        - the facing points do not go round the circle once and in order;
        - a corner sits at the centre.
      - For two loops that both have corners, facing needs a centre and a rule for when cuts coincide. That is left undecided here.
    
    - **match points.** Each pair is a point on one section's loop and a point on the other's, cyclic and in order. Deferred. It is the only way that covers 5 to 4, which stays unbuildable until it lands.
    
    - **More than two sections.** Matches chain. At v-degree 1 each pair of neighbouring sections is its own stretch of the loft. At v-degree 2 or more, a section's cuts must be the same on both of its sides. A circle facing cornered sections on both sides is 9154's relay row, and it still refuses until that row's coincidence decision is made.
    
    - **Sections in different planes.** Station moves place every section in the first section's coordinates. Corners does not depend on placement. Facing reads directions in the circle's placed plane, so a station spin on a circle changes nothing, and a twist against a circle needs match points (unsure; the alternative is reading it in the circle's own sketch coordinates, where a spin would twist the body).
    
    **The doors.**
    - **Python.** `Node.loft(first, then, v_degree)`. Each `then` entry becomes `(profile, station, match)`, with `Match.corners()` or `Match.facing()`, and `Match.points([...])` later. No default, so a script states its matching.
    - **Viewer.** The Loft tool gets a "Match" row per section, filled in at pick time with a way that builds: corners if the counts agree, facing if one side is a circle, otherwise left empty with the commit row's account. This fill is a visible creation default written into the node, like the 10 mm station step. It is not an unstated rule.
    - **Refusals.** Each is one G6 value in the pane's words: sections named as the pane names them, never "segments". The lever is a lead that sets the Match row.
    - **Retired.** "Supply sections with the same shape" goes, as 9154 already decided.
    
    **How it relates to earlier decisions.**
    - **Your PR 3102 ruling:** kept as the corners way. Your view that a per-section offset is redundant still holds: corners has no offset field, and a twist comes from the written start.
    - **LATHE's by-run row:** absorbed into corners.
    - **Connectors:** become the general way, which the others are shorthand for. Still deferred, but now there is a slot to add them to.
    - **PR 7454:** facing on `circle` waits for it. Until then `circle` is two arcs with run boundaries, so it is not a whole circle. `circle_split(4, φ)` under corners works today when the other side is a square.
    
    **Other final states weighed.**
    - *(B) Keep the circle clause automatic and add match points as an override.* This leaves an unstated default and the special case you dislike. Rejected.
    - *(C) Store only match points, with corners and facing as viewer and Python helpers that write the points out.* This is one representation, but it freezes the points: resizing the rectangle leaves stale cuts. It also turns rules that can be re-derived into data that has to be kept in step by hand. Rejected.
    - *(D) Add an "equal shares by length" way now.* As a stated choice, the old objection ("picks what nothing says") no longer applies. No case needs it yet. It can be added later without moving any body.
    
    **Ratified text.**
    - The loft paragraph in the sweep README on 9154's branch is agent text that has not merged. It is rewritten as the three ways.
    - `loft_geometry`'s "the correspondence is the author's" doc and `SectionShapeMismatch`'s "no honest way to guess" stay true, and become literally so.
    - Nothing in DESIGN or GUI-DESIGN changes. Your PR 3102 words are untouched.
    
    **Reversibility.** The required field is the one step that is costly to undo: making it optional later would bring back an unstated default. Adding ways, or a per-loop match, adds and moves no body.
    
    **Confidence.**
    - Explicit match on the node, required, no unstated default: likely.
    - Corners and facing as the first two ways, with match points next: likely.
    - The match per section rather than per loop: unsure (the holes case above).
    - Facing read in the placed plane: unsure.
    
    **You are asked.**
    1. Do the loft's sections carry a required match (corners, facing, and later match points), replacing 9154's decisions 1 and 2?
    2. Per section now and per loop later, or per loop from the start?
    
    ## For the orchestrator
    
    - **Checked.** `LoftSection` has `profile`, `station` and `id` only. Python's `Node.loft` takes `(profile, station)` pairs. `check_shapes` compares loop and vertex counts against section 0 and calls them "segments". The node field `then` and `LoftSection` are the natural homes.
    - **Not checked.**
      - Whether naming of loft walls (`names/emit_sweep.rs`, DM8 under PR 3102) can name a facing wall. Such a wall pairs one corner-to-corner span with a cut arc, so wall k is no longer step k of every section. Naming needs a rule per way, probably "named by the cornered side's run". Flag it to EMIT.
      - The compatible-strips pass (`compatible_strips`, `pin_strips`) would take the facing cuts as given parameter knots on the circle. I did not trace whether cuts pinned from outside fit there or need a new door.
    - **The question asked of Ev changes.** 9154's question ("approve the clause and the two refusals") is superseded. I would update 9154 in place: decisions 1 and 2 become the facing and corners ways. Decisions 3 (circle between two cornered sections), 4 (G6 rewrite now) and 5 (connectors deferred) survive, with 5 now shaped as "the third way".
    - **Brief.** No errors found. "Cut at the points facing that loop's vertices", Ev's phrase, is exactly the facing way. "Match vertices" should be by run (corners), or LATHE's row and this decision collide.
    - **Off the question.** `check_shapes` always uses section 0 as the reference, and `section_slab` reports a pole-count disagreement as the user's section 1. Both are already noted in the row's build notes. Nothing new to file.
