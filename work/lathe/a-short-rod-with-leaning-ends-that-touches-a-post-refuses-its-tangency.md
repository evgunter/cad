---
id: a-short-rod-with-leaning-ends-that-touches-a-post-refuses-its-tangency
kind: issue
title: A short rod whose ends lean, touching a post along a ruling, refuses all four ways at some poses
status: open
opened: 2026-12-28
priority: P2
cost: M
---

Found by the review of PR 10976 (`lathe/review-d`, probe `touching_rods` in
`review-d/probes/f/review_d_bodies.rs`): rods along one axis that touch along a
ruling, the second 0.8 long and ending between the first's ends, each a disc
extruded along a lean, so that its section is an ellipse and its ends lean. Of the
second's that touch from outside, 11 in 59 refuse, and 7 from inside, all of them
in all four ways, `TangencyUnsupported`. The section lists the touch rightly.

Each is `Uncertified::RunStraddles`, seen at the glue door
(`crates/topo/src/boolean/mod.rs`, `TangentVerdict::NotCertifiable`): the table
levers the touch's second order at how far both faces run off the ruling, reads that
as an enclosure, and its two ends decide apart
(`crates/topo/src/contact_verify.rs`, `table_extent`; `crates/topo/README.md`,
tier 3′). The door and the reading are older than walls of this kind.

One pose, ε 1e-9. Each rod is the disc of radius `r` about `o` in the plane of `x`
and `y`, extruded by `v`. The sections' ratios are 1.01 and 1.2:

```text
first   r 0.5995979403964724
        o (-1.576486358651963, -0.153294759013614, 0.8710199608817375)
        x (0.3231292829625968, -0.9459416053574065, 0.027963292830613367)
        y (-0.15126293871551022, -0.08079413617566983, -0.9851861909967958)
        v (3.0210416262579374, 0.9856936226658383, -1.0199514214545402)
second  r 0.8799884190969538
        o (0.057089704861920665, -1.173551907902198, 0.5721120262684926)
        x (-0.11051271766415591, -0.9530134639147082, -0.2820501317705267)
        y (-0.7886265386232626, 0.2567952143140459, -0.5586809469495938)
        v (0.7241552411674261, 0.23627453419863273, -0.24448625969359933)
```

**What sets such a pose apart is not known.** Of rods of ratios 1 and 1.2, radii 1
and 0.5, along `z`, touching from outside, all 294 with a second 0.8 or 2 long
combine, at seven turns of the lean and seven placings of the two seams. Upright
round posts, whose ends are square, refuse none of 13.

**Beside it: an end that is nearly square.** A second of ratio 1.000001 to 1.001,
0.8 long, refuses at some turns, where the end's edge leaves the ruling nearly
square to it: `Escalated` on `SectorSideCurved` or `SectorOrder2`, and
`TangencyUnsupported` once, from another arm than the one above. 8 long, past the
first's ends, all combine.

`a-touch-on-a-slender-wall-knows-its-run-to-the-ratio-of-its-axes` is the same
refusal from another width: there the enclosure is as wide as the wall is slender.

**Done when** the pose above combines in all four ways, against its volumes.
