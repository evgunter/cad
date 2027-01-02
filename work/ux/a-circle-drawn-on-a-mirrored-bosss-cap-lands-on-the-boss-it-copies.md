---
id: a-circle-drawn-on-a-mirrored-bosss-cap-lands-on-the-boss-it-copies
kind: issue
title: a circle drawn on the cap of a boss mirrored across a datum stands on the boss it was mirrored from, so the hole is cut into the wrong boss with no word
status: open
opened: 2027-01-01
priority: P1
cost: M
---


Found by the daily UX drive of 2027-01-01 (a drawer pull: a 4 mm radius bar swept along a U path, 15 mm legs and a 60 mm span joined by two 10 mm bends; a 6 mm radius boss 5 mm tall on one leg's end, mirrored across a datum at the handle's middle and united with the bar; a 1.6 mm radius hole 10 mm deep in each boss), driven at 1400 × 900 with `crates/viewer/examples/drive.rs` on main `c7662963ec` (its viewer code is unchanged since `1d75033cb6`, the build driven).

## Finding

The first boss is a circle drawn on the bar's start cap and extruded
5 mm (Extrude 1). **Combine › Mirror tool…** copies it across Datum 1, a
plane through the handle's middle, square to the span, so the copy
stands on the other leg's end; both bosses are then united with the bar
(Union 2). A hole in the first boss is drawn on its cap and cut
(Subtract 1). All of that is right.

The second hole goes wrong. Clicking the copy's cap and pressing
**Add › New profile on a face…** names the right face:

> on the end cap of Extrude 1, joined at Union 2 from Union, joined at
> Union from Mirror 1, on Subtract 1

**Add circle loop** (radius set to 1.6 mm), **Extrude** `-10 mm` and a
subtraction then give:

- **Profile 4's circle drawn on the first boss's cap**, over the first
  hole, and no hole in the copy (pictured from two sides).
- **No word of it**: the subtraction commits, and the toolbar goes from
  **3 cautions** to **13 cautions**, all worded as coincidences, none as
  a cut that missed its face.

So a person who drew both holes sees one, and a part with an unthreaded
boss reads as finished.

On a plain block the same steps land right: a 10 mm cube mirrored across
its own top face, then a circle drawn on the copy's top cap, stands on
the copy's cap 20 mm up. What differs on the handle is that the copy's
cap lies in **the same plane** as the original's (the mirror plane is
square to both caps). A likely cause, not checked: the profile takes its
frame from the face's carrier (`face_frame`,
`crates/editor-core/src/names/interrogate.rs:265`, "the named face's
carrier frame"), the two caps' carriers are one plane with the
original's origin, and the first loop stands at that origin
(`new_loop`, `crates/viewer/src/pane/profile.rs:1325`).

Sibling: `a-first-loop-on-a-face-lands-on-the-faces-corner` (P2), where
the first loop lands at the frame's origin on the same face. Here it
lands on another face, with material cut there, which is why this row
is P1. A fix there that places the first loop on the picked face would
likely cure this too; the test is the copy's cap.

Filed by the daily UX drive.
