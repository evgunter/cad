---
id: a-broken-requirement-is-seen-only-on-its-own-row
kind: issue
title: a requirement that an edit breaks says so only on its own graph box: the badge reads "checks: clear", the picture is unmarked
status: closed
opened: 2026-12-23
priority: P1
cost: M
branch: ux/requirement-broken
closed: 2026-12-23
pr: 10094
---

## Finding

From an exploratory drive (`crates/viewer/examples/drive.rs`, 1280×800, main at `0561d22df`), and run a second time from a fresh start.

A box with a 2 mm wall and a requirement that the wall be at least
1.9 mm (it Holds). The person then selects `Shell 1` and thins the wall to
1 mm. The requirement is now Violated, and the screen says:

- `checks: clear` in the toolbar strip, and "no findings" in the Checks
  window;
- nothing in the viewport and nothing in the status strip.

The word **Violated** is on the requirement's own graph box and in its own
Properties. The box is outside the graph strip, which shows `Shell 1`, and
the Properties are the shell's. So the person who wrote the requirement to be
told is told that all is clear. A requirement that **cannot be decided**
(Refused) reads the same way.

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
click "clearance"
settle
click "Commit assertion"
settle
click "0 mm"
type "1.9"
key Enter
settle
click "Reads (Shell 1)"
settle
click "Shell 1"
settle
click "2 mm"
type "1"
key Enter
settle
nodes
```

`nodes` prints `Assertion 1 Ok — Clearance(… Answered(Violated(… distance:
0.0010…)))` while the strip reads `checks: clear`.

## Where it comes from

`checks_badge` (`crates/viewer/src/frame.rs`, near :2670) counts the
registry's findings, and an assertion's verdict is not one of them. The
verdict's tone is right where it is drawn (`crates/viewer/src/nodes.rs`,
near :749). Not verified: whether any other surface counts the assertions.

## The choice

Whether a broken requirement is a finding of the checks, or a badge of its
own beside `failed:`, and whether its two faces are marked in the viewport
without the requirement being selected. In either case `checks: clear` cannot
stand beside one.

**Decided (2026-12-23)**: it is counted where the checks are, and named as
what it is. The badge says it first (`checks: 1 requirement broken`), in the
tone that the verdict has on its own box, and one that could not be decided
is counted apart from one that is broken. The Checks window lists it first,
as a link to it. While it is broken, its two faces are marked in the picture
with what was asked and what was measured. A badge of its own was the other
choice: it would be a second place that has to be read before "clear" can be
believed.

## Why P1

It is what a requirement is for, and the part is made wrong with the screen
saying it is right.

## Closed (2026-12-23)

PR 10094. The `checks:` badge counts broken and undecided requirements first, the Checks window lists them with what was asked and found, and the picture marks the faces with a callout. One value (`nodes::Requirement`) answers all of them.
