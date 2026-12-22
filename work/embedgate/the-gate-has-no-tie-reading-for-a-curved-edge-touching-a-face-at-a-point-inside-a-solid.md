---
id: the-gate-has-no-tie-reading-for-a-curved-edge-touching-a-face-at-a-point-inside-a-solid
kind: issue
title: The at-rest gate has no tie reading for a curved edge of one solid touching one of its faces at a point, and refuses SelfContactUnread (EdgeFaceOffPlanes)
status: open
opened: 2026-12-15
priority: P1
cost: M
refs: [the-gate-has-no-tie-reading-for-two-edges-crossing-inside-a-solid, the-gate-has-no-tie-reading-for-two-faces-against-each-other-inside-a-solid, the-gate-has-no-tie-reading-for-a-vertex-on-a-curved-or-tied-edge-inside-a-solid]
---

## Finding

An edge–face record of a curved edge that touches a face of its own solid at one point refuses at the gate as `SelfContactUnread { kind: EdgeFaceOffPlanes }`. `census::ties::slit_ends` reads only a line edge between planar faces (PR 8781's slit), and nothing reads a point touch of a curve on a face.

**Measured** (dumped on `embedgate/edge-point-ties`, from `cc4e2bca86` plus PR 9394). The rod on the plate is bridged holding every record of the first union. In `face_face_touch.rs` (`:157`), that union holds:
- `Edge(19v1)–Face(5v1)` and `Edge(20v1)–Face(5v1)`: the rod's two cap circles, each touching the plate's face `y = 2` at one point;
- `Face(5v1)–Face(10v1)`: the touch line.

The bridge swallows the top cap's point. The bottom cap's point, (0, 2, 0.25), is the touch line's other end. When this was dumped (before the crossing unit), the gate's unread kinds there were `[EdgeCrossing, EdgeFaceOffPlanes, FaceFace]`. With the crossing unit and HELDRECORDS' carry, the point meeting's kind is `EdgePointOffPlanes`. The gate reports one finding per solid (`validate::tie_refusals`), the point meeting's, so the other two are hidden.

The shape is a circle on a cylinder, touching a plane at a point inside the circle, with no vertex there. It is the edge–face analogue of the crossing row's point meeting: named, if at all, by the record and a door's decision.

## Next

Spec it after the crossing unit, whose point-meeting reading it would share, on a curved edge touching a face rather than another edge. With the cylinder widening (`the-question-cuts-no-circle-rim-on-a-curved-face-at-a-tied-point`), the circle's pieces lift on the cylinder face. Until then it refuses typed.

## Spec for approval (2026-12-22, branch `embedgate/line-and-arc`; nothing built)

**It blocks landing**, so it is P1 (orchestrator, 2026-12-22). It is the fourth refusal behind the `face_face_touch` tests (`work/embedgate/tier-three-primes-link-cannot-read-a-line-and-an-arc-meeting-inside-one-planar-face.md`, "The question with every tie refusal switched off"): the rod's bottom cap circle on the plate's face, at (0, 2, 0.25). Untied, the question calls the cap and the plate `Crosses` there.

**The shape.** An edge touches a face at a point inside both, with no vertex there. On a valid body the edge is always tangent to the face: one leaving it at an angle pierces it. So first order never decides this, and the reading is order two. It is DESIGN's "**an edge and a face at a vertex:** the edge leaves along a ray in the face's tangent plane, inside its corner".

### What is read

| Step | Reads | Existing reading |
|---|---|---|
| The point | the touch, and the edge's parameter there | `census::point::edge_face`, which the record's confirm already runs. It drops the point; it would return it |
| The parting | how far the edge bends off the face, each way along it: its curvature less the face's along the same ray, as a sagitta at that part's extent, past the band | `tied_vertex::read_tie`'s two-bound reading, with a face in place of the second edge |
| The sides | the solid's link at the point: the edge's two half-discs and the face's whole plane | `Link::tangent_of`; `second_order::parts` already reads a plane face holding the ray inside it |
| The question | the edge's rim cut at the point on its own faces, and the touched face punctured there, one shared vertex | `PointTies::cuts` and `PointTies::punctures`, both built |

The tie is named by a third `TiePoint`, beside `Vertex` and `Meeting`. It is granted only with the parting decided both ways, and the verdict keeps that fact.

### What refuses

- A parting in band, or zero: a new `UnreadTie` kind, saying the edge is tangent and how it parts is not decided.
- The edge no line or circle, or not a coordinate line of its cylinder (`cuttable`); the touched face not planar (a puncture is read on a plane alone): `EdgeFaceOffPlanes`, as today.
- A record with more than one touch, or none: as the confirm refuses today.
- Sides that cross or do not read: `BoundaryCrossesItself` and its undecided twin, as at every tie.

### What it needs first

- **`embedgate/pinned-two-face-pair`.** The cut cap and the punctured plate share the point alone, and the cap's rim leaves along the plate. That branch's `sign_at` reads it: order one across the rim, order two along it, off the plate's plane. On the gate nothing does.
- **The fact it is held to.** That branch certifies a tangent edge only where tier 3 kept a tie between it and an edge of the other face (`held_to_ties`). Here the other side is a face with no edge at the point, so it has to take an edge–face fact too. Its `inside_corner` also finds no corner at a puncture, so today the pair would split to the floor rather than refuse `TangencyUnread`.
- **The same reading at a vertex** is the P1 row `work/embedgate/tier-3-reads-no-edge-tangent-to-a-face-inside-its-corner-at-a-vertex.md` (on `embedgate/pinned-two-face-pair`, not yet on main): `read_tie`'s bounds with "the second edge's curvature replaced by the face's normal curvature along the ray". One function serves both, and whichever lands first writes it.

### A choice, or one obvious reading

One obvious reading, in my view: DESIGN names the case and the order, the P1 row names the formula, and the question's cut and puncture exist. I do not think it needs designers.

The part to check is the fact's home. `TiedVertex` holds two edges, and this fact is an edge and a face. I would keep a second kind beside it, which the question's `Facts` carry the same way, rather than widen `TiedVertex`.

### What it does alone

On the rod it does not finish the point's sides: the wall's half-plane lies on the plate's plane there, along the touch line, so the link refuses until that line is a tie. Its own rows are a rod tilted onto its rim, where the wall leans off:

- tied: `Embedded`; untied: `Crosses`;
- the same, with a block through the plate away from the point: `Crosses` at the block;
- an edge pressed into the face by more than the band: refused;
- an edge whose bend is within the band over its extent: refused, naming the tie;
- a circle on a curved face: `EdgeFaceOffPlanes`.
