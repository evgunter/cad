---
id: one-pose-builds-in-one-order-and-refuses-in-the-other
kind: issue
title: One pose builds in one operand order and refuses in the other: a tool as long as its plate, leaning 0.05 eps per unit
status: open
opened: 2026-12-05
priority: P2
cost: M
---

Filed by the review of PR 8330 on 2026-12-05 (the reviewer's figures, not repeated by this lane), written up by the lane building `one-record-per-set-of-faces-is-built` (stage 1).

## The body

A plate x in [-10, 10] and a tool of the same length resting on it, the tool's bottom leaning 0.05 eps per unit. The reviewer's battery, `walled_and_family_battery.rs.txt` on `origin/oneround/one-record-review-rows` under `review/PR-8330/rows/`, holds the family: a long tool leaning on a short plate, and both long.

- Head (PR 8330): tool ∪ plate builds, volume 32. plate ∪ tool refuses `Escalated { Coincidence(Sectors) }`.
- Base (`877b48a052`): both orders refuse.

## The defect

The rule keeps the first record in written order that holds, so the two orders keep different records. Here the plate's in one order and the tool's in the other, with 0.05 eps per unit over 20 units between them. A later stage reads the faces moved onto the kept record and decides differently on the two: one order builds and the other escalates. A Boolean's success should not depend on its operand order where both orders' kept records hold.

## Owed

Find which stage escalates in plate ∪ tool, and why that reading differs from tool ∪ plate's on the same pose. Then either make it read alike under both kept records, or refuse in both orders.
