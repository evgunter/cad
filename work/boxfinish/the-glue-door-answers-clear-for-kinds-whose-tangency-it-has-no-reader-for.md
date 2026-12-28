---
id: the-glue-door-answers-clear-for-kinds-whose-tangency-it-has-no-reader-for
kind: issue
title: The glue door answers clear for kinds whose tangency along a line it has no reader for
status: closed
opened: 2026-12-26
priority: P1
cost: M
closed: 2026-12-27
branch: boxfinish/an-unread-candidate-certifies-nothing
---


`glue::distinct` (`crates/topo/src/boolean/glue.rs`) answers
`CandidateRead::Clear` before any reading for a pair whose kinds are neither the
line lane's nor coaxial ones and whose faces share no rim: a plane and a cone, a
cone and a cylinder, two cones, two spheres, a plane and a sphere, and any
spline. The first three touch along a whole line where a generator lies in the
plane or along the other's ruling. Nobody read that they do not.

**What `Clear` is used for there**: the pair is not glued and leaves no name on
the record, so the drive compares nothing of it. The pair then goes on to the
section door and the crossing layer, as one left `Unread` does. Only the mark
differs: `Unread` splits the leaf, `Clear` says that the question was answered.

**By a run** (2026-12-26, main 1cb83f7bf8 with the readers' half, default ε), a
frustum of radii 1 and 0.3 and height 0.7, with `∪`, `∖` and `∩`, touching along
the generator through its outer rim. **No pose passes in silence**: a later
reader refuses each that touches.

| Beside it | Touching, `f64` | 3e-9 off, `f64` | Box of offsets that reaches the touch, `Sym<Interval>` |
|---|---|---|---|
| a slab past both ends of the generator | `CurvedBooleanUnsupported` | escalates, `VertexOnFace` | escalates, `VertexOnFace` |
| a slab inside the generator, or over one end | `CurvedPierceUnsupported` | escalates (`VertexOnFace` over one end) | at a box of width zero, `CurvedPierceUnsupported` |
| its mirror image across the generator | `CurvedPierceEscalated` (`ArcConeRoots`) | escalates, `VertexOnFace` | escalates, `VertexOnFace` |
| a rod of radius 0.4, past the ends | `CurvedPierceEscalated` (`ArcCylinderRoots`) | escalates, `VertexOnCurvedFace` | escalates, `VertexOnCurvedFace` |
| a rod inside the ends | `CurvedPierceEscalated` (`ArcConeRoots`) | escalates, `Containment` | escalates, `Containment` |

Each refusal comes from an edge or a corner that meets the other wall, and not
from a reading of the two walls. So the answer is a claim that nobody proved, held
up by readers that were not asked it.

**Not run**: a spline wall, and a touch that no edge of either face comes near.

**Done when** the door answers `Clear` for these kinds only on a reading that says
so, and `Unread` otherwise, with the certificates that this costs counted; or the
line lane reads them.

## 2026-12-27: clear on a proof, and unread everywhere else

`touching_nowhere` (`crates/topo/src/boolean/glue.rs`) answers for a pair of
distinct carriers that the door has no locus for. Two planes, two spheres, a
plane and a sphere or a spheroid touch at a point at most, by kind. A cone and a
plane, a cylinder or a cone are clear where an apex is decided off the other wall
(`geom_brep::may_share_a_ruling`, whose doc has the argument). Everything else is
unread. The same answers a pair that shares a rim and is not tangent along it,
since the rim says nothing of another curve.

**What it costs**, counted on main 7b8140d13b8 with PR 11907's 4592f514412:

| Set | Compared | Certified before | Lost |
|---|---|---|---|
| a cone beside a block, a rod or a cone, drawn | 206 drives, 70 scenes | 102, of 34 scenes | none |
| a loft's spline walls beside a block or a rod, gaps 0 to 0.3 | 96 | none | none |
| a lemon or an apple beside a block or a rod, the same gaps | 32 | 10, whose boxes do not meet | none |

Of the 96, main ran out of memory on six
(`a-union-over-a-box-with-a-loft-a-little-off-a-block-runs-past-thirteen-gigabytes`),
and 72 that spent their leaves refuse at the witness instead. A loft of circles
refuses over a box at its own skin, and a document builds no solid with a spheroid
wall whole or cut flat at both ends, so neither has anything to lose.

The angle, with every apex on the partner, is
`no-reading-says-whether-a-cone-whose-apex-is-on-its-partner-touches-it`.
