---
id: a-screws-step-file-is-refused-on-import-past-a-turn-and-a-half
kind: issue
title: The kernel refuses its own STEP file of a screw sweep over a whole number of turns past one
status: closed
opened: 2026-12-26
priority: P1
cost: M
closed: 2026-12-26
---

`step_export::step_string` writes a screw sweep's body, and
`step_import::import_step` refuses the same text from 2 turns on: two
verdicts, each "a face's boundary could not be mapped onto its surface: the
stored boundary does not match the face". Up to 1.6 turns it imports, and
slowly. In release, at ε = 1e-9:

| turns | M6 rod | spring (r 5 mm, 1 mm square, climb 2 mm) |
|---|---|---|
| 0.5 | 15 s | 22 s |
| 1 | 14 s | 22 s |
| 1.4 | 40 s | 60 s |
| 1.6 | 78 s | 78 s |
| 2 | refused after 18 s | refused after 36 s |
| 3 | refused after 25 s | refused after 57 s |

**It is the screw's file, and not spline bodies of that size.** A bar lofted
through 144 square sections a turn, on its axis or 5 mm out from it, writes
as long a file (0.43 MB at 2 turns, 0.64 MB at 3) and imports in 8 s and
16 s.

STEP has no screw, so an imported wall is a plain spline face
(`[sweep.screw]`): nothing that reads a wall's one section reaches it, and
each edge is certified over all of its cells. Which reading refuses, and
what the time goes to, is not known yet.

## Done when

A 20-turn rod and a 20-turn spring go out and come back, in a time that is
no worse than a loft's of that size, with a test of the round trip.

## Closed

The table above stops at the half turns that it tried. **The refusal goes by
whole turns, not by length**: 2 and 3 turns were refused, 1.999 and 2.5
imported. There were three causes, and none is the screw's alone.

- **A wall that goes round more than once was taken for a cylinder**
  (`step-import`, `recognize.rs`). Over whole turns a crest's end-to-end
  chord lies along the axis, so the cylinder's estimate is right, but its
  chart has one period, and an edge that winds twice has no image on it. A
  wall now stays a spline where an edge of a face on it runs past a period of
  the cylinder, cone, ball or torus that it lies on. The faces of a shell on
  one surface decide together. A wall that the file states longer than its
  face is still read as its kind.
- **From about ten turns, two edges side by side ran the meeting walk out of
  its budget** (`geom-brep`, `curve_pair/walk.rs`), which counted a long
  spline's own knot spans as halvings. It refused a loft of 20 turns too. The
  budget now goes by the knot spans that the two edges run over.
- **The time was the wall's bend beside each edge** (`geom-brep`,
  `offset_meters.rs`). Every span cell of a spline wall was cut in sixteen
  before the crossing was asked. The whole cells are now read first, and cut
  only where that does not decide. A cut cell of equal weights is read at its
  own degrees, a little looser and at far less work, and is held by its own window and not by the whole chart.

Release, ε 1e-9, one build (before the last merge of main), seconds; the loft is a square bar of 144 sections
a turn:

| turns | rod | spring | loft |
|---|---|---|---|
| 1 | 6.3 | | 2.9 |
| 2 | 12.7 | | 7.6 |
| 3 | 18.7 | | 12.5 |
| 6 | 36.8 | | 37.6 |
| 20 | 125 | 296 | 294 |

A rod's time goes by its length and a loft's faster, so a short rod is still
dearer than a short loft. Most of what is left is the area of the walls, which
QUAD's PR 11533 reads anew.
