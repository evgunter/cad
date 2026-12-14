(UX orchestrator) 9154 follow-up, reconciliation round 1. You are designer A. The other two designers' reports are below, verbatim. Their labels are A, B and C, as in the PR; models are not named.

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
- Reply with `send_message` to session_013mPGJ2yV5AtxfWUht8MM1p, beginning "(designer A, 9154 follow-up round 1)". Read-only: edit and push nothing.


===== Designer B =====

## For Ev
    
    **Recommendation (likely).** Give the loft node the value it lacks: its **struts**. A strut is one seam of the loft, written as the vertex it passes through in each section. The "ways" you suggest are then named generators of struts, and an explicit strut list is the general form. Nothing about correspondence is inferred from counts any more, and the circle stops being a special case.
    
    **Premise check.**
    - The issue is evidence of a missing value, not a missing rule. The document holds no correspondence at all: the skin infers it from each loop's written start and from the counts agreeing (`check_shapes` in `skin.rs`).
    - The names already spell the value: a loft seam is named `LoftSeam(Vec&lt;(SectionId, ProfileVertexRef)&gt;)`, a list of (section, vertex). The node should carry what its names describe.
    - One correction to the shape of your idea: "cut at the points facing that loop's vertices" is not a peer of "match vertices". It is what a strut does on a section where it names no vertex. Both of your ways use it or don't; neither is it. Treating it as a peer way gives it a domain of one (a leader with corners, followers with none), which is the circle clause again under a name.
    
    **The design, as a final state.**
    - **Strut.** A list of (section, vertex), naming a vertex in at least one section. On a section where it names none, it **lands**: the loft cuts that loop at the point facing the strut's named neighbours (current means: the nearest point of the loop, in 3-D; for a circle that is the direction from its centre). The cut belongs to the loft; the profile is not touched, so extrude and naming of the profile see nothing.
    - **One wall between consecutive struts**, per loop. This replaces "one wall per corresponding segment pair" in the sweep README.
    - **Well-formed** means: every corner of every section is on a strut, and the struts go round every loop once in the same order. The equal-count check is gone; what it stood for is "a corner no strut reaches".
    - **The loft carries `match`, required, no default** (Python `Node.loft(..., match=...)`; a structural field on `Node::Loft`, beside the section order). Two forms in the first version:
      - `Match.in_order()`: strut *i* names vertex *i*, counted from each loop's written start, in every loop that has vertices. This is your PR 3102 ruling, now the stated meaning of one way instead of the loft's unstated behaviour. It is stored as the rule, so it follows a profile edit.
      - `Match.struts([...])`: the author's own list.
    - **More ways are additions**, each a function from sections to struts, and none moves an existing body. One real candidate: every vertex of every loop starts a strut and lands on the others. It differs from `in_order` where both admit (a square to the same square turned 45° gives 8 walls, not 4 twisted ones), so the choice is information and belongs in the document.
    
    **What each form means, case by case.**
    
    | Sections | `in_order` | `struts` |
    |---|---|---|
    | n corners to n | as today (PR 3102) | any pairing in cyclic order |
    | rectangle to whole circle | 4 struts, each lands on the circle: the 6-wall body of the PR's worked example | same, written out |
    | 5 corners to 4 | refuses: which pentagon corner has no partner is not written | 4 struts naming both, 1 naming only the pentagon corner, which lands on a square side |
    | rectangle, circle, rectangle | 4 struts naming both rectangles; each lands once on the circle | same |
    | two whole circles | no struts; paired by angle in each sketch's own axes (as today) | nothing to write |
    | holes | loops pair in written order (PR 3102), then as above per loop | struts stay inside a paired loop |
    | different planes | landing is a 3-D nearest point; refuses where it ties (a corner on the circle's axis) or falls out of order | same |
    
    **Two things this dissolves.**
    - **Decision 3 of the PR (a circle between two cornered sections refuses).** It refused because the earlier design sent each neighbour's corners into the circle separately, and two families of cuts can nearly coincide. A strut is one seam through both rectangles, so it lands on the circle once. No union, no coincidence decision. (likely; argued, not built)
    - **The note on LATHE's by-run row.** By-run stays as written: a station on a side counts for nothing by itself. But a strut may name any written vertex, a station included, and then the loft cuts there because the loft said so. The skin never has to tell a station from a fillet's run-in, and no intent is read from spelling. So 5-to-4 has two honest spellings (land on the side, or name a station on it), and by-run removes no capability.
    
    **Connectors** are this: `Match.struts`. They stop being deferred, because the general form is what the ways are defined over. Your "per-section offset is redundant" (PR 3102) still holds: `in_order` takes no offset.
    
    **What refuses, each as one failure value (GUI-DESIGN G6), in the pane's names:**
    - `in_order` with different corner counts: "Profile 1 has 5 corners and Profile 2 has 4; matching in order needs the same number." Lever: open the match as struts.
    - `struts` leaving a corner unreached: names the corner, marks it in the viewport. Lever: add a match from it.
    - struts that cross, or a landing that ties or falls within the band of a corner of the loop it lands on.
    - different hole counts: no lever; a hole cannot begin between sections.
    - "Supply sections with the same shape" is retired, as in the PR.
    
    **The viewer.** The Loft tool gains a Match row: the way, and for struts a pick of one vertex per section, drawn as lines in the preview. Whether the tool seeds the row with `in_order` (a visible, stored, editable value) or leaves it empty until chosen is yours: seeded is one click fewer, and is arguably the implicit pairing returning as a default.
    
    **One sub-fork, small and reversible.** Under `in_order`, a loop with no vertices is skipped and landed on (my lean: nothing else it could mean, and the leader is derivable, so naming it would be redundant). The alternative keeps `in_order` strict (a circle refuses it) and adds your second way as its own sugar, `Match.facing(section)`: struts from that section's vertices only. Then square-to-round needs `facing`, and rectangle-circle-rectangle needs written struts. Both are generators over the same struts, so switching later moves no body.
    
    **Ratified text that changes.** The sweep README's loft sentence and `loft_geometry`'s "The correspondence is the author's" doc (agent text restating your PR 3102 ruling). The ruling itself survives as `in_order`. The PR's decisions 1 and 3 are withdrawn; decision 2 becomes "`in_order` refuses, `struts` builds"; 4 stands; 5 reverses.
    
    **Confidence.**
    - Struts as the value the loft carries: likely.
    - `match` required, no default: likely (it is your "throw out the implicit pairing", taken literally).
    - Landing once per strut removes the in-between refusal: likely, not built.
    - A station named by a strut resolves the LATHE note: likely; that a station is still a vertex of the validated loop the skin sees is read from the README ("it stays in the profile, where `ProfileVertexRef` names it"), not traced in code.
    - Two whole circles pairing by sketch angle: unsure it is right. It is today's behaviour and reads each sketch's x-axis, so a spun station twists a cone into a hyperboloid. It may want a strut end written as an angle later.
    - PR 7454 is still needed, so that a whole circle has no vertex: sure.
    
    ## For the orchestrator
    
    - **Brief check.** Accurate. One gap: "connectors" and "match points" appear nowhere in the tree as a concept (grep finds only unrelated hits), so "deferred so far" has no row I could read; I treated them as the PR body describes them.
    - **GUI-DESIGN is at `crates/viewer/GUI-DESIGN.md`**, and G6 there is "The recipe graph"; the failure rule ("A failure is one value…") is a sentence inside it. The PR body's "G6 value" reads fine against that.
    - **Not checked in code:**
      - that the skin can take a cut at an arbitrary point of a segment per strut (the landing) through the existing `make_compatible` / sub-arc-joint path. The sub-arc cut is the precedent; I did not trace it.
      - landing for v-degree ≥ 2 and for runs of several unnamed sections (rectangle, circle, circle): which named end a landing faces (nearest in stack order, or the previous landing) needs a rule. I would take "the chord between the strut's adjacent named ends" where it has two and the nearest named end otherwise, as current means; unsure.
      - whether a station survives as a vertex in `ValidatedLoop` after LATHE's by-run change lands. If by-run merges it away in the lowering, a strut naming it needs the skin to re-cut there; the design still holds (it is then a landing at a written point), but the build differs.
    - **Naming work this implies** (editor-core `names/role.rs`): `LoftSeam` already fits a strut, listing only the sections where it names a vertex. `LoftWall(Vec&lt;(SectionId, ProfileEdgeRef)&gt;)` needs a ruling for a landed section: I think listing the whole piece it lies on is enough, since two walls on one landed piece differ in some other section's piece, but I did not prove uniqueness (a one-vertex loop is the case to try). `LoftSectionEdge`/`LoftSectionVertex` on a landed cut need a role (a seam-derived one, like `SubArc`).
    - **The relay row** (`work/carverest/a-circle-between-two-cornered-sections-takes-cuts-from-both.md`) is moot under this design if the once-per-strut landing holds; it would become the row for the later "every vertex lands on the others" way, which does need the coincidence decision.
    - **`check_shapes` side rows** (labels a vertex count "segments", always references section 0) disappear with the check rather than being fixed.
    - **Where the expansion lives:** `in_order` → struts should be one function in `crates/sweep` (so the Rust door has it), with editor-core storing only the enum; the Python door and viewer write the enum. The kernel's skin takes struts and nothing else, so `SectionShapeMismatch { what: "segments" }` has no producer left.
    - **Holes without vertices** (two round holes) pair by written order under both forms; struts cannot express a different hole pairing for them. I left that as PR 3102 has it.
    - I edited, committed and pushed nothing.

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
