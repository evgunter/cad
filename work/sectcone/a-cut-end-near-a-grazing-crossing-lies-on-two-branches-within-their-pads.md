---
id: a-cut-end-near-a-grazing-crossing-lies-on-two-branches-within-their-pads
kind: issue
title: a listed cut end near a grazing crossing of the ball reads on two marched branches within their pads, a desync
status: closed
opened: 2026-12-21
priority: P1
cost: M
branch: sectcone/grazing-cut-end
closed: 2026-12-23
pr: 9784
---


Found by `sectcone/cone-cut-end-bound` (the cut-end bound item,
`the-cone-pair-rows-cut-end-bound-is-the-band-or-the-branchs-pad`) while
it measured listed cut ends against the march's ends on poses where the
region's sphere meets the section obliquely.

## Measured

The unit cone against the rod of `cone_pair_section`'s bite (radius
`0.4` about `(0, 1.3, 1)` along `x`), over the ball about `(0, 1.3, 1)` of
radius `0.8825`, just inside the sheet's farthest point from the centre
(`0.882893`, at `φ ≈ 0.928` and `2.214`): `pair_section` lists two arcs,
each cut at both ends, and `PairSection::carry` answers

```
Desync("a listed cut end lies on two of the march's branches")
```

at ε `1e-9` and `1e-12`, in both operand orders (local, this box, a
scratch probe beside `cone_pair_section.rs`). At `1e-6` the same pose's
march refuses typed first (`BranchOpenEnd`, `ssi_branch_open_end`
escalated at `−2.98e-6`; at radius `0.88` the same refusal reads
`−6.00e-6`, hosted run 50848978332). At radius `0.88` it is carried at
`1e-9` and `1e-12`, the ball meeting the arcs at a cosine of `0.16` to
`0.17`.

The carry reads which branch a cut end lies on by
`CarriedComponent::holds`, the point within the band padded by the
branch's pad (`PairSection::ended_by`,
`crates/geom-brep/src/pair_section.rs`; `CarriedComponent::witness`). On
this section's arcs the pad is `0.13` to `0.16` m (the bite cut open,
ball of radius `0.6`, at ε `1e-6` to `1e-12`), the widest of the tube's
boxes, its two end boxes among them. Near a grazing crossing the two arcs
leave and re-enter the ball close together, so the end of one lies within
the other's pad, and the reading that should either pick one branch or
escalate answers a desync, a fault, on a legal pose.

## The question

Read a cut end against its branch's end, where the march places that end
(on the ball's sphere within the band's zero, measured to `0.18·ε`), not
only against the tube's pads: or, where two branches hold a cut end, decide
it by the nearer branch end in band and escalate a tie, rather than
answer `Desync`. Whether the carry may lean on the march's placement of its
end, which the certificate does not prove, is the design point.

Reproduce: the bite over `ExtentBall::fixture(p(0.0, 1.3, 1.0), 0.8825)`
in `cone_pair_section.rs`, `built` then `carry(Some(SsiLane::marched()), band())`,
at `CAD_TOLERANCE_EPS=1e-9`.

## Built (2026-12-22, `sectcone/grazing-cut-end`)

**Read by the component's other points, not by the march's end.** The
carry reads the branch a listed cut component's cut ends end as the one
branch that holds both its cut ends and its witness, where it lists one
(`PairSection::ended_by`). Closeness argues it: every point of a
component lies within its branch's pad, in its tube's pieces
(`CarriedComponent::pad`), and each cut end and the witness is a point of
the component, so a branch that misses one is not the component's and
the component's holds all three. Near a grazing crossing a cut end lies
within the pads of the arcs on both sides of the stretch outside the
ball; the other cut end, or the witness, tells them apart. Where a
component's cut ends and its witness all lie on two branches the carry
refuses, naming both cut ends (`CarryRefusal::CutEndsOnTwoArcs`, recourse:
move so the boundary cuts clear of the graze). The march's own end is
read only after, as before, as the check that the chosen branch ends at
both cut ends within its pad: nothing certifies where the march places
its end, so this unit does not lean on it, and the design question
whether the carry may is left unasked: no pose here needs it.

**Measured** (local, this box; and hosted on main for comparison): the
row `cone_pair_section::a_cut_end_by_a_grazing_crossing_is_read_on_its_own_arc`
reads fifteen poses both orders at each ε (the item's radii `0.86`,
`0.88`, `0.8825`, `0.88279`, `0.88288`, `0.8829`; the bite moved twice; the
bite about `(0.15, 1.2, 1.1)`, an oblique rod, the narrow cone about each
loop and over the ball reaching its second, a tilted cone; a ball's bite,
read over the sphere's own ball, which the region does not cut). On main
`42a7c0d1837` every tied pose desyncs (hosted probes 51148534347 default,
51148537334 at 1e-6, 51148541383 at 1e-12) and every other pose reads as
here. A wider walk (balls `1e-2` to `1e-5` inside each local farthest point
of eleven poses, 160 to 176 cases an ε) read no desync at any ε; seven
cases at 1e-9 and 1e-12 trip the march's debug coverage first, on main
too (filed: `the-cone-pairs-debug-coverage-misses-a-cut-ends-cell-by-a-grazing-crossing`).
No pose of the walk or the row refuses `CutEndsOnTwoArcs`; the unit rows
`pair_section::ended_by_rows` pin it.

## Fix pass (2026-12-23, on the review of `798eb81467e`)

The witness is read on the chosen branch always, not only on a tie (a cut
component whose witness lies off its one candidate is a desync, as any
listed witness on no branch of its own is); the refusal's pads name the
arcs that hold all the component lists. The row's tie counts are read
with the carry's own `CarriedComponent::holds` (now public), and two
poses (radius `0.8822` about `(0, 1.3, 1)`, and `0.8513` about
`(0, 1.1, 1)`) carry a tie at both cut ends at ε `1e-6` too, so the row
pins which arc the witness reads at every ε. The review's Q1 (`distinct`
and the witness loop of an uncut component, where a short arc's middle
might read in a neighbour's end box) is filed as
`a-short-arc-between-two-grazing-crossings-may-read-its-witness-on-a-neighbours-end-box`.
