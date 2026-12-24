---
id: the-re-pick-tool-does-not-show-what-is-picked
kind: issue
title: the re-pick tool for a fillet's edges starts empty, lights only the last edge it has taken, and has no Select all edges
status: closed
opened: 2026-12-23
priority: P2
cost: M
branch: ux/small-ends
closed: 2026-12-23
pr: 10098
---

## Finding

From an exploratory drive (`crates/viewer/examples/drive.rs`, 1280×800, main at `0561d22df`), and run a second time from a fresh start.

On a committed fillet, `Reads (…)` > `Re-pick tool…` is how its edges
are changed. Beside the blend tool, which it stands in for:

- it starts empty and does not say what the fillet reads now, so adding one
  edge to eleven means picking all twelve;
- the edges picked are counted, and only the last is lit, where the blend
  tool lights them all, so a missed or a wrong one is not seen;
- there is no `Select all edges`;
- after `Commit re-pick` the selection is an edge of the body below, not the
  fillet.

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
click "Commit blend"
settle
click "Reads (Extrude 1)"
settle
dump
click "Re-pick tool…"
clickat 151 444
clickat 578 588
settle
dump
picture repick.png
```

The source was not traced.

## Why P2

Changing which edges are round is a common second thought. Deleting the
fillet and making it again is a way round.

## Closed (2026-12-23)

PR 10098. The re-pick tool opens on what its slot reads, all of it lit, with `Select all edges` and `Clear picks`, and the node is selected after the commit.
