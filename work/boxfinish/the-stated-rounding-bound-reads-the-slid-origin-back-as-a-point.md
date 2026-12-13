---
id: the-stated-rounding-bound-reads-the-slid-origin-back-as-a-point
kind: issue
title: The stated rounding bound reads a face's slid origin back as a point, so the anchor's place leaves the slide through its lever
status: open
opened: 2026-12-13
priority: P2
cost: E
refs: [9047, 9016, 7835]
---

Found by `boxfinish/anchor-place` (PR 9047), which reads a face's anchor
at a place of itself inside `geom_brep::surface_anchored_at`, under
DL5.2's place-row sentence (Ev, `[ev]` PR 7835): a place may be read off
a value only inside an operation whose result is the same set at every
place it could have been, "and it does not leave that operation".

## What

`topo::props::rounding_bound` (the lane-free arm of `certify_role`, reached
when a walk holds no quadrature lane) takes each face through
`face_anchored`. For a plane or a cylinder it then reads the anchored
surface's `frame.origin()` as a point: the larger 1-norm of that origin
and of the loop points about the shell's reference, the `R_f` of its
model. At `Interval` and `Sym<Interval>` that origin is the slid one, so
its coordinates carry the chosen place. This is the one reader of a slid
origin as a point (PR 9047's sweep). No type stops it, and Ev was told so
on PR 7835. The `Bounds` ledger's `anchor_place` entry names it.

## Is it admissible

It is sound at every place: the closed form is computed about the slid
datum, so a lever read off that datum bounds the rounding of the
computation actually made there. It is not admitted by the sentence's
letter, though: the bound's number differs with the place, so the place
leaves the slide through it.

## Where it goes

ONEROUND's PR 9016 (`oneround/certified-role`) makes a role's certifying
read the scalar's own re-derivation. It leaves the lane-free arm, and
with it `rounding_bound`, reachable only at a dual, where no place is
read (`AtRestPolicy::anchor_place` is `None` there). ONEROUND's parked
row on that branch,
`work/oneround/a-duals-role-is-its-bases-read-and-the-stated-rounding-bound-goes.md`,
removes the stated rounding bound itself. Close this row when 9016 lands
and the lane-free arm is checked to be dual-only on main, or when the
parked row lands, whichever comes first. Until then nothing changes the
bound's numbers: PR 9047 keeps them as main has them.

