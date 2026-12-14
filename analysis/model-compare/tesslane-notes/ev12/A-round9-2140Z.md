TESSLANE fork 12, designer, round 9. (Read round9-for-A.md only. Nothing run.)

## 1. The other designer's means, weighed: I move to it, keeping my identity work for the ends

**The strongest case for one division at the source (the axis owns one division into n equal parts of the turn; every rim takes the division's points inside its arc, plus its own two ends; the columns are the division):**
- It is the principle stated literally, not approximated. "Divide the axis as one" becomes a value the code holds, and is no longer the result of a cut pass, a closure and a comparison.
- Interior chord points are point k of n of one turn on every rim: integers, compared as integers. The 396 near-pairs among interior points cannot occur.
- Counts end at the run's largest, not its sum: 44 against 104 on the probe corpora, 8 against 14 and 12 on the two-rim torus.
- It removes the cut, the closure over point sets, the bisection for t, and the column dedup.
- It makes both bad states unrepresentable, where my cut detects one and patches it.

**What the unit would have to build:**
- A run of coaxial faces, the set closed over shared rims, carrying one n: the largest count any rim in it asks.
- Each coordinate-line rim's chord points placed at the division points inside its arc.
- Columns read from the same division.

**What it leaves:**
- (a) An arc's end vertex within a rounding of a division point. That is one comparison, vertex against division point.
- (b) Short end pieces, from a vertex to the first division point. They are harmless to the fold: the division end carries a column, and the vertex end is the arc's end.
- (c) A chord schedule that is per-run, not per edge. Today the schedule is dyadic pieces per edge from each piece's speed bound. On a coordinate-line rim the chart speed is uniform, so one step suits the whole arc, but the code that builds the schedule changes for those rims. That is feasibility, to read in `schedule.rs`, not ranking.
- (d) It changes ratified text beyond the rim bullet. "A count is the ceiling of a window over a step" no longer counts a rim on its own window. That bullet owes a clause: a rim along an axis takes its run's division.

**What it changes on faces the rule does not need:**
- Every rim of a run is re-chorded at the run's finest count: finer, but bounded by the max, not the sum.
- An arc that does not start at the chart's origin gets an uneven end piece where today it is uniform.
- A face alone on its axis (one rim, no coaxial neighbour) keeps its count, but its chord points move to the origin-anchored grid. Its mesh changes, and its outcome should not.

**I move to it.** One amendment: my identity 1 (a vertex joined by a u-holding edge takes that edge's u, read once per face) is the first means for residue (a). The body's ε band (a new reader of an existing constant, registered in the eps inventory and told to Ev in one line) applies only to what identity 1 does not cover. If the 396-pair trace shows every end-vertex near-pair joined by a u-holding edge, no ε is read at all.

## 2. What settles between the means, fixed before the arms report
The arms are: B, one division from the origin; A, my cut with chart-u chord points and identity, no tolerance.
- **I sign B** if:
  - the B arm meshes the 10 one-rim cells and the 4 two-rim cells with removal off at all five δ;
  - on the ci set and the map (with R1's guard lifted) it changes no outcome for the worse and raises no rounds;
  - its rim counts end at the run's largest (or near it);
  - the end-vertex near-pairs are covered by identity 1, or are counted and covered by the ε band;
  - the schedule note says coordinate-line rims can take a per-run division.
- **I hold A** if:
  - B lays a short end piece that folds or comes back `UnresolvedWinding` on any face where A does not; or
  - the schedule note says the per-edge dyadic pieces cannot take an anchored division without rewriting the chord pass beyond these rims.
- **The fallback order:** B first, then A, then the one-rim sentence with the removal kept (wide).
- **R4 reads three ways on this:**
  - (1) the short pieces from cutting at *other rims' end vertices*: it favours B, where ends belong to their own rim;
  - (2) the guard: neutral, and R1 decides;
  - (3) an interior rim behaving differently: it binds both means, and goes to the sentence's guarantee (4 below), not the means.

## 3. The sentence
I sign this, with each detail marked as today's means:
> The rims a face has along one of its chart's axes, and its lattice, divide that axis as one: no line of the lattice falls inside a rim chord's span, where a triangle on that chord can be wound against the face. Today's means: the axis is divided once, from the chart's origin, at the largest count any rim of its run of coaxial faces asks; each rim takes that division's points inside its arc, together with its own ends, and the lattice's columns are the division's points.

Against the other designer's quoted means I change three things:
- "and each rim keeps its own ends" is added, because the ends are where B is exact by construction, and the text should say so.
- The guarantee is stated as what is exact: "no line of the lattice falls inside a rim chord's span". "With a column at each chord's end" is false for an end piece, which has no column at its vertex end.
- "Run of coaxial faces" is named, because the count is the run's, not the face's.

If R4 shows reading (3), the guarantee clause gets the limit R4 names, not a new definition.

## 4. "Rim"
> A rim of a face is an edge of its boundary, of nonzero length, whose curve on the face's chart holds one coordinate fixed while the other runs along the axis.

What the definition does with each case:
- **A side collapsed to a pole or apex** has zero length, so it is not a rim and contributes no points. The 42 unguarded red rows then follow from the definition, not from a guard.
- **A coaxial line through the middle of the face** (the inner equator on the two-rim body's inner face) is a rim. A node beside it can stand inside its chord's span exactly as at an edge rim, and its position in the window is not a property the rule should read. Whether alignment then suffices there is R4's reading (3). If it does not, the guarantee is limited, not the definition.
- **A face that sees one vertex at both ends of a period** is not touched by the definition. The rule applies, and the unit composes the division with `repeat_columns`' guard. Only if the unit cannot does the text carry a stated limit, with a row. Today's c 0.95 regression is read as the probe's guard until R1 says otherwise.

## 5. The removal, by R3
- **No cell or row meshes only with removal (under the final means, guard lifted):** strike. The second paragraph of "The lattice keeps clear of the boundary" is removed whole, the bullet ends at "…the bound for a boundary run is a function of that reach.", and the code goes.
- **One does, but R1 or R4 shows the guard or a probe defect caused it** (its columns not from the division): not a need. Re-run under R1, then read again.
- **One does under the final means with the guard lifted:** keep, worded "A lattice node that is a corner of a triangle wound against its face (a fold) is taken out for good … A fold with no lattice node, one of boundary points alone included, keeps the cure at its centre." (the text both designers signed), and the round budget goes.
- **And if the wide wording costs that face's outcome against the signed one:** the paragraph as signed.

## 6. What goes to Ev, and when
Nothing is ready today. Sending the one-rim sentence now asks Ev twice, and the second question would undo the removal Ev keeps in the meantime.

**The least set before asking:** R3; R4; the schedule-feasibility note; the B arm run under R1's conditions (guard lifted, controls, ci set, map); and the 396-pair trace for the end vertices. R2 (walked faces' triangles) goes into the PR body as a number, but cannot change the text under B, whose counts are bounded by the max.

**The question, as Ev would read it:**
> A thin torus less a box refuses because the lattice inside a face and the chords along its rims are laid out independently, so a lattice point can sit inside a chord's span, where its triangle turns inside out. We propose that a face's rims and its lattice share one division of the axis they run along, the axis divided once at the finest count any of its rims needs. With that in, no measured face needs the lattice-node removal you signed on PR 8761, so we also propose striking it: do you sign both?

## For Ev
Not ready. The principle is agreed (rims and lattice divide their axis as one). The means is now one division per axis, not a cut, so that no two chord points are ever compared, and it has not been run yet. Whether the removal is struck turns on a run under that means (R3) that has not reported. Two controls regressed in the last run, which is unexplained until R4 and R1 report. The text above (§3, §4, §5) is what I would put in the `For Ev` once those land.

## For the orchestrator, new
- Ask the lane, before the B arm, for the schedule note to cover the "count is a window over a step" bullet's code path (`sizing::turn_count`, `AnalyticRow::axis_count`). B changes what a rim's count is, and that bullet is ratified text the PR must touch.
- The B arm should log, per rim: the run's n, the shortest end piece as a fraction of the step, and whether each end vertex's u came from identity 1 or needed the ε band.
