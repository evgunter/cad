---
id: a-witness-on-the-boundary-at-the-middle-and-open-over-the-box-parts-the-leaf-with-nothing-open
kind: issue
title: A witness that lies on the other solid's boundary at the middle and is undecided over the box is passed by, so the leaf parts from its nominal with nothing open and is never split
status: open
opened: 2026-12-24
priority: P1
cost: M
---

`stands::ladder` reads a complex's side off its first decisive witness. A witness
on the probed boundary passes (`Witness::On`), and one read in band is kept and
the next is tried (`Rung::InBand`, `Answering::Any`). Once a later witness
answers, the kept one is superseded and leaves the record.

So where a witness is `On` at the nominal and undecided over the box, both
builds go on to the same later witness and get the same side, and their records
differ: the nominal's holds that witness's boundary as a verdict and stops
there, and the box's goes on to the readings that the next face takes. Nothing is
open. A leaf that parts with nothing open is refused at once (`Parted`), where
one with an open reading is split and may certify smaller.

**Traced** on a build of PR 10137's c911669b1b, which read an edge wider than
main does. Of 400 random pairs of blocks 18 parted this way. In the one traced
(`subtract`, called from `join::resolve_roles_geometric` through
`shell_witness::complex_side`):

| | first face holding the point | the face across that edge | then |
|---|---|---|---|
| the nominal | on its last edge, `OnBoundary` | not asked | the next witness |
| the box | undecided at that edge | undecided at the same edge | the next witness |

The first difference in all of the eight looked at is
`LoopRead::PolygonBoundary` Zero at `f64` against the next face's
`SolidPointRead::OnPlane`. PR 10346's lane saw ten more on its own family, with
`LoopRead::PolygonSegment` in the second place.

PR 10137's present reading no longer shows it on any of these draws. It only makes
the boxes narrow enough: any other wide reading of a witness would part the same
way.

**The class.** Any climb where a nominal rung ends `Passes` on a decided boundary
and the box's ends in band: `stands::ladder` and `ladder_agreeing`
(`witness_rung`), and `solid_contain::point_in_solid_faces`' pass over the faces,
where the nominal answers at the face that the box leaves open. Not surveyed
further.

**Done** when such a leaf keeps an open reading, so that it is split, or when the
two records are read as agreeing where the answers do; with a row that boxes a
witness on a boundary.
