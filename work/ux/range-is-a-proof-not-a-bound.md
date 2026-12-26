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

## Read 2026-12-26 (nothing run)

The units half: `crates/viewer/src/session/range.rs` now writes every number,
the `Stalled` trace's width included, through `props::shown_text` in the
field's own unit, so a field in mm reads "proven 1 mm…3 mm" (a test there
pins it). The words are otherwise as quoted: "checked to", "not decided
past", and the "halvings past a width of … decided nothing" trace is still
in the line and not behind a `?`.

Does the document have anywhere to hold an author's range? Something near it:
`Distribution::Band` (`crates/editor-core/src/distribution.rs`), "worst-case
limits with no shape claim", `[lo, hi]` that "bounds the parameter", which a
free continuous variable can carry (`FreeVar::with_distribution`). It is the
tolerance analysis's annotation, and whether a drag's limits are the same
thing is for the design question to weigh. A count can carry none.
