---
id: a-torus-meridian-edges-own-circle-is-read-as-a-distance-that-is-zero-so-a-tubes-finish-spends-fifteen-seconds-on-it
kind: issue
title: Which of a torus meridian plane's two circles a crossing lies on is read as its distance from one of them, zero there, so a tube's finish over a box spends 15 of its 18 seconds proving nothing
status: open
opened: 2026-12-23
priority: P1
cost: M
refs: [delete-the-box-scalar-sweep-leaf-switch, an-indeterminate-torus-margin-builds-forms-of-a-thousand-terms-and-proves-nothing, the-ring-paths-arcloop-copies-the-co-surface-arms-edge-section]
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

**The question's own quantity.** The two circles lie on opposite sides of
the axis, so which one a point of both lies on is the side of the axis it
is on: `(y − o)·(c − o)/R`, at least `R − r` in size, 1.5 m here.

**Prototype (measured, not landed).** That side read instead: the solid
tube's finish takes 3.1 s against 17.9 s, the hollow one's 6.3 s against
34.9 s, with as many decisions logged. On the deletion, `tube_arc#v3`
takes 5.3 s a leaf against 55 s, and `hollow_tube_elbow#all5` 23.5 s
against 213 s (three at a time).
