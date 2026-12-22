---
id: main-red-three-embedding-rows-refuse-plane-against-torus-turned-since-the-square-run-reading
kind: issue
title: main red (slow set): three sweep embedding rows refuse Departure, plane against torus across an edge, in turned and mirrored poses since PR 8450
status: closed
closed: 2026-12-07
pr: 8636
opened: 2026-12-06
priority: P0
cost: M
---


## Finding

Filed by the EMBED orchestrator, 2026-12-06, from the hosted run on
EMBED's PR 8359 and its lane's bisect.

Three rows of `crates/sweep/tests/self_intersection_proves_injectivity.rs`
are red on main. They are in the slow set, so a PR runs them only when
it edits that file; the nightly runs them every night.

- `a_four_arc_barrel_holds_at_both_scalars_in_every_pose`
- `the_rounded_octagon_holds_at_both_scalars_in_every_pose`
- `a_support_face_c1_through_a_vertex_is_embedded_at_its_tangent_joints`

Each refuses `Uncertified`, `Departure`, a plane against a torus across
an edge, in its turned and mirrored poses; as built they hold. The
barrel names its caps: `1v1` against `18v1` across `32v1`, and `2v1`
against `12v1` across `22v1`.

**Evidence.**
- Hosted: job 146140332521 (`test (kernel)`, PR 8359 at `ee389c9ed5`,
  2026-12-06 15:37 to 15:53Z), which tests the PR's merge with main.
- On `origin/main` `9d479e7bc7` alone, in the gate's `test` env
  (`--profile ci --ignore-default-filter`), all three fail the same
  way. So the red is main's, not that PR's.
- Bisected on main's first parents with the support-face row:
  `d073f65e13` passes, `35506f8477` passes, `f2a1206ec5` fails.
  `f2a1206ec5` is the merge of PR 8450 (`embedchart/square-run-t`).

**What is not known.** Which reading of PR 8450 refuses these pairs
(the refusal's text names the arm, not the cause), and whether the
torus carrier's separator (`work/embed/a-plane-face-in-a-torus-meridians-plane-has-no-separator-but-the-torus-carrier.md`,
branch `embed/torus-carrier`, in flight) certifies them again. EMBED's
lane on that branch is asked to read the three rows on its head and
will add what it reads here.

**Band.** P0 as filed: three valid bodies main certified in every pose
are refused once turned. The owning program re-bands it if it reads
the bodies otherwise.

**Debt.** The fix is owed by the lane that landed PR 8450. PRs that
edit the test file carry this red until then, annotated with this row.

## Traced, 2026-12-06 (embedchart/plane-torus-turned)

PR 8575 does not move them: on main at `155ff7415` all three refuse the same
way, the barrel's caps at the same cells (turned `1v1`×`18v1` across
`32v1`, `2v1`×`12v1` across `22v1`; mirrored `1v1`×`16v1` across `30v1`,
`2v1`×`14v1` across `24v1`), the octagon off the grid turned only. At
`f2a1206ec5^1` all three pass.

**Cause.** At a run, PR 8450's `graph_of` took the graph over
`square_to_both`'s direction first, and fell back to the carrier's
direction (main's earlier `t`) only where that graph did not build
(`over_first`). Where it built but did not read the pair apart, nothing
fell back: the departure was offered one graph per cell. On the barrel's
caps the square direction is far off the arc (62° as built, 74° turned),
for two reasons. First, a curve side's leaving direction is the plane
chart's axis, not the face's heading off the arc, and that axis is a
choice of the posed presentation (`curve XLo` as built, `curve YLo`
turned). Second, it is square to the torus's leaving direction at the
vertex alone, while the torus cell spans a quarter of its meridian. So
under it the patch's rate straddles zero (turned: `[−1.95, +0.001]`,
slope `[−1.94, −1.29]`), while under the carrier's direction, square to
the meridian at every point, it signs (`−[0.47, 1.88]`). Over every
pose and pair, no run cell is read apart under the square direction but
not under the carrier's; the reverse happens in 2 cells per pair as
built (recovered by splitting) and 7 to 108 turned or mirrored, where
splitting does not close. Designer A's `PROBE_TORUS` moves none of the
four cells.

**Fix.** `graphs_of` offers both graphs at a run, square first, and the
departure reads the pair apart under either (`over_each`). Each graph is
a separator of its own, so the reading certifies what either did; it
narrows nothing PR 8450 certified.

## Closed (2026-12-07, PR 8636)

At a run, `graphs_part` reads each graph `graphs_of` offers (square to both first, then the carrier's direction, built lazily) for its own signs and takes `.any`. Dual review. The three rows pass hosted (probe run 47722982927: barrel 153 s, octagon 71 s, support face 42 s). Census door, posed census and tour unchanged. Mutants M1–M4 are red on a fast unit row. PR 8450's debt is repaid.
