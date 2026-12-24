---
id: the-suite-file-mirrors-a-body-two-ways-and-one-doc-says-the-mirror-mints-rows
kind: issue
title: The embedding suite file mirrors a body two ways (mirrored_across, mirrored_across_a_generic_plane), and the second's doc says the mirror re-mints rows, which main no longer does
status: open
opened: 2026-11-30
priority: P4
cost: C
---


`crates/sweep/tests/self_intersection_proves_injectivity.rs` on
`embed/wave3-land` (`66370b338c`) has two helpers that mirror a body
across a generic plane:

- `mirrored_across(b, point, normal)` (clip-vertex, PR 7464): mirrors
  and completes the image's rows through `topo::test_support::completed`,
  and asserts the image holds rows.
- `mirrored_across_a_generic_plane(b)` (corner-pieces, PR 7627): mirrors
  an at-rest body and finishes the image through
  `sweep::test_support::finished`. Its doc says "the mirror re-mints the
  body's stored rows"; since main's `topo::mirror_body` lost its
  tolerance argument it carries no pcurve row and mints none, and it is
  the finish that completes them.

Both are right (each image has its rows before it is asked). One helper
with the plane as an argument, and a doc that says where the rows come
from, is the chore. It matters because a mirrored fixture with no rows
refuses every pair far down the walk and reads like a change of reading
(`work/embed/log.md`, 2026-11-30). (EMBED orchestrator)

Re-banded P3 to P4 (2026-12-24): a duplicated test helper and a stale doc sentence.
