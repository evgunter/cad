# Unit: a piece of a rest is run only against the stops of the trim that may be near it (P1, speed)

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`), whole. **Branch:** `embed/a-piece-reads-the-stops-near-it`, from `origin/embed/a-stops-start-is-kept` (60131d785bb or later; PR 10105, whose last merge is being made). You are its only writer, and push nowhere else.

**What is asked.** An edge that leaves a face near a vertex they share has a *head*, the stretch that stays within the band, and a *rest*, which must stand clear of the face (`docs/DESIGN.md`, `[topology.tiers]`). PR 10220 (`embed/rest-ask-wired`) asks every rest. `by_feet` (`crates/topo/src/clearance/part_distance.rs`) cuts the rest into pieces and asks of each whether a set of the face's carrier about it lies on one side of the trim. For that, `clears_every_stop` (`crates/topo/src/cell_region.rs`) starts a fresh near run (`NearRun::of`) from the piece to EVERY stop of the trim, its edges and vertices, however far off it is.

**What it costs**, measured by the rest-ask lane on a tree with every lane's head (`embed/rest-ask-scratch`, 8456a444b4):

| | ellipse beside a cylinder (`cutaway_above`, 1 of 16) | spline beside a cylinder (a drum pair's union, 1 of 32) |
|---|---|---|
| the rest | 0.171 s, `Clear` | 2.40 s, `Clear` |
| its run to the trim as a whole, first | 130 cuts, 0.017 s | 66 cuts, 0.21 s |
| `by_feet` | 83 pieces, 0.153 s | 45 pieces, 2.14 s |
| cells of the face | none | none |

By stack samples of the drum: `clears_every_stop` 68%, of which the runs' starts 44% and their steps 24%; the cover's distance range under both 62%. Circles beside cylinders and lines beside spheres have the same shape. Only the end that a rest leaves from is near the face: 1 place of 33 along these is within ten bands. The two cutaways take 9.1 and 5.1 times their time without the ask, and no other lane takes this.

**The aim.** A stop that is plainly far from a piece costs next to nothing, and one that is near is read as today. Two places to look, and neither is the answer yet:
- **What the rest has read already.** Its first step is a run from the whole rest to the whole trim, which holds a certified low for every part of the rest against every part of the trim at some depth, and is thrown away. `Reach::apart` is the door by which a caller's own distance clears a stop.
- **What one piece's reading says of the next.** A distance moves no faster than the point does, so a low from one piece, less the way to the next, is a low there.
A cheap certified bound by boxes or balls before the run is the plain alternative. Find out first why the start costs what it does: PR 10105 keeps an edge's cover and start by itself, and a start against a target may still be made per pair.

**What must hold.**
1. A stop is dropped only on a certified low, past the stop's own error and by the same test (`stop_clear`). A stop dropped wrongly places a set on the wrong side, a silent wrong verdict.
2. No reading that clears today stops clearing, on `topo`'s rows and on the tour with the ask on. More may clear: list them.
3. One rule for every caller of `clears_every_stop` (a path of the chart, a near set, a rest's piece), and no second copy of the clearing test. Prefer the change that makes the function simpler.
4. No new constant that a verdict rests on.

**The first note**, `STOPS NEAR PLAN`, before the kernel edit: where the start's time goes, which bound you take, and what it saves by counting (runs started, by how far the stop is). Send it and go on without waiting.

**Measuring.** The ask is not wired on your base. For the tour and the two rows above, merge your head with `embed/rest-ask-wired` on a scratch branch (`embed/a-piece-reads-the-stops-near-it-scratch`) and time it on and off there. Session `session_018u3gVGnEwUXh58bu9CjQEA` is the rest-ask lane: it has the counters and the harness, and answers short questions. Do not make it wait for you.

**Bars.** The two cutaways and the drum's union (`the_unions_solid_is_embedded_where_a_seam_pierces_its_wall`): the feet reading at a third of its time or less, or say what holds it. No rest of those over a second. Nothing on your base without the ask slower by more than a tenth: near runs and paths are read there too (`topo`'s slowest twenty rows, before and after).

**Rows.** One that counts: far stops start no run, red with the change taken out. One that shows a wrongly dropped stop red (the bound without the stop's error; the bound without the way moved, if you use that). Mutants of your own for the rest.

**File the row** for this in `work/embed/` (P1, `cost: M`, `branch:` yours) in your first commit, with the table.

**Checks**: the common rules, `topo` and `sweep`. CIW's PR 9946 is on main since 22:11Z of the 23rd and changes how a scalar's ends are read; your base takes it with its next merge. Merge `embed/a-stops-start-is-kept` again when it moves, once, before your last checks, and not main by yourself.

**Review tier: single, full, letter M** (EMBED orchestrator, 2026-12-23, before any draw): a stop dropped wrongly is a silent wrong side, on a short argument by a certified bound.

**Report** as `STOPS NEAR READY <head>`: the argument in ten lines, the times before and after in one table, what clears that did not, the mutants, what is filed, and a PR body's draft.
