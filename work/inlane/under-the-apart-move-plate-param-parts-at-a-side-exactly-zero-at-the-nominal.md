---
id: under-the-apart-move-plate-param-parts-at-a-side-exactly-zero-at-the-nominal
kind: issue
title: Under the apart move, plate_param parts at an enters_material whose margin is exactly zero at the nominal
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P3
cost: M
refs: [under-the-guided-lift-plate-params-apart-move-parts-at-a-point-exactly-on-its-loop]
---

Measured by `revalue_corpus::revalue_plate_param_apart_to_its_parting`
once PR 9850 took a point's rays off the record. The two builds take
4,415 decisions in step, at every ε row. The last is an
`enters_material` reading exactly `0.0` at `p0` and `-1.387e-7` at `p1`
(default ε); `p0` then reads its tie by the second order
(`tangent_sector_order2_arm`) and `p1` does not.

Not traced: which vertex and bound the zero is read at. An authored tie
that a move of every length breaks is a real turn, and then the row
stays as it is and `revalue_plate_param` stays in step. (BOXFINISH
solid-rays lane, 2026-12-23)

## Closed (2026-12-24, tracker clean-up): merged into `under-the-apart-move-heat-sink-fins-parts-at-a-point-exactly-on-a-plane`

The same question about the same instrument: whether a margin that is exactly zero at the nominal is an authored tie or a decision that should not reach a sign.

**2026-12-24:** the instrument counts a question's steps apart from the record, so the row reads 3,960 decisions in step where it read 4,415. The parting is the same.
