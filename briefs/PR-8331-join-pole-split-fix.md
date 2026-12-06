# PR 8331 fix pass 2 — the join's split at a pole, found by the second review

You are an implementer lane for TESSLANE on `tesslane/near-pole-circle` (PR 8331). Read
`docs/prompts/implementer-discipline.md` in full first; it binds you. Work on the branch as it
stands (head `a470bcac6c7`, whose code head is `45808492b7c2284696066d713008fab930ad1360`; the
commit after it is a render). A review of the whole unit is still running on that code head from
its own checkout: your pushes do not disturb it, and its remaining findings may follow as a
second list.

Foreground rule, both halves: never arm waiters or background chains for your own builds or
tests; launch any job that outlives a 600 s foreground call `setsid`-detached and poll it in the
foreground. One `CARGO_TARGET_DIR` of your own, outside the worktree. A private scratch
directory of your own; nothing in a shared scratchpad. Push after every coherent step.

## The finding (verbatim from the reviewer, DEMONSTRATED)

> MAJOR 1 — at ε 1e-12 the rod by the pole, ball less rod, refuses on the head at four δ of
> twelve where the base meshes all twelve; the unit pins and stands down one of them.
>
> Body: the suite's own (`spline_section_trims::rod_by_the_pole(1e-2)`): `ball_poled_y(0.3)` at
> the origin, a rod of radius 0.1 along z from −1 to 1 at y = 0.3 − 0.01 − 0.1,
> `topo::subtract(ball, rod)`. Door: `crate::tessellate(&body, δ, Tol::witness())` then
> `validate::check_mesh`, release, `CAD_TOLERANCE_EPS=1e-12`.
>
> head (45808492b7): δ 2e-1, 1e-1, 7e-2 and 2e-2 → `UnresolvedWinding { face: FaceKey(2v1), …
> corners: [[-1.490654912009783e-11, 0.28999999…` ; δ 5e-2, 3e-2, 1e-2, 5e-3, 2e-3, 1e-3, 5e-4,
> 2e-4 → Ok.
> base (23b86d3d7f): Ok at all twelve (88 triangles at the three coarse δ, 208 at 2e-2).
>
> Extent, head at ε 1e-12, 144 cells over those twelve δ: the rod at gap 1e-2 under A∪B, B∖A,
> A∩B; A∖B at gaps 3e-2, 1e-3 and −0.05; tilted pair d 1e-3; circle beside the pole 1e-3 (a∪b)
> and 1e-5 (a∖b); cone and ball d 1e-3; a rod through the ball's centre: all mesh, closed, within
> δ. Only the four cells above refuse. At ε 1e-9 and 1e-6 the same body meshes at every δ on the
> head.
>
> Not established: the mechanism at 2e-1, 1e-1, 7e-2. The refusal's first corner is the one the
> filed row gives for the 2e-2 cell, so it reads as the same side through the axis, but I
> measured the outcome, not the split.

## What is already known

`work/tesslane/the-join-splits-a-side-through-a-pole-at-the-pole-vertex.md` (filed by this PR's
first fix pass, P2, M) has the mechanism at the 2e-2 cell, measured: the cap's boundary holds
two chord points opposite each other across the pole axis to 1.5e-11; the triangulation joins
them by a side through the axis; `join::split` (PR 7573's split) splits that side at the foot of
its straight midpoint on the surface; the midpoint is on the axis, so the foot is the pole; the
split point lands 4.8e-16 from the pole vertex the face already holds; the piece (19, split
point, pole vertex) has a height inside the winding's rounding allowance and the face refuses
`UnresolvedWinding` (`tessellate.rs`, the `first_unresolved` read after the split). The PR pins
that one cell as a refusal at ε 1e-12 (`spline_section_trims::every_op_meshes_but`).

## Ruled by the orchestrator

The pin is withdrawn. A part that draws on main does not stop drawing on this PR while the cause
is known and is ours to fix; one pinned cell was accepted while the session was down and it is
four, of which three were neither pinned nor listed. **Fix the cause in the join, in this PR**,
and close the row with it.

1. **Measure first.** Reproduce the reviewer's four cells and the eight that mesh. At each of the
   three new cells record the split: the two boundary points, the side, the straight midpoint,
   its foot, the nearest vertex the face already holds and its distance, and the piece whose
   winding is unresolved. Say whether it is the row's mechanism at all four. If it is not, stop
   and send me what it is.
2. **The fix is the row's:** a split whose foot coincides with a vertex the face already holds
   must not mint a second copy of it. Decide between using the held vertex as the split point and
   not splitting that side from what the split is FOR (read PR 7573's argument where `join::split`
   documents it: what the pieces must satisfy, and whether pieces through the held vertex satisfy
   it), and say which and why in the PR text. "Coincides" needs a rule that is not a new tolerance:
   the candidates I can see are the body's band (the lane already decides a vertex on or off a
   singular point at the band, `chart_table::AnalyticRow::is_singular`) and the winding read's own
   rounding allowance (`validate::resolved_normal`): pick by what the failure is (a piece whose
   winding cannot be resolved), not by what makes the cell pass, and say what you did not pick and
   why. It must hold for any held vertex, not only a pole: say whether a non-singular held vertex
   can be the foot, and give it a row if it can.
3. **Why ε 1e-9 and 1e-6 mesh.** One sentence, measured: what differs there (is the foot
   identified with the pole by the band, or is the side never made?). If the same sliver exists
   there and passes by luck of rounding, that is part of this finding.
4. **Rows.** The pinned cell goes back to meshing at ε 1e-12 and the stand-down in
   `every_op_meshes_but` goes; the three coarse δ join the row's grid at that ε (through the
   public doors, with the acceptance battery, as the row's other cells). A unit row on
   `join::split` with a side through a held vertex's foot, red without the fix. Fast-set bar 0.25 s
   alone; slow rows go in `.config/nextest.toml`'s `ci` filter.
5. **Nothing else moves.** Run mesh at ε 1e-9 (incl. slow set), and mesh's and sweep's meshing
   modules at 1e-6 and 1e-12, before and after; list every row and every pinned count that moves.
   I expect none but the four cells. A count that moves elsewhere is a triangle the split used to
   mint and no longer does: name it.
6. **Text.** PR 8331's "What still refuses" section and the row's `## Pinned` say what is true
   after the fix; the row closes in this PR (do not edit `work/tesslane/log.md`; the orchestrator
   writes the log and the state-sync last). Send me the replacement paragraphs for the PR body
   with your report; you do not edit the PR or comment on GitHub.
7. **Sweep.** The class is "a constructed point that lands on a point the patch already holds".
   Sweep for the shape (other places that mint a vertex at a foot, a midpoint or a projection
   without asking whether the patch holds it: the fold cure's inserts, the correction's inserts,
   the chord pass at a singular point), list the hits with a disposition each, and say what the
   sweep's pattern could not match.

If the fix turns out not to be contained (it needs the triangulation changed, or a held-vertex
query the join has no access to), stop after step 1 and step 3 and send me the measurement and
what it would take; do not widen the pin on your own.

Report: a frozen head, hosted `gate ok` on it, the measurement, what moved, the sweep, the PR
paragraphs, ≤150 lines. Poll hosted CI in the foreground until it concludes; do not end your turn
on a wait. Your commits carry your own trailer; no model or reviewer is named in any text you
write into the tree.
