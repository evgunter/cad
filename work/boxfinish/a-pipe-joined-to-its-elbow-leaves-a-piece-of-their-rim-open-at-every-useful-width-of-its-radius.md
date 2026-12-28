---
id: a-pipe-joined-to-its-elbow-leaves-a-piece-of-their-rim-open-at-every-useful-width-of-its-radius
kind: issue
title: A pipe joined to its elbow by a union certifies over no useful box on their radius, for a crossing past the pipe's end
status: closed
opened: 2026-12-27
priority: P1
cost: M
closed: 2026-12-27
pr: 11934
---

**The document** is a round pipe that runs into a bend, its radius `r = 1 ± h`: a disc extruded by 2,
the same disc turned a quarter about an axis 3 away, and the union of the two. At `Sym<Interval>`,
ε 1e-9. It builds at `f64` with 6 faces and 10 edges. The same pipe made as one sweep certifies.

**It was never about the rim that the two share**, as this row first said. The elbow's outer edge is
a circle of radius `3 + r` about the bend's axis. It crosses the pipe's wall, carried on past the
pipe's end, at `cos t = (3 − r)/(3 + r)`, 3.46 along it. That is on neither body, and it moves with
`r`. A member places the crossing and reads it off the face. A box holds it in a window and reads the
window off the face.

**What stood open**, from `h` = 3.4e-10:

- `HalfAngleRead::BisectedSide`, twice: the side of the wall at a parameter where members are on both,
  `1.5·h` either way. `cross` put it on the record as its refusal left `geom-brep`, before the face
  reading had shown the window off the face.
- `CarrierTouchRead::PieceClear`, twice, up to −8.66e-9 at every `h`. A refused root's window is its
  bracket widened by the band's escalation, 1e-8 along the edge, which stands at 60° to the wall: the
  number is `−1e-8·sin 60°`, and no split moves it.
- `SeparatingRead::Apart` at 1e-6, for two walls that share a point. It stood only because the pair's
  own reading behind it had left the two above.

With nothing open the leaf still parted from its members: a member said how it had stored and placed
the crossing, and a box said that a window was off the face.

## Closed

A window shown off a face leaves nothing of its walk (`off_face`). A root's open bracket hands out what
it left undecided beside the refusal, and it goes where every window is off the face
(`curve_face::cross_read_of_windows`). That a curved face holds no crossing of an edge is one answer on
the record, however it was read (`wall_crossing`), and so is the side that an edge leaves a surface to
(`carrier_distance::departure`).

**What it does not reach**:

- An edge whose ends straddle the wall. There no crossing at all is a refusal and one off the face is no event,
  so its readings stay (`straddled_crossing`).
- A face that the edge pierces elsewhere. What the far crossing's bracket left undecided stays, and a split may
  decide it.
- A cone's face, but for a few poses: `off_face` shows no window off one, since a cone has no single reach. In the
  review's draws 6 of 421 boxes against a cone closed on no crossing, and 159 of 399 against a cylinder.
- A plane's face and a spline's, which were not looked at.

| `h` | leaves that certify |
|---|---|
| 1e-10, 1e-8, 1e-6 | 1 |
| 3e-6 | 2 |
| 1e-5 | 7 |

**What stops a wider leaf**, each settled by a split: `TorusRegionRead::At`, twice, `[−9.5e-9, 8.0e-8]`
at 3e-6, and `WedgeRead::SecondOrder`, `53·h²`, on which a leaf refuses from 5e-6. At 1e-4
16 leaves are ±6.3e-6 each and none certifies: a box that wide about `r = 1` refuses on the same `SecondOrder`.
