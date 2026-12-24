

**Verdict: APPROVE-WITH-FIXES.** I found no wrong certificate and no new refusal. The fixes are to docs and rows.

All runs were at 1e-9 on head 9e08830618d, plus scratch tests and mutants switched at run time.

**The oracle.** I drew 30,000 random pairs:
- **Plane face:** the disc or the outer face, chart turned at random. In 18,000 of the pairs its cell was also cut at or beside the vertex.
- **Other face:** a plane sector or a cylinder patch through the vertex, leaned, yawed and rolled by 1e-10 up to large angles, on radii 0.05 to 10, on one side of the vertex or both. Ties were kept only where they are true.
- **Check:** the common points were computed directly, and one deeper than 3ε counts as a crossing.

9,203 pairs cross, and none was certified. The new arm certified 1,103 pairs that the arm switched off does not, and lost none. Both face orders always agreed.

## The claims

1. **The halves hold the face: holds.**
   - Cells cut at the vertex's row, column or both, and one 2e-16 past the row, all certify at six turns.
   - An arc ending inside the cell refuses.
   - A hole or more boundary is refused by `reach_holds_only` in both quadrants (inspection).
2. **A half parted by the curve: holds, for a stronger reason than the doc gives.** `tangent_at` reads the bend over both arcs, so once one half is "carried" the whole face is already proved off `y`'s carrier. The plane only stands in for the far edge's missing fact. Two circles that are equal only within ε never reach the arm (`continues` asks for exactly one conic).
3. **A half parted by a plane: holds.** The cover argument needs only that the ray be strictly inside, and a near-parallel ray is caught by the moved corner. With the upper arc starting 2ε along the circle, the pair refuses; without the corner move it certifies.
4. **One ε for a point: holds** (inspection, and the arc-end probes).
5. **Side and sense: holds.**
   - Certified: a tie stored the other way round, and an own tie beside another face's tie.
   - Refused: another face's tie alone, two own ties that disagree, and a tie within the band.
   - Reversed sense: the outer face covers the plane, and random sense covers the round face. A plane face with its stored sense reversed was not run.
6. **Must refuse: holds**, as above.
7. **Order in `first_order`: holds** (inspection). The later arms either need a shared edge or only certify. `TangencyUnread` and `OpensWithinBand` need shapes that this arm cannot part.
8. **The rows:** the body's mutants go red as listed. The gaps are findings 3 and 4.

## Findings

**1. MINOR, sure, inspection. The separator list is now incomplete.** `injective.rs:25751`: `departure`'s doc calls itself "the one place they are listed", and the PR does not add the half-by-half reading. The cut corner (`cut_apart`) and the per-piece carrier reading at `:26606` are missing too, from before this PR.

**2. MINOR, sure, inspection. Two docs were left behind by what the PR generalised.**
- `:19608`, "What is lost", bounds the moved corner by the sine of half the sector. That holds for the bisector only. `cut_corner` sends the reader there for any ray, where the sine is that of the edge against the ray and can be near zero.
- `held_to_facts` says that a part running on through `v` "holds both ends, and every edge is asked", and `Tangent::toward` (`:24460`) says `None` there. `halves_part` now passes its own `toward` for exactly such a part. Neither says that a caller may narrow it.

**3. MINOR, sure, demonstrated. No row shows that the column is the right cut.** With the bisector in place of the column, both rows stay green at all twelve turns. Yet the row's doc (`:49722`) presents the turns as testing the column. See the first style item.

**4. MINOR, sure, inspection. No row has two faces that cross.** Every refusal in the two rows is a valid touch with a missing, wrong or weak fact, or a wall lying along the far arc's ray. The closed tracker row lists "the disc's rim bent out past the wall on either side" as a must-refuse, and neither row builds it. My oracle covers it, but nothing in the tree does for this arm. A disc against a tangent wall of radius under one, with its true tie, would do.

