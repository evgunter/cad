---
id: parallel-face-is-one-type-for-a-plane-face-in-the-plane-and-a-curved-wall-tangent-at-a-vertex
kind: issue
title: ParallelFace is one type for a plane face in the plane and a curved wall tangent at one vertex; its doc says 'over the whole face'
status: dispatched
opened: 2026-12-04
priority: P1
cost: M
branch: lever/split-face
refs: [no-page-says-what-the-split-reads-of-a-curved-face-at-a-vertex]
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

**What the review of the in-plane act left for the knife edge** (2026-12-23).

- A flat that runs tangent into a wide wall no cut has narrowed refuses at
  the join (`Join`), and not in band at the wall.
- Strips bowing between `ε` and `2.5ε` are read by nothing built.
- An edge can be marked lying in the plane by a face's claim while the
  sections put one of its ends Above or Below (`sides`). At a vertex of that
  face the split refuses it (`SectorReading::InPlaneFaceEndsOffIt`). No body
  that reaches it is built; the row that shows it records the end by hand.
