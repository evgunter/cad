---
id: a-plane-at-an-angle-to-a-face-has-no-visible-way
kind: issue
title: a plane at an angle to a face is made only by removing the plane's mate and typing a spin over 1.5707963267948966 rad
status: open
opened: 2026-12-23
priority: P2
cost: M
design: true
---

## Finding

From an exploratory drive (`crates/viewer/examples/drive.rs`, 1280×800, main at `0561d22df`), and run a second time from a fresh start.

With a face picked, `Add` > `New plane` seats the plane flush on it, and
is well drawn. What it then offers is an offset, two slides and a spin about
the face's normal. A plane tilted from the face, or hinged about one of its
edges, is the usual next want and is not offered. What I tried:

1. the kind `axis`, with an edge: it lays the plane's **normal** along the
   edge, and the role cannot be changed;
2. the kind `direction`: it is offered, and then refused, "mate 1 is a
   direction, and a datum's mate reads its plane, its axis, its origin or its
   frame";
3. `remove` on the mate. Six free values appear, among them "spin about x =
   1.5707963267948966 rad" and "slide along y = -0.02 m", in a document
   written in mm. `60 deg` typed over the first works, and the plane no
   longer follows the face.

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
clickat 340 480
settle
click "Add"
click "New plane"
settle
click "remove"
settle
dump
click "1.5707963267948966 rad"
key A ctrl
type "60 deg"
key Enter
settle
```

## The choice

A tilt value on a plane seated on a face, with the edge to hinge about; and
whether `direction` stays in a datum's list when a datum cannot take one.
Separately, the values that `remove` leaves could be said in the document's
units and as degrees.

## Why P2

An angled cut is an ordinary part and it took five tries, but it was made
without help.
