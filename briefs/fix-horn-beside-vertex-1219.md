# EMBEDCORNER: fix pass for horn-beside-vertex (PR 9516), 2026-12-19

Review: `review/horn-beside-vertex.md` on `origin/embedcorner/review-horn-beside-vertex`
(`81d98b5945`), of head `3292b18592`. APPROVE-WITH-FIXES, 0 MAJOR, 3 MINOR, 7 NOTE. Common terms:
`briefs/fix-common-1219.md`.

PR 9520 changes `LensVertex::tied`'s signature and lands before this PR; fitting this PR to it is a
later, separate step. In this pass do not merge 9520's branch, and touch `LensVertex::tied` only if
an item below needs it.

## TAKEN
1. **M1: build the owed body row.** `sweep`'s `pipe()` and `bar_on_the_wall(0.0)` build the witness
   on main with no gate. On the head 8 cylinder × plane pairs read `Embedded` that refuse
   `Departure` with the horn arm off, as built and turned far out; the whole body refuses at
   `10v3 × 16v1`, `Vertex(14v1)`. Add the body row in the program's poses at both scalars, with the
   pairs the arm certifies asserted and the whole body pinned refusing at its named exit. Point the
   P0 tip-to-tip row at it if that is where the remainder lies.
2. **M2: the `Undecided` filter.** The argument for it is false as stated: with the line tilted 1e-9
   to 1e-12 rad toward the arc, `leaving` decides `Reflex` and the tie still holds, and dropping the
   filter changes four probe cells from refused to read. Correct the argument, and pin the filter
   with a row built from the reviewer's tilted probe that reds when it is dropped.
3. **M3: a curve read from both ends.** `horn_graph`'s proof does not cover it: `R` runs past the
   curve's far end, and `lens_leaves` reads only the curve's own span. Build a shape that reaches the
   arm with such a curve, or show why none can. Then guard it (a refusal with its own named reason is
   fine) and pin the guard, or put the argument in the proof.
4. **The one-use guard** is pinned by nothing: its mutant leaves all of `topo` green. Pin it.
5. **The rename for the gate's counter.** The new name is wrong for this file, where `cell` means
   something else. Pick a name that is right here and still reads as `reach` to the counter.
6. **The filed P0** `two-plane-horns-meeting-tip-to-tip-at-a-vertex-shared-alone-are-not-parted`:
   add the second pair the reviewer found, `14v1 × 15v1` at `18v1`, which refuses the same way.
7. **The PR body:** add the per-solid census and the tour walk results claim 4 rests on, or say they
   were not run.

## YOUR CALL
Other NOTEs and the style findings: take every *sure* finding; take or argue down the rest in a line
of the PR body.
