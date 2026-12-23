---
id: parallel-face-is-one-type-for-a-plane-face-in-the-plane-and-a-curved-wall-tangent-at-a-vertex
kind: issue
title: ParallelFace is one type for a plane face in the plane and a curved wall tangent at one vertex; its doc says 'over the whole face'
status: closed
opened: 2026-12-04
priority: P1
cost: M
branch: lever/split-face
refs: [no-page-says-what-the-split-reads-of-a-curved-face-at-a-vertex]
closed: 2026-12-23
---


Found on 2026-12-04 by both designers weighing the names of the claims over an extent (PR 8214), each reading the code on `oneround/ev-sector-bound`; nothing was run.

`splitting::rules` rule (a) calls `parallel_face::face_alignment(&reach, plane.normal, n_face, band)` for every face with a tangent plane, and for a curved face `n_face` is the LOCAL normal at the base vertex (its own comment). Under `!is_plane` the `FaceAlignment::Parallel(parallel)` value is "a tangent CONTACT, not a coplanar sector" (the arm's comment) and goes into `WallReading::Grazed(Graze::Wall(parallel))`. `ParallelFace` (PR 7931) is documented "parallel … over the whole face", and `Graze::Wall(ParallelFace<T>)` "the wall is parallel to the plane over its face". On a cylinder what was decided is that the tangent plane at the vertex is within the band of the split plane over the face's reach: an every-point Zero of the TANGENT PLANE, not of the wall.

So one type holds two claims, and its doc is false of the second. `goes_with_its_material`, a whole-face actor, takes a `ParallelFace` by type; only control flow keeps a curved wall's value from it (every path of the `!is_plane` block continues or returns first, read by one designer). No wrong answer follows today. It is the gap PR 7931 set out to close ("a neighbourhood Zero is a different type").

Beside it, the same shape, both designers: `splitting::rules::WallReading::Clear(MarginDiag)` is minted from `FaceAlignment::Oblique` (and from `apex_reading`'s `(Oblique, Oblique)` arm), a reading that is at best some-point, under a name that reads as every-point; rule (b) takes a SIDE from it (`WallReading::Clear(_) => side.opposite()`). Whether `apex_reading`'s `RulingGraze` has the two-claims shape was not traced.

**Wanted** (with the definite-sign unit, `a-definite-sign-over-a-face-is-levered-past-its-displacement-arm`, and under the names PR 8214 settles): the split's verdict divides by kind of face. A plane face's holds an `AllZero` of the face or a `SomeNonzero`; a curved wall's is a type of its own that says what its reading is of (the tangent plane at a vertex; which extent rule (a) uses on a curved face is the split's own page's to say), and no whole-face actor can take it. `WallReading::Clear` is re-founded with them: rule (b) needs the every-point claim, or a some-point claim at the point whose side it uses.

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).
- 2026-12-23: parked on the design question itself, `no-page-says-what-the-split-reads-of-a-curved-face-at-a-vertex`, in place of the umbrella.

## Specified (2026-12-23)

`crates/topo/README.md` `[topo.split-face]`, on PR 7948's branch (Ev, PR 9905). Brief: `briefs/split-face.md` on `lever/briefs`. It builds after `lever/corner-side`'s first PR and `restfront/check4-meter`.

## Built (2026-12-23)

In two PRs, 10108 (the face in the plane) and the one that closes this row
(the knife edge, the edge with no corner, and what they retire).

- `ParallelFace` is minted from an `AllZero` of the face's region and
  nothing else, whatever the face's kind, and only the act that sends a face
  with its material takes it.
- A curved wall not in the plane is asked for its knife edge
  (`splitting::knife_edge`) and, beside an edge with no corner, for an
  `AllOnSideOrZero` of its region (`SectorReach::on_side`).
- `FaceAlignment`, `TangentAtVertex`, `WallReading`, `Graze`, `RulingGraze`,
  `apex_reading`, `wall_graze`, the osculation row and the tangency record
  are gone, and with them `geom_brep`'s `ParallelNormal`,
  `normal_alignment`, `WallBend` and `bends_into_material`.

What the first PR's review left:

- A flat that runs nearly tangent into a wide wall no cut has narrowed
  refused at the join. It refuses at the vertex, as two readings of the
  wall's arc that disagree (`SectorReading::EdgeEndsAcross`),
  which `an-arc-that-crosses-a-splits-plane-again-under-the-band-has-no-crossing-there`
  is about.
- A strip bowing between `ε` and `2.5ε` is no body these doors build: the
  profile and the strip's own first cut refuse in band.
- An edge marked lying in the plane by a face's claim, one of its ends
  recorded off it, refuses at that face's vertex
  (`SectorReading::InPlaneFaceEndsOffIt`). No body that reaches it is
  built; the row that shows it records the end by hand.
