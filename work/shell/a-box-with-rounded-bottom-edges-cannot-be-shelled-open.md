---
id: a-box-with-rounded-bottom-edges-cannot-be-shelled-open
kind: issue
title: a box with its edges rounded, bottom edges among them, cannot be shelled open at the top: three refusals by which edges are round, one of them "a kernel defect"
status: closed
opened: 2026-12-23
priority: P0
cost: H
refs: [an-offset-wall-against-a-crossing-cylinder-refuses-as-a-vertex-disagreement, opening-a-wall-tangent-to-a-fillet-cylinder-refuses-at-the-axial-azimuth]
branch: shell/rounded-box
closed: 2026-12-24
pr: 10256
---

## Finding

From an exploratory drive (`crates/viewer/examples/drive.rs`, 1280×800, main at `0561d22df`), and run a second time from a fresh start.

The part is a 60 × 40 × 30 mm block with its edges rounded at 4 mm, then
shelled with the top face open. It is the first hollow box a person tries.
Which edges are round decides which refusal comes:

| edges rounded at 4 mm | shell, top open |
|---|---|
| the four vertical ones | builds at 2 mm |
| all twelve (`Select all edges`) | "the rim could not be lifted back onto a designated open face: the offset flat face meets a cylindrical neighbour along a curve the kernel cannot state: the moved surface only touches the neighbour there. There is no way through yet" |
| vertical and bottom (the eight, top left sharp) | "a face could not be offset inward: the moved faces could not be put onto their offset surface: edge 37v1's description does not certify: the witness-midpoint residual at sample 4 definitely exceeds the tolerance band (the cache does not represent the description, D4 ¶2). There is no way through: this is a kernel defect; report it" |
| two bottom edges that meet, no others | "a face could not be offset inward: the offset cylindrical face meets a cylindrical neighbour along a curve the kernel cannot state: two branches of the section lie equally near the edge. There is no way through yet" |

The first is refused at 0.5 mm (the tool's default) and at 2 mm. The same
twelve-edge block shelled with **no** face open builds, so the offset
itself is there for that body.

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

All twelve edges:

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
```

The eight, with the top left sharp:

```
click "Reshape"
click "Blend tool…"
clickat 151 444
clickat 578 588
clickat 684 427
clickat 366 618
clickat 612 612
drag 420 700 760 700 middle
settle
clickat 436 610
clickat 322 604
clickat 555 655
settle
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
```

**The way through, which no message mentions:** shell the sharp box (or one
with only its vertical edges round) first, and round the outside after. The
vertical edges at 6 mm, or the bottom rim at 1.5 mm under 4 mm corners, then
build. The person has to guess it and undo the rounding to try it.

## Where it comes from

`crates/topo/src/shell.rs` (the rim lift's sentence, near :783),
`crates/topo/src/offset_derive.rs` (near :110, "only touches the neighbour
there"), `crates/topo/src/replace_face.rs` (near :1367, "could not be put
onto their offset surface"). Found by searching for the sentences.

## What each refusal is

Measured through `fillet_edges` and `shell_open`, at 0.5 mm and 2 mm walls.
Four causes, none shared, and three of them refuse the closed shell too.

| edges rounded | cause |
|---|---|
| two bottom edges that meet, or all four | **the tie**: the section value lists each bisector ellipse as two arcs between its nodes, and `offset_derive::listed` dropped the spans, so one ellipse tied with itself. The other ellipse is far off. Behind it, **the corner on the floor**: the floor and both rounds share one normal there, so no surface cuts an edge of the corner (`replace_face::solve_corners`) |
| vertical and bottom, and two bottom edges that meet | **the stale witness**: `37v1` is the line where the front wall touches a vertical round. Its top end moves down by `t`, and `replace_face::read_ends` left the tangent description's witness at the old middle, `t/2` away |
| one edge alone, of any direction | **the touching wall**: the solid is axial about the one round, and `offset_axial::solve_corner` metered where the wall cuts the round's circle, which it only touches |
| all twelve | **the opened face is tangent to its neighbours**: the closed cavity builds, and the lift moves its flat back to the top, which the offset rounds never reach. Opening a side of a box with its vertical edges round is the same |

The first three build
(`crates/sweep/tests/shell_rounded_box.rs`, each volume to its closed form).

## What is left

The opened face that is tangent to a neighbour. The cavity's rounds have
radius `r - t` and top out `t` short of the face, so extending them, which
is what the lift does, never meets it. This is
`a-wall-does-not-end-square-at-an-opening` (PR 10226), and the same case as
`opening-a-wall-tangent-to-a-fillet-cylinder-refuses-at-the-axial-azimuth`.

At `Interval` the closed shell refuses `offset_corner_on_surface` for every
selection in which two rounds meet in a mitre: two, three or four bottom
edges, or a vertical edge with one bottom edge that it meets
(`offset-corner-on-surface-escalates-at-interval-on-an-arc-necked-extrude`).
One edge alone, and the vertical and bottom edges together, shell there.

A wall as thick as the round, or thicker, refuses with "use a wall thinner
than the face's radius", and one just under it builds. A wall that uses up
the flat beside the round refuses without that advice
(`a-closed-shell-whose-round-vanishes-beside-a-crease-does-not-say-what-to-change`).

## Why P0

A normal verb refused on normal geometry: a rounded box, hollowed and open
at the top. The refusals leave the person nothing to change, and one says it
is a kernel defect.

## Closed

2026-12-24, by PR 10256. The opening beside a tangent round goes on in the
two rows named under *What is left*, which one lane holds.
