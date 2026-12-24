---
id: a-failed-shell-leaves-its-thickness-without-the-keyboard
kind: issue
title: after Commit shell builds, its thickness has the keyboard; after it fails, nothing has, and the number typed next is lost
status: closed
opened: 2026-12-23
priority: P3
cost: E
refs: [a-box-with-rounded-bottom-edges-cannot-be-shelled-open]
branch: ux/small-ends
closed: 2026-12-23
pr: 10098
---

## Finding

From an exploratory drive (`crates/viewer/examples/drive.rs`, 1280×800, main at `0561d22df`), and run a second time from a fresh start.

`Commit shell` puts the keyboard in the new shell's thickness, so the next
thing typed is the wall. Where the shell fails at its default of 0.5 mm (a
block with every edge rounded, opened at the top), the keyboard is on nothing
(`focus` prints `None`) and `2`, Enter are lost. A fillet that fails does
keep it.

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
click "Select all edges"
click "Commit blend"
settle
type "4"
key Enter
settle
click "Reshape"
click "Shell tool…"
settle
vclick 0.5 0.38
settle
click "Commit shell"
settle
focus
```

Not traced in the source.

## Why P3

One click on the value gets there. It is met only when a shell fails.

## Closed (2026-12-23)

PR 10098. The size that a node is inserted at has the keyboard at once, whether or not the node built. A shell that built had none either.
