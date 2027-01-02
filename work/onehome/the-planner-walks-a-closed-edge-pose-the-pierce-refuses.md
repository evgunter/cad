---
id: the-planner-walks-a-closed-edge-pose-the-pierce-refuses
kind: issue
title: The vertex-vertex planner walks a closed edge's lone-vertex pose that the pierce refuses: two policies for one pose
status: open
opened: 2026-11-16
priority: P2
cost: M
---

Found by the review of PR 7008 (2026-11-16).

At a closed edge's lone vertex with a germ along it
(`StrutFacing::ClosedEdge`) the edge key names no half, and the two
callers do different things:

- The vertex–vertex planner (`crates/topo/src/boolean/insert.rs:2049`)
  gets `None` from `strut_faces_first` and walks the germs
  (`walk_faces_first`).
- The pierce (`crates/topo/src/boolean/vtxfac.rs:1392`) asks
  `strut_at_closed_edge` and refuses `CurvedBooleanUnsupported`.

That is two policies for one pose. Neither is checked: no row reaches the
pose (`a-strut-pose-row-with-an-oracle-independent-of-the-tip`, merged below).

**The reviewer's doubt, at a wrap tip.** `strut_facing` answers
`PlusFirst` at a wrap edge's tip whenever a germ runs along the wrap edge
(`insert.rs:2365`), on the argument that a germ along it is met first
beside the arrival and last beside the departure. But where the run holds
the tip's one real half, `run_site` gives the tip `TipSide::Other`
(`crates/topo/src/star.rs:403`), so the run's start germ may lie beside
the departure instead. Base (before PR 7008) refused there and head
builds. No row reaches the pose either way.

## Done when

The pose has one policy, read by both callers, and the wrap-tip facing is
checked against a row that reaches it.

## Merged from `a-strut-pose-row-with-an-oracle-independent-of-the-tip` (2026-12-24)

The row both policies need: one that reaches a strut at a closed edge's
lone vertex with a germ along it, with an oracle independent of the
star's tip (`crate::star::Site::tip`), so that an answer there can be
checked. None does today: a section along a closed piercing edge puts
the whole edge on the pierced face. With that row the pierce's refusal
(`boolean/vtxfac.rs`, which states the gap in a comment) can be lifted
or argued, and the planner given the same answer.

## The pierce's pose is reached (2026-12-25)

A ball combined with a half of itself reaches the pierce's refusal, with a
closed-form volume as an oracle that does not read the tip
(`a-ball-with-its-own-half-refuses-at-the-rims-one-vertex`). The planner's
side is still not reached.

## Read 2026-12-26 (nothing run)

Both policies are still in the code. The planner (`boolean/insert.rs`, the
one non-test caller of `strut_faces_first`) falls to `walk_faces_first` on
`None`; the pierce (`boolean/vtxfac.rs`) refuses
`CurvedBooleanUnsupported` where `strut_at_closed_edge` says yes. The two ask
one classifier, `strut_facing`, so they agree on which pose it is and differ
only in what they do with it. The pierce's comment still says that no row
reaches the pose. It also says that the pierce mints by the orbit's tip alone
(`site.tip()`), so lifting its refusal would answer from the tip, and the
planner answers from the sector walk: one policy needs a choice between those
two sources, not only the removal of one branch.

## The pierce's half is taken (2026-12-29)

The pierce mints the strut there by the orbit's tip
(`crate::star::Site::tip`), and `insert::strut_at_closed_edge`, which only it
asked, is gone. The row that reaches it is
`a_body_cut_in_two_unites_again::a_ball_holds_each_half_of_itself` (sweep),
against the caps' closed volumes. The facing itself is held by no row: with the
strut turned at that pose, the ball's operations answer the same, since both
germs run along the one closed edge and the join reads the chord's sense off
the loop (`chord_join::closed_chord_runs_forward`).

What is left is the planner's: at the same pose it still walks the germs
(`strut_faces_first` answers `None`, and `walk_faces_first` orders them), it is
still not reached by any row, and the wrap-tip facing doubted above has none
either.
