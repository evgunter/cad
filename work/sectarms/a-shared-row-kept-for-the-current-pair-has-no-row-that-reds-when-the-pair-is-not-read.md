---
id: a-shared-row-kept-for-the-current-pair-has-no-row-that-reds-when-the-pair-is-not-read
kind: issue
title: No row goes red where a shared row is kept whatever pair it names
status: open
opened: 2026-12-29
priority: P2
cost: E
---

## Found (the second review of PR 11433, 2026-12-29)

`describe_edges` (`crates/topo/src/describe.rs`) leaves an edge as it is
where its description is a shared row and that row's pair is the edge's two
faces' (`pair == SurfacePair::new(s1, s2)`). With that comparison taken out,
so that a row is kept whatever pair it names, topo's 140 rows of
`describ` and `merge_faces` stay green, and so do the loft's.

**Done when** a row builds a merge that puts another face beside such an
edge, and goes red without the comparison.
