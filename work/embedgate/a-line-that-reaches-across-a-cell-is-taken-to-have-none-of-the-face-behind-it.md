---
id: a-line-that-reaches-across-a-cell-is-taken-to-have-none-of-the-face-behind-it
kind: issue
title: A line whose enclosure reaches across a cell is taken to have none of the face behind it, so a pair that crosses there is certified
status: open
opened: 2026-12-28
priority: P1
cost: H
branch: embedgate/a-line-in-the-cell-answers-for-its-far-side
---

## Finding

`Behind` (`crates/topo/src/injective/joint.rs`) is the proof that none of a
face lies behind one of its lines in a cell. `Behind::of` grants it where every
line that faces this one lies past it, and also where the line *cuts nothing
off the cell*: its far bound is past the cell's side. The second ground proves
nothing. At the values of the line that are inside the cell, some of the cell
is behind it, and another part of the face may be there, past a facing line
whose enclosure overlaps this one's.

`present_chart` relies on it twice:

- **The clip.** The line is made a side of the rectangle, and all of the face
  in the cell is then on that side of the shared edge.
- **The run-on.** `Cover::past_corner` covers the side of another clip out to
  this line's far bound, "where what is cut off is `line`'s to answer for".
  That clip then cuts off a part of the face.

## Measured

On main 405b44efc9d, ε 1e-9.

- **A pair that crosses is certified** (`first_order`, one pair of cells). A
  cylinder's face has two arms with a gap of 6e-5 between them. The first arm's
  end is a ruling enclosed ±1e-3, and the second arm's near ruling ±2e-3. A flat
  face shares the first arm's end and cuts back through the second arm, all the
  way up the cell. The answer is `Certified`. The same pair over the first arm
  alone is parted, rightly.
- **A part of the face is left out**, on the same face in the cell across the
  first arm's foot, as wide as the enclosure lets it be: with the ruling enclosed
  ±0.02, the second arm below the foot is dropped over 0.018 of the cell's width.
  So it is on either axis, and mirrored.
- **Found by the fuzz row**
  `every_point_of_many_faces_is_in_what_presents_its_cell` at
  `CAD_FUZZ_SEED=0xe513d102c7bc1d51`: 1 wrong in 192,040 readings, a strip
  3.0e-8 by 4.58e-3 left out.

The two hand-made findings are the same on main before PR 9588 (b8e0a5103c5): that
PR gave the reading its name and did not bring the fault in.

## How far it reaches

The part lost, or put on the wrong side, lies inside the enclosure of one line.
At `f64` that is a rounding. Over a box (`Interval`), where a line moves with a
parameter, it is as wide as the line moves. It takes a gap in the face narrower
than that.

It is the readings of cylinders, cones, spheres, tori and spline faces.
A plane face is read by `present_plane`, which does not use this.

**No body is known that certifies a crossing by it**, and the argument below says
why a finished one should not. One that does, over a box or at `f64`, would have
made this a P0.

### Why a whole body should not pass (an argument, not a proof)

Say a curved face C and a face Q cross, and that the pair is certified by this.

- The line that they cross along does not stop inside both faces. Each of its ends
  is on an edge of one of them, or at a vertex that the two share.
- **On an edge:** the third face at that edge meets the other of the two there, away
  from anything that it shares with it. That pair is asked too, and refuses.
- **At a shared vertex:** the fault needs C and Q to share an edge along a coordinate
  line of C, and the crossing to be beside it. On a cylinder a plane that holds one
  ruling meets it again in a parallel ruling, which reaches no vertex of the first.

It rests on the third face's pair being read rightly at that end, which was not
shown for every kind of face. What it leaves open is a pair that is asked without its
neighbours. The three doors that ask of less than a whole new body were read:

- **The draft** (`draft::faces_stand_apart`) asks each changed face against each
  curved face alone. `Plan::changed` holds both faces of every edge with a moved
  end, so the third face is changed too and is asked, or the edge has not moved and
  crossed C in the operand already.
- **The shell's cavity** (`shell::cavity_embedded`) asks all faces of a solid at once.
- **The gate's finish** does too, and carries only pairs that the operand was asked.

## Fix

- `Behind` is granted only where no value of the line is inside the cell, or where
  every line that faces it lies past it.
- `Cover::past_corner` takes that proof as its argument, so no side is run on to a
  line without it.
- A line without it may still bound the rectangle where it cuts nothing off the cell
  (`CutsNothing`) and nothing that the pair shares is on it. Else the cell is `Local`,
  and is split.
