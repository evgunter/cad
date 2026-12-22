---
id: a-cut-end-near-a-grazing-crossing-lies-on-two-branches-within-their-pads
kind: issue
title: a listed cut end near a grazing crossing of the ball reads on two marched branches within their pads, a desync
status: dispatched
opened: 2026-12-21
priority: P1
cost: M
branch: sectcone/grazing-cut-end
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