**5. NOTE, sure, demonstrated. Two more guards in the new path have no row.**
- Dropping `parts([t.sine], …)` in `halves_part` leaves both rows green, and 6,000 random pairs without a wrong certificate.
- Dropping the strip's moved corner for a given ray does the same. It matters only where the arcs' ends stand apart, and both rows start them on one point.

**6. NOTE, sure, inspection. The shape the tracker row reported has no row.** It says that the walk cuts the disc at the vertex's row. Both rows centre the disc's cell on the vertex (`:49823`, `:49918`). It does work, as claim 1 says.

**7. NOTE, sure, inspection. A branch name reads as a tracker row.** `a-vertex-tied-inside-an-edge-or-a-face-keeps-no-tie-with-it.md` cites `embedgate/a-rim-through-a-vertex-in-two-halves` in the form of a row. It is this PR's branch, and no such file exists. A reader after the merge will look for it; the PR number would last.

**8. NOTE, likely, demonstrated. Cost.** On my probe's cells, mostly refused, the question took about 35% longer with the arm on (2.45 s against 1.81 s, debug build). Not measured on a body.

## Ratings

- **Idiom and structure: 3.** Sharing `cut_corner` is right. But the curve test is a second copy, and the axis loop looks avoidable.
- **Test quality: 4.** Twelve turns, both faces, and the body's mutants are true. But no crossing pair, and the cut itself is not pinned.
- **Honesty of docs and comments: 4.** The body is candid about what stays red and what was not run. The faults are omissions and stale neighbours.

## Style

- **Is the column needed at all? (Q7, likely; matters most.)** In 12,000 pairs, cutting along the bisector (`present_cut_corner` as it stands) certified 425 of the 437 newly certified ones, and none that the column does not. Most of the 12 it lost have no tie, and are parted by two planes alone. The doc itself says that a column near the tangent is bad and one near the normal is good, and the bisector is the normal. Since the curve reading already covers the whole face, the existing presentation and the existing pair might do, without `As::Over`, the axis loop, `by`, or "each point stands over one foot". The cost is that a near-half point may stand over the far foot, whose bend is proved but has no tier 3 fact. If that is why the column was chosen, the doc should say so.
- **A copy (Q1, sure).** `:26606` (`off`) and `:26939` (`carried`) are the same `tangent_at`, `parts`, `held_to_facts` chain, differing only in `toward`. The carrier arm above has a third. The next change to one will miss the others.
- **Is `halves_part`'s doc readable? (Q2, sure.)** Only partly: 42 lines of doc for 59 of code.
  - "What the other edge does at `V` is not asked" stands beside "The bend is read over both edges" (`:26864`). A new reader takes these as a contradiction. What is not asked is the other edge's *fact*.
  - It never says that the curve reading proves both halves.
  - The "So where `y` lies under both halves" paragraph restates the bullets.
- **`[by, by]` (Q7, sure).** `:19699` passes one direction twice so that `ray_between` sums it with itself. It works, but reads as a trick.
- **A misplaced comment (Q2, sure).** `:26899`, "On a plane alone", sits above a check that there is one piece. The plane is checked much later, inside `cut_corner`. The `Map::Chart` test at `:26924` looks unable to fail (likely).
- **`As::Over`'s doc (Q4, sure).** `:13893` still names `across_the_line` as its one user.
- **Formatting (sure).** `:49867` is one over-long doc line.

**Questions exercised:** Q1, Q2, Q3, Q4, Q5, Q7. Q6 lightly: what the body leaves red is on tracker rows. Q8 only around the functions named.

## Not checked

- 1e-6 and 1e-12.
- Any body: the three boss tests, sweep, step-import, and the body's counts of reds against the base.
- Ellipse rims; sphere, cone or torus partners; ties across a record.
- A hole in the cell and a reversed plane sense, by run.
- Clippy, the gate scripts and the docs build. `work.py lint` passes.
