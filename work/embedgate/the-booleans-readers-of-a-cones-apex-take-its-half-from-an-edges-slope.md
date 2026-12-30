---
id: the-booleans-readers-of-a-cones-apex-take-its-half-from-an-edges-slope
kind: issue
title: The boolean's readers of a cone's corner at its apex take the half from the way an edge leaves it, which a spline does not certify
status: closed
opened: 2026-12-28
closed: 2026-12-28
priority: P1
cost: M
refs: [a-cones-apex-is-read-on-the-half-its-seams-slope-points-at]
---

## Finding

At a cone's apex the boolean, the splitter and the star walk take the half that a
face lies on from the way an edge leaves the apex. On a spline nothing certifies
that, and it may point at the other half, as
[tier 3′'s own reader](a-cones-apex-is-read-on-the-half-its-seams-slope-points-at.md)
found. **A wrong answer gets past every refusal**, as a wrong record: see "The
wrong record".

| The reader (`sector_face.rs`) | Who asks | What it decides |
|---|---|---|
| `ConeApex::nappe_axis` | `boolean/fan.rs`: `nappe_offset` (from `face_side_code` and `nappe_classes`) | a bound's or an edge's side of the cone |
| | `fan_within_signs`, `fan_meeting`, `nappe_classes` | whether a direction is on the face's half; whether two cones are one |
| `ConeApex::onto_nappe_of` | `fan_within_signs`, `plane_fan` | which ruling a plane cuts the face in |
| | `chord_join.rs`, `apex_section_ruling` | the germ of a split or a pierce at the apex |
| | `sector_shape.rs`, `apex_extrema_inside` | where a plane's side turns inside a sector |
| `ConeApex::ruling_from` | `star/walk.rs`, `boolean/sectors.rs` (`middle`) | the dividers of a wide corner, and a sector's middle |
| `ConeApex::normal_along` | `splitting/rules.rs` (`apex_reading`, and an edge's two faces read along it), `star/walk.rs` | the face's normal along a bound: which side of the plane its material is |
| `ConeApex::sweep`, whose sense turns over with the half | `ConeApex::turn` (`boolean/fan.rs`, `boolean/insert.rs`, `fan_turn`, `chord_join.rs`), `azimuth_from`, `ruling_from` | which way round the face runs: the order of its cuts, and what lies inside it |

## The wrong record

The cone of `census::apex_seam_rows` (80.2° at the half-angle, apex at the origin,
opening up) with its seam 14.3° off its ruling, and a cube of side 0.03 with a corner
at the apex and its diagonal up the cone's axis, so wholly inside the cone. The
union, the intersection and the cone less the cube all build at ε 1e-9, with the
straight seam's volumes and faces. But `BooleanNaming::edge_classes` has the cube's
three edges at the apex `Out` of the cone. With the seam straight they are `In`.

**The path.** `vtxfac::cone_classes` hands a partner at an apex to
`fan::nappe_classes`, which reads each edge by `nappe_offset` on the half that the
partner's first sector starts toward.

**What rests on it.** `editor-core` alone reads those rows, to name a point where an
edge crosses the other operand (`names/emit_topo.rs`, `senses_at`;
`names/emit_union.rs`, `sense_against`). An apex is a vertex of its own operand and
is named as that. The names of the four operations, either way round, with the cube
inside, through and below the cone, are the same with the three rows as they are and
turned over. So no name is known to come out wrong, and no region.

**The region.** 2,100 pairs in three operations: plates, box edges, box corners and
notched ones, small and large, each turned at random about the apex, against the cone
and against the block with its pit, at ε 1e-9 (300 of the pairs at 1e-6). Volumes are
compared with the straight seam's. No operation that answers has another volume. In 61
operations the record differs, and each time it is a corner's edges at the apex on
the wrong side of the cone. The pit's pairs say little: but for the plates, they
refuse with the seam straight too. Where the cone is crossed at the
apex, the operation refuses, mostly at the join (`UnpairedLooseEnds`, `JoinDesync`).
That is what was tried, and not an argument. A body of the wrong region would be valid
in itself, and no gate of a finished body would see it.

**What reaches it.** A section through an apex is a pair of rulings, so lines, and
the import leaves no spline there. It takes an operand made through the API's edge
door.

## Closed 2026-12-28: the apex carries the half

`sector_face::resolve`, which mints every `ConeApex`, reads the half once where the
face's corners stand, and keeps it (`ConeApex::nappe`). Every reader in the table takes
it from there, tier 3′'s too, and the sense of the sweep is stated from it. A spline
bound's slope is turned into a ruling once, where the star is walked
(`star::Departure::along_its_ruling`): the one that the edge's two faces share, or else
the one nearest the slope. So every reader of a bound gets a ruling on the face's half,
the splitter's germ and the record of an edge's side too.

The cube's three edges are recorded `In`, seam straight and leaning alike, and a plate,
an edge, a corner and a notch through the apex give one result either way
(`boolean::apex_half_rows`). The search again, 300 pairs in three operations on both
halves of the cone at ε 1e-9: the 420 operations that answer with the leaning seam all
have the straight one's volume, faces and classes. The rest refuse beside the spline
itself, which runs within a few ε of the plane through the apex square to the axis.

**Left**: the slope still says where round the axis a spline bound is, and on a narrow
cone it can be far off
([a-spline-seams-slope-says-where-round-the-axis-it-leaves-an-apex](a-spline-seams-slope-says-where-round-the-axis-it-leaves-an-apex.md)).
