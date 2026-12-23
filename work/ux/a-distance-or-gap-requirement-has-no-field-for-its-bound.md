---
id: a-distance-or-gap-requirement-has-no-field-for-its-bound
kind: issue
title: a distance or gap requirement is made at 0 mm and shows no field for its bound, so it can only ever be compared with nothing
status: closed
opened: 2026-12-23
priority: P1
cost: M
refs: [a-clearance-claim-and-a-zero-gap-value-say-one-thing-two-ways]
branch: ux/requirement-bound
closed: 2026-12-23
pr: 10088
---

## Finding

From an exploratory drive (`crates/viewer/examples/drive.rs`, 1280×800, main at `0561d22df`), and run a second time from a fresh start.

`Require` > `Assertion tool…`, two faces of a wall picked, `distance`,
`Commit assertion`. The requirement reads "Holds 2 mm >= 0 mm", and its
Properties hold only the choice `at least` / `at most` / `exactly`. There is
no value to type: not in the tool, not in Properties, and not under
Variables. `gap` is the same, and as the wall is material it reads "Violated
-2 mm >= 0 mm" the moment it is made. `clearance` does show its bound.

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

Then:

```
click "Reshape"
click "Blend tool…"
clickat 151 444
clickat 578 588
clickat 684 427
drag 420 700 760 700 middle
settle
clickat 436 610
click "Commit blend"
settle
type "4"
key Enter
settle
click "Reshape"
click "Shell tool…"
settle
vclick 0.5 0.33
settle
click "Commit shell"
settle
click "0.5 mm"
type "2"
key Enter
settle
click "Require"
click "Assertion tool…"
settle
clickat 550 390
settle
drag 420 700 780 700 middle
settle
clickat 285 520
settle
click "distance"
settle
click "Commit assertion"
settle
```

## Where it comes from

`AssertedClaim::Value` against `AssertedClaim::Clearance`.
`crates/viewer/src/combine.rs` (`Asserts::claim`'s doc) says the bound "is
then a slot row of the assertion". In `crates/editor-core/src/node.rs`
(near :2285, the `node_rows` arms) a clearance's bounds are slots, and a
`Claim::Value`'s value and bound are not: they are payload, because a slot's
address fixes its dimension and this one takes its value's. Properties draws
slots. Not verified: that no other pane draws the payload.

## Why P1

Two of the tool's four choices make a requirement that a person cannot use.
Not P0, because `clearance` can state a wall's least thickness; `exactly`
and `at most` over a distance have no other way.

## Closed (2026-12-23)

PR 10088. Every requirement has its bound on its own row, typed as any value is: a unit, an expression, a variable, a drag, an undo. The bound is a slot (`SlotId::Bound`).
