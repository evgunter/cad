---
id: the-assertion-tools-four-measures-say-nothing-of-themselves
kind: issue
title: the assertion tool offers clearance, gap, distance and solids with no word on what each measures or how they differ
status: closed
opened: 2026-12-23
priority: P3
cost: E
refs: [a-distance-or-gap-requirement-has-no-field-for-its-bound]
branch: ux/requirement-bound
closed: 2026-12-23
pr: 10088
---

## Finding

From an exploratory drive (`crates/viewer/examples/drive.rs`, 1280×800, main at `0561d22df`), and run a second time from a fresh start.

With two faces picked, `Assertion tool…` offers `clearance`, `gap`,
`distance` and `solids`, and hovering each says nothing. The first three all
sound like "how far apart", and they answer differently on one wall:
`clearance` measures it, `distance` reads 2 mm and `gap` reads −2 mm. `solids`
with faces picked is offered and then refused in kernel words ("Measure's
reference 1 reads an unnamed variable, which is a face, where it takes a
body").

The box (the script every step below starts from):

```
window 1280 800
settle
click "Add"
click "New profile"
settle
click "m"
click "mm"
settle
click "Add rectangle loop"
settle
click "width = "
type "60"
key Enter
settle
click "height = "
type "40"
key Enter
settle
click "Extrude"
type "30"
key Enter
settle
click "Zoom to fit"
settle
```

Then the steps of `a-distance-or-gap-requirement-has-no-field-for-its-bound`,
with `hover "gap"`, `settle`, `dump` before the choice.

The path verbs' hover (`sketch::verb_hover`) is the shape wanted: one
sentence each.

## Why P3

A person can try each one and read the result.

## Closed (2026-12-23)

PR 10088. Each measure says on hover what it is and what it is for, and one that cannot read what is picked is greyed, with the reason.
