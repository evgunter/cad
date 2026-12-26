---
id: an-unread-seam-end-hides-the-overlap-its-seam-decides
kind: issue
title: A rod sunk in a longer block, its seam in the block's top, is still refused undecided, because its seam's unread ends are reported ahead of the seam's decided overlap
status: closed
opened: 2026-12-25
closed: 2026-12-25
pr: 11035
priority: P1
cost: E
---

Left by `touch-sites-read-no-side-for-an-edge-on-a-ruled-face`.

## What

A rod shorter than its block, sunk in it with its seam in the block's top,
has three touches: the seam in the top (`EdgeInFace`), and the seam's two
ends on it (`VertexOnFace`). The seam's touch reads a crossing. An end's is
`TouchUnread::Curved`, whose standing is an abort
(`link::TouchUnread::refusal`), and the backstop scans the ends first. So
`census::blocked` stops at the first end, and the pair is refused
`CensusUndecidable`. A rod longer than its block has no such end, and is
found to overlap.

## Why it stops there

By a ruling of the ONECOPY orchestrator
(`an-aborting-touch-waits-in-the-backstop-like-an-undecided-one`, closed
2026-11-10): the first touch whose reading aborts is reported at once, and
a later decided crossing does not hide it. It was made to keep a kernel
defect from being hidden, and measured when no reading had a crossing
behind an abort. This one does.
`census::blocked_rows::an_aborting_touch_is_reported_ahead_of_a_later_crossing`
pins it, with `Curved` as its example.

## The question

Should a *curved* touch that no reading reaches
(`TouchUnread::curved_unread`) wait for a decided crossing at another site
of the pair, while a fault (`Corrupt`, `OffInterior`, `NormalFault`, a
contradicted `EdgeTangent`, a pending face) still ends the reading at once?

- For: it says that nothing here reads the touch, and not that the body is
  broken. Two solids that overlap at one site overlap whatever another
  site is. The same ruling already lets the curved *stand-ins*
  (`Said::CurvedTouch`, `Said::FacePair`) wait, for that reason.
- Against: it gives an abort two meanings at this ladder, which is what the
  ruling was made to end.

The alternative is to read the end itself, by the tangent cones of the two
solids (`two-ruled-sheets-meeting-along-or-across-an-edge-read-no-side`).
That is a build of cost H, and it leaves the ends of a rod tangent to the
top unread.

## Evidence

`crates/sweep/tests/a_ruled_edge_in_another_solids_face.rs` pins the
refusal for the shorter rod and the overlap for the longer one.

**Measured with the change made** (branch
`censusread/ruled-edge-sides-curved-waits`, at `cb5081906b2`, default ε): the
shorter rod is found to overlap at every sunk pose of that file, a cylinder
and a cone, at `f64` and `Interval`. Over topo, sweep and editor-core
without the slow set, no other verdict that a test reads moves. The one
test of the ruling, in `census::blocked_rows`, is rewritten there: a fault
still ends the reading at once, and a curved touch waits. The slow set was
not run on it.

## Closed (2026-12-25): ruled "it waits"

The CENSUSREAD orchestrator ruled: a curved touch that no reading reaches
waits, and a decided crossing at another site of the pair wins; a fault
still ends the pair's reading at once. One decided crossing proves that the
solids overlap whatever another site is, and "no reading here" is no
evidence of a broken body. This revises the ONECOPY ruling for
`TouchUnread::curved_unread` alone.

- `census.rs`: the standing is a type. `TouchUnread::backstop_standing`
  gives `Kept::Unreached` for such a touch, and `Unrest` and `Scan` carry
  it, so `Aborts` there is a fault and nothing else.
- `census::blocked_rows::a_fault_hides_a_later_crossing_and_an_unread_curved_touch_does_not`
  replaces the row named above, and
  `a_touch_is_kept_by_its_causes_standing` reads every cause.
- `a_ruled_edge_in_another_solids_face` holds the shorter rod, and
  `intent_s5_c_quietable::a_rod_whose_seam_alone_meets_the_top_is_quietable`
  the pose measured above, which a `Gap` quiets.
