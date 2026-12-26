---
id: a-vf-record-defers-a-whole-curved-face-pair-at-the-backstop
kind: issue
title: One recorded corner clears a whole curved wall against the whole plane it stands on, so a wall that dips back through the plane validates
status: closed
opened: 2026-10-10
priority: P0
cost: H
closed: 2026-12-25
pr: 11219
---

## It is live: two bodies that overlap validate (2026-12-25)

Measured on main at `da1eed6f35`, default ε, by the lane of PR 11106.
`validate_pseudomanifold` says `Ok` of both once the joints that the census
itself names are recorded:

1. **A sunk ring.** Slab `[-3, 3] × [0, 1] × [-3, 3]`, its top at `y = 1`. On it
   a full revolve about `y` of the outline (0, 1), (0.3, 1), an arc of bulge 0.8
   to (0.9, 1.2), (0.9, 1.6), (0, 1.6). The foot is a disc of radius 0.3 on the
   slab. The wall then dips to `y = 0.843` at radius 0.58, so a ring of material
   0.157 deep lies inside the slab, and no vertex does.
2. **A bent tube.** Slab `[-3, 4] × [-3, 3] × [0, 1]`, its top at `z = 1`. A loft
   of a disc of radius 0.2 rises from (0, 0, 1), comes over and down, goes 0.051
   under the plane at `x = 1.64`, and rises again. No vertex is under the plane.

| Recorded | Sunk ring | Bent tube |
|---|---|---|
| nothing | 4 findings | 14 findings |
| the joints (1, and 6) | **`Ok`** | **`Ok`** |
| the pair of the seat | 4 | 14 |
| the pair and the joints | 1, `NonPlanarTrim` on the pair | 1, the same |

With nothing recorded the census names exactly those joints, so whoever records
what it asks for gets `Ok`. PR 11106 confirms the pair of a round seat, and the
last line should then read `Ok` as well.

## What is wanted

A record clears what it names. A wall that has a corner on a plane is read
against the whole face, and is clear only where the two are shown to meet along
the touches on record and nowhere else. Where they meet elsewhere the finding
says so, and where that is not read the pair stands as any other
(`MayOverlap`).

**With that reading a joint is no longer what clears a round wall**, so a round
seat with its face pair recorded needs no joint beside it. PR 11106 has the
census ask for the joints until then.

## As argued when it was filed

Unmeasured, argued. Raised as NOTE-1 by the review of PR 4559
(`contacthold/census-edge-pass`). The argument below is that NOTE-1
written down at the code, not a measurement.

`census::sweep_cross_solid_backstop`, the curved × planar arm: a pair
`(a, b)` is skipped when `planar_face_bridged` holds, i.e. some
`(v, f_planar)` v-on-f record names the planar face and `v` is a
boundary vertex of the other face (`vf_deferred`, "the declared
interface — confirm pass's pair"). The deferral is per FACE PAIR, but
its evidence is one VERTEX:

- the confirm pass (`confirm_vertex_on_face`) checks only that the
  recorded vertex lies on `f_planar`;
- the exact sweeps examine planar entities and line edges, so they never
  read the curved face's interior or its curved boundary edges.

A curved face that rests on the plane at a recorded vertex and also
reaches the plane somewhere else (a wall that bows back down, or a curved face whose boundary
leaves and re-enters the plane between vertices, or a convex one: a
full cylinder lying on its side, sunk partway into a plate with one rim
vertex exactly on the plate top, whose genuine v-on-f record defers both
(wall, plate) and (cap, plate)) has that second
meeting examined by no arm: the backstop defers it, the confirm pass
reads one vertex, and the sweeps cannot see a curved face. On that
reading the census clears a meeting it never examined, which is the
unsound direction.

This deferral is also the one route by which the line × conic touches
of the closed `census-edge-pass-reads-no-line-conic-crossing` could go
unread. For a convex wall, the non-tangent face at a touching line edge
cannot hold a wall vertex without penetrating the post; for a non-convex
one that is unverified. `tier3_tests::line_conic_review` goes red if a
deferral reaches those seats.

Wanted: a measurement first, convex and non-convex. The sunk lying
cylinder above, and a curved post touching the plate at a vertex and
again at an interior tangency, each with the vertex's v-on-f record; run
`validate_pseudomanifold`. If it clears, narrow the deferral to what the
record evidences (the vertex's neighbourhood), or make the deferred pair
take the curved arm's verdict.

Moved from `work/contacthold/` to `work/censusread/` on 2026-11-25, when CONTACTHOLD closed (`docs/doc-ledger/contacthold-leaves-the-tracker.md`); id unchanged. The cleanup re-read the row against main at `6003877ad` and found it live.

Moved from `work/censusread/` to `work/scalar/` on 2026-12-25, with its band raised from P3 to P0: SCALAR builds it on top of PR 11106, which changes the same lines.

## What the height reading does, and what it leaves (2026-12-25)

A corner on record clears nothing but its own touch now. Arm 1 reads each
face against the plane of the other, and clears the pair where every least
height is above it or on record (`crates/topo/src/census/stands_on.rs`, which
has the argument). The sunk ring and the bent tube above are refused with
every set of contacts on record, and a round seat with its pair of faces on
record is `Ok` without a corner beside it.

**Not read yet: where on the plane the face ends.** The height is taken over
the whole plane, so these stay `MayOverlap`:

- a wall that goes below the plane beside the face (a post at a step whose
  wall runs down past it);
- a post half over a plate's edge, its walls against the plate's side: they
  touch it at the one point where the rim crosses the edge, and on both sides
  of that point the wall is off the face.

Both want the section of the wall with the plane, read against the face. That is
`work/scalar/a-wall-below-the-plane-beside-the-face-is-not-read-against-the-face.md`.

## Closed (2026-12-25)

No touch on record clears more of a wall than the wall's own heights show, and
no body above that overlaps validates with any set of contacts on record. The
rows are `crates/sweep/tests/a_touch_on_record_clears_no_more_of_its_wall.rs`
and `crates/sweep/tests/a_wall_stands_on_a_plane_by_its_least_points.rs`.
