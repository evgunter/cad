# Lane `spline-corner` (EMBEDCORNER, 2026-12-26)

Common terms: `briefs/duet-common-1226.md` on this branch. Read it first; it binds.

**Your row:** P0 `work/embedcorner/a-corner-of-two-spline-edges-square-to-the-chart-is-read-by-no-run.md`. Read
the whole body, and the two rows it cites (the closed EMBEDSMOOTH row on the C-prism, which lists four ways to mend
this exit; `embedgate/a-planar-corner-of-two-straight-nets-is-presented-at-no-depth`).

**What to make true.** A plane face's (or a spline wall's) corner where two spline edges meet square to the face's
chart axes, the next edge not advancing along the axis the first advances on, is read in `graph_read`
(`crates/topo/src/injective.rs`), so the six bodies in the row's table are `Embedded` at rest, or refuse at a named
exit for a reason you argue. The draft of the plate less the loft, and of the plate with it united, must build.

**What changed since the row was filed (read it before you trace):** main `192ae4d98a` (EMBEDSMOOTH,
2026-12-25), "A spline wall's corner at a vertex alone is read as its quadrant", changed `injective.rs` and added
`crates/topo/tests/presentation_rows/spline_quadrant_rows.rs`. Find out whether it moved any of the six bodies, and
build on it rather than beside it. PR 10808 (merged) made the turned bodies `Embedded`.

**Where the defect starts.** The row traces two causes: a spline edge has no form past its end
(`Through::stops`), and a straight spline is not taken as a line, so `stays_behind`'s fold-back does not apply. The
angle is already decided (`leaves_curve`). Decide, from the trace, which of the mends is the one that stops the class
(a straight spline read as its line wherever it is one to within what the reading proves, or a spline edge carried
past its end by its own form, or a corner reading that takes the decided angle), and argue it in the PR body. A
straight spline read as a line is sound only where its deviation from the line is bounded by something the reading
proves; name that bound and pin it.

**Body rows:** the row's bodies, in the program's poses, at both scalars. The loft fixture is in the row (degree 2,
square `±0.5z`, flared trapezoid, square; `z` = 0.02 m); if a fixture for it already exists in `crates/sweep/tests`
or `crates/topo/tests`, reuse it.

**Review tier: dual** (letter M, logged): the review will try hard to make your reading certify a crossing, so
your report's numbered claims to falsify should say exactly what the reading proves and where.
