---
id: a-wall-exactly-at-its-required-clearance-refuses-by-budget
kind: issue
title: a clearance of at least 2 mm on a wall of exactly 2 mm refuses after 65536 cell pairs, where 1.9 mm holds
status: open
opened: 2026-12-23
priority: P1
cost: M
---

## Finding

From an exploratory drive (`crates/viewer/examples/drive.rs`, 1280×800, main at `0561d22df`), and run a second time from a fresh start.

A box shelled to 2 mm, and a requirement that its wall be at least 2 mm:
the inner and the outer face of one wall picked, `clearance`, bound `2`.
The row reads **Refused**:

> the query examined 65536 cell pairs, its budget, with pairs still
> undecided, the first of them of face FaceKey(12v3) of body 0 of Shell 1
> and face FaceKey(3v1) of body 0 of Shell 1

With the bound at 1.5 or 1.9 mm it Holds, and at 3 mm it is Violated ("a
violating pair 2 mm apart"). The two faces are parallel planes, so the
distance is known in closed form.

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
click "clearance"
settle
click "Commit assertion"
settle
click "0 mm"
type "2"
key Enter
settle
```

## Where it comes from

The sentence is `crates/topo/src/clearance.rs` (near :1671, the
`CellBudget::Pairs` arm). Not verified: that the walk subdivides because
every cell pair along the two planes stands exactly at the bound, so that
none is ever separated from it.

Neighbours: `an-upper-bound-at-the-boxs-true-maximum-refuses-with-a-false-message`
is the same tie for an upper bound, `engine-refusals-give-no-recourse-and-name-raw-node-ids`
holds this sentence's missing recourse, and
`a-refusal-names-faces-by-slot-keys-at-one-door-and-withholds-them-at-another`
its `FaceKey(12v3)`.

## Why P1

A wall of 2 mm that must be at least 2 mm is the first requirement a person
writes, because the bound and the size are the same number. The answer reads
as if the wall could not be measured.
