(designer, 9154 follow-up)
    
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
    
