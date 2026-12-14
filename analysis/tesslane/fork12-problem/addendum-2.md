# Addendum 2 (2026-12-14T20:42Z): the implementer's measurement M-a, the count predicate

Asked: on main's behaviour (no removal), does a cell refuse exactly when the inner face's rim chord count differs from its column count? Over every swept cell at r 0.1, 0.05 and 0.02, with cells either side of a count boundary. Its reply, verbatim (the orchestrator has checked none of it):

(lattice-node-out) M-a: the count predicate. Measured on main behaviour (removal off, probe), N = 8, δ 1e9.

Cells: r 0.1, 0.05 and 0.02, each with c ∈ {−0.6, −0.3, 0, 0.05 … 0.95 in 0.05} and c 0.30 … 0.70 in 0.02. 132 cells. c 0.9 at r 0.1 and c 0.95 at r 0.05 panic in the boolean (no face to read).

What is logged for the inner face (v window 90°..270°): the chart points exactly on v0 and v1, and `nu`. Chords = (points on the rim) − 1. One rim often shows one point fewer (e.g. 7 and 6), which I read as the arc's end vertex landing a rounding off v1. So I take the larger count; where both rims agree they match it. The designer's ceil(span/50.625°) prediction equals the logged counts on every cell.

RESULT: refuses ⇔ chords ≠ nu holds on 129 of 130 cells read. Every refusing cell has nu = chords + 1:
- r 0.1: c 0.54, 0.55, 0.56, 0.58 (5 chords / 6 columns); c 0.8, 0.85 (6/7); c 0.95, face 1v7 (7/8).
- r 0.05: c 0.58 (5/6); c 0.85 (6/7).
- Every meshing cell has chords = nu. That includes r 0.05 c 0.8 (6/6) and c 0.9 (7/7), and r 0.02 at c 0.85 (6/6) and 0.9 (7/7).

THE ONE DISAGREEING CELL: r 0.02, c 0.95. 7 chords, nu 7, and it REFUSES FoldedTriangle on face 5v1 (19 fold rounds, then mid_cure), at δ 1e9.
- u window −345.787°..−14.213° (331.57°, so columns 47.37° wide).
- Rim points (both rims alike): −18.195, −64.425, −110.655, −156.885, −203.115, −249.345, −295.575, −341.805 (7 chords of 46.23°).
- The window is wider than the rim arc: the box's section curve reaches past the rim ends.
- The outer face 8v1 meshes.
- The row's table had "r 0.02: none". That sweep's 17 planes included 0.95, so either the row did not read this cell or main moved since. I have not traced which.
Under the signed rule, r 0.02 c 0.95 is not yet run. It goes with M-c/M-b next.
