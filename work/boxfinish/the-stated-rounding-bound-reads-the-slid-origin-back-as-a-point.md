---
id: the-stated-rounding-bound-reads-the-slid-origin-back-as-a-point
kind: issue
title: The stated rounding bound reads a face's slid origin back as a point, so the anchor's place leaves the slide through its lever
status: closed
opened: 2026-12-13
priority: P2
cost: E
refs: [9047, 9016, 7835]
closed: 2026-12-21
pr: 9716
---

Found by `boxfinish/anchor-place` (PR 9047), which reads a face's anchor
at a place of itself inside `geom_brep::surface_anchored_at`, under
DL5.2's place-row sentence (Ev, `[ev]` PR 7835): a place may be read off
a value only inside an operation whose result is the same set at every
place it could have been, "and it does not leave that operation".

## What

`topo::props::rounding_bound` (the lane-free arm of `certify_role`) is
reached wherever the walk holds no quadrature lane. That is at `f64`,
`Probe` and the duals, whose quad lane is `None`, and on the closed-form
route at
`Interval` and `Sym<Interval>` too. A place is read only at those last two
(their policies supply the door), so the leak is live there. It slides
each face itself (since PR 9047, under its own statement-scoped `#[expect]`
whose reason says it is not admitted). For a plane or a cylinder it then reads the anchored
surface's `frame.origin()` as a point: the larger 1-norm of that origin
and of the loop points about the shell's reference, the `R_f` of its
model. At `Interval` and `Sym<Interval>` that origin is the slid one, so
its coordinates carry the chosen place. This is the one reader of a slid
origin as a point (PR 9047's sweep). No type stops it, and Ev was told so
on PR 7835. The `Bounds` ledger's `anchor_place` entry names it.

## Is it admissible

It is not the datum the closed form used. `closed_form_about` slides the
surface moved by `−about` (its anchor is the moved loops' mean), while
`rounding_bound` slides the stored surface again: a
second place read, and at `Sym<Interval>` three fresh unknowns per face
per call. The two places are points of one anchor enclosure, one carried
by `−about`, so the lever is off the computed datum's by at most that
enclosure's width plus the move's rounding. It is a stated model bound,
not a certificate. Either way it is not admitted by the sentence's
letter: its number differs with the place, so the place leaves the slide
through it.

It is also the slide's PLANE arm's only production reader. A plane with
loops goes to `planar_face` before `closed_form_of` reaches the slide, and a plane with none
to the empty rule, so only `rounding_bound`, which anchors every face,
reaches that arm.

## Where it goes

ONEROUND's PR 9016 (`oneround/certified-role`) makes a role's certifying
read the scalar's own re-derivation. It leaves the lane-free arm, and
with it `rounding_bound`, reachable only where the quad lane is `None`:
at `f64`, `Probe` and the duals. What matters is that no place is read at
any of them (`AtRestPolicy::anchor_place` is `None` at all three).
ONEROUND's parked
row on that branch,
`work/oneround/a-duals-role-is-its-bases-read-and-the-stated-rounding-bound-goes.md`,
removes the stated rounding bound itself. Close this row when 9016 lands
and the lane-free arm is checked to be reached on main only at scalars
whose policy reads no place (`f64`, `Probe`, the duals), or when the
parked row lands, whichever comes first. Until then nothing changes the
bound's numbers: PR 9047 keeps them as main has them.

`rounding_bound`'s statement-scoped `#[expect]`, whose reason begins
"anchor_place: NOT admitted", is the listing's one licensed inadmissible
use, and it goes when this row closes. A second such reason is not
admitted by imitation.
