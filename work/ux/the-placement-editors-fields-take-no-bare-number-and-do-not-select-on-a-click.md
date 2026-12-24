---
id: the-placement-editors-fields-take-no-bare-number-and-do-not-select-on-a-click
kind: issue
title: in the placement editor "6" typed over "8 mm" is refused as a count, and a click does not select the old text, where every other number field takes both
status: closed
opened: 2026-12-23
priority: P2
cost: M
branch: ux/mate-sense
closed: 2026-12-23
pr: 10093
---

## Finding

Driven at 1280×800 on main `42c927aa7` (exploratory drive 3, things made of several bodies), from a fresh start each time.

A distance on a profile or an extrude is changed by a click and `6`: the
click selects the old text, and the number is read in the field's unit. The
slide, spin and offset fields of the placement editor look the same and do
neither:

- **A click puts the caret inside the text.** On `8 mm`, a click then `6`
  makes `8 m6m`, and Enter says, on the top strip, "Place: the expression
  did not parse: parse: byte 2: "m6m" is not a unit symbol, and an
  identifier directly af…", cut off.
- **A bare number is refused.** With the text selected first, `6` and Enter
  say "Place: the slide along y is a length, and the text is a count". What
  was typed is gone, the field shows `8 mm` again, and the words do not say
  to write `6 mm`.
- **An empty freedom reads `0`, with no unit**, so the field itself shows a
  bare number as the thing to write.
- **The reason is on the strip at the top.** The viewer README says of a
  value field: "Text that is refused stays in the field, with the reason
  under it". Here neither holds.

With a pin mated by its axis into a hole, slid by 8 mm:

```text
click "the copy of Extrude 3"
settle
click "edit placement"
settle
click "8 mm" 0
settle
key A ctrl                       # leave out for the first case
type "6"
key Enter
settle
dump
```

The same with `0` in any slide of a copy just added.

## Where it comes from

`typed_at` (`crates/viewer/src/placement.rs`) reads the text by the one
parse and takes no unit from the field, except for a lone `0`. The field is
`formula_field` over `buffered_field` (`crates/viewer/src/pane/create.rs`),
a plain text field;
the slot fields select on entry (`select_all` in
`crates/viewer/src/widgets.rs`) and read a bare number in the unit they
show (`crates/viewer/README.md`, on typed values).

## What would close it

The placement editor's values use the fields the rest of the pane uses,
with a refusal under the field.

## Band

P2: it is met at the first number typed in every assembly, and the unit is
soon guessed.

## Closed (2026-12-23)

PR 10093. The editor's slides, spins and offsets are the field that every value has. Refused text stays in its own field, with its reason, until that field takes a value, Escape, or its row goes.
