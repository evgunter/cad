# Review: which way an island on a cylinder's wall turns, read on the wall unrolled

Common brief: `briefs/reviewer-common.md`. Verification follows `docs/prompts/ci-and-merging.md`: run what can tell you something. The frozen head and the PR are in your prompt. Row: `work/scalar/a-mean-width-or-thickness-is-not-a-distance-margin.md`, unit 4, the cylinder. Implementer's brief: `briefs/a-cylinder-loops-turn-is-read-unrolled.md`. Text: `docs/DESIGN.md` `[topology.operators]`, "Which way a loop turns", and `[failure]`. The planar reader is `crates/topo/src/loop_winding/turn.rs` (PR 10435, on main, already reviewed): not in question but for what this PR adds to it.

**In one line.** The boolean's join told an island on a cylinder's wall from its complement by twice the area over the perimeter, held against ε. It now unrolls the wall into a plane, narrower round the axis by `c = √(1 − 2ε/R)`, and asks the reader that planar loops have.

## Claims to falsify

1. **The bound on a movement** (`loop_winding/wall.rs`, module docs). A point within ε of the wall that moves by less than ε in space moves by less than ε on the layout. Derive it for yourself before you read theirs. Is "within ε of the wall" what the kernel holds a loop's points to, at every place this is asked, mid-operation included? Does the area's half of the planar proof (`> ε·P + π·ε²` per dropped edge) go through on the layout as the point's half does?
2. **No island is read wrong.** This matters most. Search for one, in space and not on the chart: move an island's points by less than ε and see whether one that was read turns over. Radii from 3ε up to 1e3 and more, heights far along the axis, sections nearly along it and nearly across it, islands across the seam, spurs and slits, edges on the seam run both ways.
3. **The curves are the wall's.** `Wave::{eval, term, length_hi}` against sums over fine chords, at `f64` and `Interval`; where they lose digits (short spans, steep sections, great radii), and whether what is lost can matter against ε. The closing section is the curve that the join then mints.
4. **The answer that is asked second** (`flat_run_turn`): whether the corners stand on the chord. Can it say "goes back along its chord" of a wall's run that encloses something? Think of a plane that all but touches the wall, whose section stands `√(2Rε)` off the segment between its ends.
5. **The face's sense is folded in once**, on a hole's wall and a post's, for both operands and every operation.
6. **What was refused and is read now is right to the end.** The author reports that of 80 refusals 26 now give an answer and 54 refuse later, where the volume is computed. Build your own: feet and plugs on a pipe's wall, thin and wide, tilted about two axes. Compare base and head **to the verdict and the volume**. A body that passes and is wrong, a panic, or a defect refusal is a MAJOR. Is the later refusal's sentence one that a person can act on, or is it worse than the one it replaces?
7. **What the author says cannot come here**: a run that winds round the whole wall, an image that is fitted, a wall with `R ≤ 2ε`. Try to bring each.
8. **The promise row** (`no_movement_within_eps_turns_over_an_island_that_is_read`) can fail: does it move points in space, as far as it says, at the worst place?
9. **What was deleted had no other subject**: `chord_join/v_du_rows.rs`, the mutant site `topo-v-var`, the desync on a zero area.
10. **The text**: DESIGN's new sentence describes the code and rules nothing new; the audit's rows and the docs of `LoopWindingRead::RingRun` say what is so now.

The rest is yours: the style lane, and whatever the diff shows you that this list does not.
