(designer, 9154 follow-up)
    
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
