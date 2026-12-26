---
id: the-census-ladder-asks-at-symmetric-points-unmeasured
kind: issue
title: The census's interior-point ladder asks at edge middles and centroids, and its ties are unmeasured
status: open
opened: 2026-10-27
priority: P2
cost: M
---

`crates/topo/src/stands.rs` reads a selection's side through its own
ladder, the census's interior-point rungs:
- vertices;
- edge middles (`curve.mid_point()`);
- `planar_interior_point`, which tries vertex-triple centroids, chord
  midpoints and points across edges, each certified through the in-face
  walk.

Each of these lands on a symmetric point of a symmetric face. That is
the shape the side reader's aims had before `flush/aims-ties`
(`the-side-readers-aims-decide-exact-ties-at-a-documents-nominal`).

Unmeasured: the ladder's decisions are not under
`topo::SIDE_READER_FAMILY`, so `revalue_corpus::reader_ties_at_the_nominal`
cannot see them. Measuring them needs the ladder tagged under a family
of its own, or a probe that brackets it. Then the same census, over the
30 corpus documents, says whether any tie.

Moved from SIDETIES to HONEJOIN on 2026-11-20, by `git mv`, when SIDETIES merged into HONEJOIN: SIDETIES held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONEJOIN carries.

- 2026-12-24 — the measuring half is easier now: `SIDE_READER_FAMILY` is gone, and `revalue_corpus::reader_ties_at_the_nominal` counts every check a build makes, so it needs no family tag. It counts exact ties by predicate over the corpus documents; whether any is the ladder's has not been read. (Tracker clean-up)

## Read 2026-12-26 (nothing run)

The third rung is as described: `face_interior_point`
(`crates/topo/src/stands.rs`) tries triple centroids, then chord midpoints,
then the points across edges, in that order.
It has a caller outside the ladder: `aim_at`
(`crates/topo/src/side_reader.rs`) falls back to `planar_interior_point`
where `loop_aim` answers none, so the side reader's own planar aim can still
land on these points for a face with an edge that is no line or arc.
`revalue_corpus::reader_ties_at_the_nominal` prints ties by predicate and
position, not by caller. The ladder's own predicates are only
`StandsRead::AcrossMeeting` and `AcrossParallel`; its witness and in-face
readings are likely recorded under the walk's predicates, shared with other
callers. So those two can be read off the output, and the rest still needs a
bracket round the ladder.
