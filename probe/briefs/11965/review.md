You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You review ONE unit, PR 11965, at the FROZEN HEAD that your prompt names. Your diff is `git diff origin/main...<head>` after a fetch.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** Every face, edge and vertex of a document's result has a name made from what the user drew, and a later node, or a saved document, refers to a cell by it. A name that moves when nothing of the cell changed breaks that reference; one name on two cells, or a wrong parent, points it at the wrong one in silence. A lump whose parts touch along a line holds two edges on that line. Cut from a slab, it leaves two walls that meet in an edge which neither of them had. The evaluation panicked there, or refused. This PR names that edge as the seam of the two walls, its ends by the edges that it runs along, and a result vertex that holds several corners of one operand by the set of them. The last changes names that main gives today.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11965`, `.../issues/11965/comments`).
- `crates/editor-core/src/names/README.md`, N2 and N3 above all.
- In `crates/editor-core/src/names/emit_topo.rs`: `one_operand_chord` and its callers, `rim_among`, `root_of`, `name_boolean_vertices`, `operand_vertex_keys`, `fused_partners`, `senses_at`, `fused_sense`, `held_by_side`; `descended` in `emit_union.rs`; `entity_set` and `constituents_through_wrappers` in `merged.rs`.
- The tracker rows of the diff.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **No cell's name is wrong or shared.** The `unreachable!` and two refusals gave way to a name. Find a correct result where a chord between two distinct faces of one operand, along no edge of both, should NOT be the seam of the two: curved walls (a tool of a cylinder and a block that touch along a ruling, two rods), faces that merged, a chord that runs partly along the shared edge and past it on both sides, `RimPick::Several` with two rims that both hold it. Are two such edges between one pair of walls always told apart, also where their ends have the same names?
2. **What the naming no longer catches.** The body says that a faulty body's crest past its shared edge would now be named. Is that said where a reader looks for it, and does another check (the at-rest validation) see such a body?
3. **The end of a seam.** `name_boolean_vertices` takes each edge classified at the vertex that EITHER side's faces bound as one that the seam runs along. Can an edge be classified there and bound one of the walls without lying on the seam's line: a wall's other edge through the same point, an edge of a merged side's other face, a curved edge tangent to the line, an edge of the slab that a merged wall holds? Is the set then wrong, and does the sense read off it (`sense_of` by name) still have one answer?
4. **The set of corners.** The kept key and its fusion partners are the vertex's own; keys joined by a null edge are asked only where none of those has a name. Can the set hold a corner that is at the point and not at THIS result vertex (a pinch of two or three vertices, one of them minted by the reduction, a cone split's copies)? Can it miss one? What of a corner of the OTHER operand that fused in as well: is it said anywhere that it is dropped, as before?
5. **Orders.** Every order of the lump's members, of the operands of a union, and of a nested union: same names. The author has 51 of 318 pairs differing on main and 1 of 327 here. Draw poses of your own (corner on corner, a wedge's end on another's side, three parts at one point, tools listed and united) and compare the names as sets with the places they stand at.
6. **What names move.** For each kind of change that you find against main, a plain document that has it, the old name and the new. Then a document with a node that REFERS to such a vertex or edge (a fillet, a chamfer, a mate, a measure), saved with main's name: does it resolve here, refuse loudly, or resolve to another cell? Also a name of a set nested in a set: a cut whose operand is such a lump, twice over, through a mirror, a pattern and a transform.
7. **`descended`.** A member's corner that is a set is said by the corners that it holds, ALL of them. Can a fold hold some and not the rest, and what does the union say then?
8. **Over a box**: names and whole records, box against members, where a wedge's end crosses the shared edge's end, or the slab's cap. A box that names one way with a member that names another, both certified, is a MAJOR.
9. **The rows can fail**: four mutants of your own, each alone; among them "any edge at the vertex counts as along", "the first corner alone", "`untold` never".

**Weigh in the style lane:** Q1 (the seam's end read in two arms, `fused_sense` and `along`; the corner sets here against a union's), Q4 (who else relied on "a cut's chord between two faces of one operand lies on their edge"), Q7 (`order.truncate(own)`, the shadowed `name` and `lineage`), Q8.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, one build at a time; optimise (`CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`) for the hunts. Prefer the foreground. Never end a turn with a run pending. Other agents share the machine.
- What is enough: rows of your own in editor-core beside the PR's (its `all` test binary, one job, no debug info), or a small crate outside the workspace that uses editor-core's public API. Don't build sweep's `all` test binary, and don't run whole suites: they are hosted.
- Reds that main has too: say so by name, and go on. Search `work/` for a test's name before you call it new.
- Push nothing. Keep rows and probes worth keeping as commits in your worktree, and name them in the report. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub. A MAJOR goes to your dispatcher at once, before the report.

## Report

Your final message, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.
