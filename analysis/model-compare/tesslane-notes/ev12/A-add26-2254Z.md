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
