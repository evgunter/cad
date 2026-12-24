---
id: a-box-with-rounded-bottom-edges-cannot-be-shelled-open
kind: issue
title: a box with its edges rounded, bottom edges among them, cannot be shelled open at the top: three refusals by which edges are round, one of them "a kernel defect"
status: dispatched
opened: 2026-12-23
priority: P0
cost: H
refs: [an-offset-wall-against-a-crossing-cylinder-refuses-as-a-vertex-disagreement]
branch: shell/rounded-box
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
onto their offset surface"). Found by searching for the sentences. **Not
verified:** which edge `37v1` is, and whether the eight-edge refusal shares
a cause with the two-edge one.

## Why P0

A normal verb refused on normal geometry: a rounded box, hollowed and open
at the top. The refusals leave the person nothing to change, and one says it
is a kernel defect.
