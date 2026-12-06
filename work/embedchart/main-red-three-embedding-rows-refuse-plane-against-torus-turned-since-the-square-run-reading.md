---
id: main-red-three-embedding-rows-refuse-plane-against-torus-turned-since-the-square-run-reading
kind: issue
title: main red (slow set): three sweep embedding rows refuse Departure, plane against torus across an edge, in turned and mirrored poses since PR 8450
status: dispatched
branch: embedchart/plane-torus-turned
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

## Evidence from `embed/torus-carrier` (2026-12-06)

Read on that branch's head (main `9adeb96810` merged; gate env, `test`
profile at opt-level 1, `--ignore-default-filter`) at the default ε,
1e-6 and 1e-12: `a_four_arc_barrel_holds_at_both_scalars_in_every_pose`,
`the_rounded_octagon_holds_at_both_scalars_in_every_pose` and
`a_support_face_c1_through_a_vertex_is_embedded_at_its_tangent_joints`
still fail, each refusing `Uncertified`, `Departure`, a plane against a
torus across an edge, as on main. The torus carrier does not clear
this row. Why, read off the code and not traced: the carrier arm runs
only where every edge the pair shares is a crease (`departure`'s
`creased`), and a fillet's plane and torus meet at a tangent joint.
