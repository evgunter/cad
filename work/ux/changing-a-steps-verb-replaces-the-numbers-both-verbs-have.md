---
id: changing-a-steps-verb-replaces-the-numbers-both-verbs-have
kind: issue
title: changing a step's verb replaces the numbers both verbs share: a 5 mm circle becomes a 1.3 mm split circle
status: closed
opened: 2026-12-23
priority: P2
cost: M
branch: ux/path-steps
closed: 2026-12-23
pr: 10080
---

## Finding

From an exploratory drive (`crates/viewer/examples/drive.rs`, 1280×800, main at `0561d22df`), and run a second time from a fresh start.

A `circle` row with radius 5 mm, its verb changed to `split circle`: the
radius reads 1.3 mm. Nothing says that it changed. The loft's refusal is what
sends a person there ("write Profile 2 as a split circle of 4 arcs"), so it
is met by following the advice, with a radius just typed.

```
window 1280 800
settle
click "Add"
click "New profile"
settle
click "m"
click "mm"
settle
click "Add circle loop"
settle
click "radius = "
type "5"
key Enter
settle
dump
click "circle"
click "split circle"
settle
dump
```

The same for a side: `line to` (0, 15) mm, changed to `continue straight to`
because the junction's refusal asks for it, becomes (13, 15) mm.

## Where it comes from

A verb picked on a row is `placed_step` (`crates/viewer/src/sketch.rs`, near
:3264), a fresh step placed by what is drawn around it. `replaced`, beside
it, keeps "every other number as it was written" where a step's **form**
changes; a verb change does not go through it. Read, not stepped through.

Wanted: a centre, a radius or an end point that both verbs have stays as it
was written, a variable among them.

## Why P2

A typed size changes without a word, but the new one is in the row the
person is looking at.

## Closed (2026-12-23)

PR 10080. A changed verb, arc form or target form keeps every number, end and turn that both have. `Shared` in `crates/viewer/src/sketch.rs` is the one home of what two verbs share.
