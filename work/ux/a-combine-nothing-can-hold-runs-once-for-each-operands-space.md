---
id: a-combine-nothing-can-hold-runs-once-for-each-operands-space
kind: issue
title: a combine whose operands are all held where they are stages the whole run once for each operand's space, so four held copies on the die take 0.2 to 0.3 s to answer
status: closed
opened: 2026-12-23
priority: P2
branch: ux/combine-offers
cost: M
closed: 2026-12-24
pr: 10272
---

## Finding

`DocSession::bringing_together` (`crates/viewer/src/session.rs`) stages a combine's whole run in the first operand's space, and where that leaves something owed, again in the space of each of the other operands until one lands. Where every operand is held where it is, none lands, and the run is staged once per space before the panel says what is in the way.

Measured by `review_named_press::what_an_offer_costs` (ignored; it adds held copies of loose boxes to each corpus document), the first ask, in the gate's test build:

| document | 2 operands held | 4 operands held |
|---|---|---|
| `die` | 35 ms | 218 ms |
| `die_composed_tour` | 46 ms | 283 ms |
| `kitchen_sink` | 7 ms | 64 ms |

The answer is kept until the document, the picks or which operands are drawn away from the model changes, so the wait is one stalled frame at the pick, not one per frame.

What it costs a person: a stall at the fourth pick of a union of copies that mates hold. Two operands, the usual case, stay under 50 ms.

## Ways to answer it

Not weighed. An operand held by its own mate, or read by the product, holds in every space but its own, and that can be read off the document without staging: a space that would move such an operand can be passed over before its run.

## Closed (2026-12-24)

PR 10272. A space that would move a held operand is passed over before its run, so a union of four held copies answers in a third of the time or less.
