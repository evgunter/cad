---
id: a-torus-meridian-edges-own-circle-is-read-as-a-distance-that-is-zero-so-a-tubes-finish-spends-fifteen-seconds-on-it
kind: issue
title: Which of a torus meridian plane's two circles a crossing lies on is read as its distance from one of them, zero there, so a tube's finish over a box spends 15 of its 18 seconds proving nothing
status: closed
opened: 2026-12-23
priority: P1
cost: M
refs: [delete-the-box-scalar-sweep-leaf-switch, an-indeterminate-torus-margin-builds-forms-of-a-thousand-terms-and-proves-nothing, the-ring-paths-arcloop-copies-the-co-surface-arms-edge-section]
closed: 2026-12-23
pr: 9953
---


Found by `boxfinish/a-tubes-end-run-over-a-box`, tracing where a tube's
finish spends its time over a box.

**What reads.** A torus's region walk crosses its parallel leg with the
plane of a meridian edge. The plane meets the torus in two circles, and
`on_surface::Section::of_its_own` asks which one the crossing lies on as
`‖y − c‖ − r` against the edge's own circle: zero where it does.

**Measured** (`tube_along_arc`, R 2, r 0.5, the tube's radius ± ε/16,
`Sym<Interval>`, dev build): the margin reads `±1.4e-8` to `±1.6e-8`,
undecided, and the symbolic tier climbs on it 2.2 to 7.5 s a decision,
four distinct ones, to no answer. That is 14.7 of the finish's 17.9 s
(27.8 of 34.9 on the hollow tube's wall). The path is then set aside and
another answers, so nothing is on the node's log. By stack samples the
climb is the normal form's products, exact divisions and
greatest-common-divisor reductions over big integers.

## Closed (2026-12-23)

The two circles lie on opposite sides of the axis, so which one a point of
both the surface and the plane lies on is the side of the axis it is on:
`(y − o)·(c − o)/R`, at least `R − r` in size, which a ring torus is
minted with past the band (`geom_brep::curve_pair::on_surface`,
the form a spiric oval already had; since PR 10052 `Section::Circle` reads
how much nearer the point is to the edge than to its mirror, twice that
margin at least). The crossing is
a point of a leg on the surface, at its root on the edge's plane, so it is
on one of the two before the side is asked. A Villarceau circle, a
parallel and a spindle sheet's meridian keep the distance from their own
circle: a spindle's two meridians meet on its axis.

On the merge with the deletion `tube_arc#v3` takes 5.5 s a leaf against 55
with the distance read, and `hollow_tube_elbow#all5` 22.8 s against 213.
