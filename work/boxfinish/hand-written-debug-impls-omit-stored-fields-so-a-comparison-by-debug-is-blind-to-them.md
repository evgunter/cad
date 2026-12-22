---
id: hand-written-debug-impls-omit-stored-fields-so-a-comparison-by-debug-is-blind-to-them
kind: issue
title: Hand-written Debug impls omit stored fields (a frame's v, a conic's height), so a test or record comparison by Debug is blind to a difference in them
status: open
opened: 2026-12-13
priority: P3
cost: M
refs: [a-chart-rows-certificate-and-an-edges-locus-are-held-bare-at-a-dual]
---


## The finding

Found by the delta review of PR 9108 (F1, DEMONSTRATED), and the class
by that PR's sweep.

- `geom::Frame`'s hand `Debug` (`geom/src/frame.rs`) prints `origin`,
  `axis` and `u_ref`, never `RigidMotion::v`, which is a stored field
  and read as a matrix column.
- Two `Surface::Plane`s made by `reversed` and by
  `reversed_as_difference` of one frame differ only in the sign of a
  zero of `v`. They print alike, and their `stored_numbers` differ. The
  witness is `geom-brep` `certify::a_locus_is_compared_by_its_numbers`,
  in its `planes_apart_in_v_alone` helper.
- PR 9108's sweep named other Debug-blind types: conic `Height` prints
  nothing; `RingTorus` and `SpindleSheet` print accessors only;
  `EdgeCurve` omits its reading and locus.

PR 9108 moved the two record comparisons that read a `Frame` by `Debug`
(`PcurveCache::stored_differences`'s support, `EdgeCurve::stored_differences`'s
locus) onto `stored_numbers`. Test assertions still compare geometry by
`Debug` and so cannot see these fields. PR 9108's body lists them:
`topo` `node_probe_rows` and `torus_chord_rows` compare curves; there
are others in `spline_trim`, `instance`, `euler_ring`, `merge_faces`,
`row_walk_proofs`, `join`, `keys`, `patch_bound` and `radius`.

## Asks

A `Debug` that is used, or can be used, as an equality instrument
prints every number its type stores, or no comparison uses it. Decide
which: make the hand impls print every stored field (or derive), or
give the geometry types one comparison by stored numbers, and move the
Debug assertions onto it. Then sweep `format!("{…:?}") ==` and
`assert_eq!(format!(…))` over geometry values.
