(UX orchestrator) 9154 follow-up, reconciliation round 1. You are designer C. The other two designers' reports are below, verbatim. Their labels are A, B and C, as in the PR; models are not named.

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
- Reply with `send_message` to session_013mPGJ2yV5AtxfWUht8MM1p, beginning "(designer C, 9154 follow-up round 1)". Read-only: edit and push nothing.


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
