(designer, 9154 follow-up)
    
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
