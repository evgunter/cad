---
id: range-is-a-proof-not-a-bound
kind: issue
title: range? runs a proof and reads back 'proven 1.002e-8 m…0.006 m … 4 halvings past a width of 1.431e-9 m decided nothing'; a variable cannot be given a range to drag in
status: open
opened: 2026-12-13
priority: P2
cost: M
design: true
---


## Finding

Driven (exploratory drive 2), a 10 mm × 3 mm box:

```text
click "range?"                 # under the extrude's distance
settle                         # (a few frames: it reads "proving…", "stop")
```

The rows under `distance` become

```
distance: proven 1.002e-8 m…0.006 m
checked to 0 m…0.006 m
below: not decided past 1.002e-8 m: 4 halvings past a width of 1.431e-9 m decided nothing; more time will not help
```

(`crates/viewer/src/session/range.rs:418`). The button runs a proof of
the interval over which the part still builds, looking only at twice
the current value; the result is in metres and scientific notation,
and its third line is the prover's own trace. A person reading
`range?` beside a number expects to give it a range: a minimum and a
maximum to drag between, the brief of "a variable with a range". There
is no such thing: a named variable (`name…` → `depth`) shows `depth =
0.003 length m` and `range?`, and dragging it is unbounded
(`dragging-a-value-moves-it-in-fixed-steps`).

## Design question

Whether a variable carries an author's range (bounds that a drag and a
slider keep to, and which the proof then checks), and what the proof's
button is called and says: "builds from 0 to 6 mm (checked up to
6 mm)" in the author's unit, with the "not decided" trace behind a
`?`. Every value row already carries `range?`
(`the-properties-pane-buries-the-selection`).
