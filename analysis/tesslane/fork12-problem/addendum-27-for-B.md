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

TESSLANE fork 12, designer, on addendum 26. (Read addendum-26.md; checked that `[mesh.winding]` says "a triangle may be thin", at README line 27. Nothing run.)

**1. The clause: yes, filled run-wide. The cell is enough, but the principle needs four words.** Our rule was that (c) stands unless it folds a face across a shared rim where (b) does not. One such cell decides it, and no further cell can restore (c), so the other two neighbour cells become controls for (b).

The plain-arm fold shows a third shape that the principle does not name: a rim's end inside *another rim's* chord span, with boundary points only and no lattice node (B10, the end of 23v1, between B2 and B33 on rim 8v1). The means cures it, because the end becomes a line and a line may not fall inside a chord, so the chord takes a point there. But the principle alone does not forbid it, and the principle is what Ev signs. So the fewest words:
> …no line of the lattice falls inside a rim chord's span, and no end of a rim stands strictly between two neighbouring lines **or inside a rim chord's span**, where a triangle can be wound against the face.

**2. A floor's points: yes, run-wide, as ends are.** That is what "lines as its ends are" means once ends are run-wide: lines on every face of the run, and a chord point on every rim of the run. A floor's extra point is a rim point off the division, which is the same hazard across a neighbour. The lane built them as lines "on every face holding it", that is, only the rim's own two faces. That falls short of the text. Either build them run-wide, or show by a cell that they need not be, and I'd build them. Floors bite only on short arcs, so the cost is small.

**3. The schedule clause: yes as written.** "A rim that a run divides is chorded as the next paragraph says, at a step no coarser than this schedule's, and not by this schedule."

**4. The `For Ev` lines: yes, both as written.** The quote is right: `[mesh.winding]` reads "Shape is not otherwise promised: a triangle may be thin…". If the principle changes as in 1, the "Why" paragraph's two mirror images gain a third line:
> …or a rim ends inside another rim's chord, and the end is past that chord.

**5. What sends the run-wide ci figures back, beyond the bounds already given** (outcomes no worse; no face meshing only with removal; correction rounds within bounds; triangles at most +25% in total and 2× per face, walked faces included):
- **Runs with many ends.** Report, per run, how many end lines it lays, and the largest single face's growth on the runs with four or more coaxial rims (the probe corpora, issue896, the wide tilted cylinder with n 100 to 114). If run-wide pushes one of those past 2× while (c) does not, that is a cost Ev must see, though not a reason to go back to (c).
- **Short pieces made by imports.** Count and give the shortest of the chords that run-wide creates on a rim between an imported end and that rim's own chord point. Any refusing, or taking a round, sends it back.
- **`route_disagree` greater than 0** anywhere, until each such run is named.
- **Any rim with fewer chords than its sides ask** (the 60 should now be 0). One left sends it back.
- **The spindle face**, read by (a) to (f).
