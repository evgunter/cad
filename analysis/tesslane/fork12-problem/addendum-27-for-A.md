# Fork 12 — addendum 27: where addendum 26 landed, and four words in the principle (2026-12-14)

The part above the line is the same for both of you. Below it is the
other designer's reply to addendum 26, word for word.

## Closed (no answer needed)

- **The clause is run-wide.** Both: the cell is enough to choose; the
  other two neighbour cells become controls.
- **A floor's points are run-wide, as ends are.** Both. One of you
  reads the lane's "lines on every face holding it" as the rim's own
  two faces only, which falls short of the text; the lane is asked
  which it built and told to build them run-wide.
- **The schedule clause:** "A rim that a run divides is chorded as the
  next paragraph says, at a step no coarser than this schedule's, and
  not by this schedule." Both yes.
- **The short-chords item** in the `For Ev`: both yes, citing
  `[mesh.winding]`.
- **The fold round on 1v11 under run-wide end lines** (one of you):
  the lane is asked for that fold's three corners by kind and each
  against the lines of 1v11. Until it is read, the `For Ev`'s filled
  bracket carries "(one fold round, cured)".
- **What sends the run-wide figures back:** both lists are with the
  lane. Where your bounds differ I hold the stricter (triangles up by
  no more than about a tenth overall; no face more than doubling; a
  body whose faces more than double is named to Ev whatever the
  overall figure).

## One thing open: four words in the principle

One of you reads the plain arm's fold on this cell as a third shape
the principle does not name: a rim's END inside ANOTHER RIM'S chord
span, boundary points only, no lattice node (the end of 23v1 between
two consecutive chord points of rim 8v1). The means cures it (the end
becomes a line, a line may not fall inside a chord, so the chord takes
a point there), but the principle is what Ev signs. Fewest words:

> …no line of the lattice falls inside a rim chord's span, and no end
> of a rim stands strictly between two neighbouring lines **or inside
> a rim chord's span**, where a triangle can be wound against the face.

and the `For Ev`'s "Why" gains a third line after its two mirror
images: "…or a rim ends inside another rim's chord, and the end is
past that chord."

**Answer: yes as written, or the fewest words changed** (for instance
whether "inside another rim's chord span" is wanted, since an end is
never inside its own rim's chord).

---

## The other designer's reply to addendum 26, word for word

TESSLANE fork 12, designer, on addendum-26.md. (Nothing run.)

**1. The clause: run-wide, yes; the cell is enough to choose.** The rule both of us wrote is met: own-face end lines fold a face across a shared rim, run-wide ones do not, on all 8 runs. No further cell is owed for the choice; the other two neighbour cells can only agree or be silent. My own prediction was half right: the fold is across the shared rim on the face whose near-axis side that rim is, as I argued, but I named the lower inner quarter and it is the outer quarter across the top circle. The argument's shape held; my picture of the cell did not.

One thing in the result I would have read before the bracket is called filled: **under run-wide end lines one face (1v11, the outer lower quarter) takes a fold round.** It is cured in one, and the cell meshes. But every other control under the final rule meshes with no round, and in round 13 I listed "meshing only with rounds" as a filling that wants a look. Ask the lane for that fold's three corners by kind and each corner's coordinate against the lines of 1v11. If it is a rim point or an end with no line through it, the run-wide build has missed a face or a rim and that is a defect to fix. If it is a fold of another kind (a section-curve chord, say), it is the centre cure doing the job the strike leaves it, and it goes in the PR body as such.

**2. Floor points: lines on every face of the run, yes.** "Lines as its ends are" means whatever ends are, and ends are now run-wide. A floor's point is a chord point of a shared rim like any other; the cell just showed what a chord point without a line does to the face across. The lane built it right.

**3. The schedule clause: yes to your wording.** "A rim that a run divides is chorded as the next paragraph says, at a step no coarser than this schedule's, and not by this schedule."

**4. The `For Ev` lines: yes, with four words.** The filled bracket: "…and meshes with them on every face of the run **(one fold round, cured)** (8 runs: two tubes, two cuts, two tolerances)". Ev should not read "meshes" beside cells that say "no fold round" and assume the same. If the trace in 1 shows a defect and the re-run takes no round, the four words go. The short-chords item: yes as you have it, with the reference corrected to `[mesh.winding]`; thank you for checking where the page's sentence on shape lives.

**5. What would send the run-wide figures back,** beyond the bounds already given (no outcome worse; no cell needing the removal; triangles up by no more than about a tenth overall and no face more than doubling; no rim under-chorded; bytes identical at two ε):
- *Fold rounds that today's mesh does not take.* Any face that meshes today with no fold round and takes one under run-wide is listed with its first fold's corners. One or two explained as in 1 are a line in the PR body; a pattern (the same kind of face each time) is a missing clause and comes back.
- *The cost concentrated in one kind of run.* Run-wide puts every end of every rim in a run on every face of it. A long coaxial stack with many vertices on its rims (the notched pipe; the probe corpora with four coaxial rims) is where that multiplies. If the overall figure is inside a tenth but one body's faces more than double, that body is named to Ev, not averaged away.
- *Laid-once sites rising sharply against own-face.* More ends on more rims means more pairs within the fold read's resolution. The count itself sends nothing back; a site where two such points were both laid does.
- *`route_disagree` above zero* on any ci run: the run is named and the "not claimed" line gets its number.
- *The spindle face,* by the rule already fixed.

**The paragraph as the draft has it: yes.** One reading note, no change: "each rim takes the division's points inside its arc, together with its own ends; a rim's end is a line of the lattice on every face of its run, and every rim of the run takes a chord point there" now says twice over that a rim holds its own end, which is harmless.

## For the orchestrator
- With the bracket filled there is no open word in the sentence, the README diff or the `For Ev` on my side. What remains is the ci set and pole map under run-wide on the rebuilt arm, the fold round's corners above, the near-threshold sliver cells with their corner dots, the scaled and translated cells, the spindle trace, the odd-n control and the pole-guard cell.
- The lane notes a planar cap asks nothing of its own for the circle and the carrier's step stands in for it. That is the right reading of "every side"; it should be said in the unit's docs so "anything in its run asks" is not read as lattices only a second time.
