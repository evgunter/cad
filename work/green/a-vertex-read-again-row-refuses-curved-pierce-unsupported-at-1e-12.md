---
id: a-vertex-read-again-row-refuses-curved-pierce-unsupported-at-1e-12
kind: issue
title: the vertex-read-again row meets CurvedPierceUnsupported on a dented crown void at 1e-12
status: open
opened: 2026-12-23
priority: P3
cost: M
---

## Measured

`crates/topo/tests/a_vertex_read_again_classes_every_edge.rs`
`every_edge_a_vertex_read_again_reads_is_classed_against_the_germ` (slow
set) panics at line 1025 with `CAD_TOLERANCE_EPS=1e-12`, on the `topo` of
`25d30e264` built at opt-level 1 (2026-12-23):

```
"a dented crown void, under: Tally { built: 18, refused: {\"CurvedPierceUnsupported\": 12}, …
```

All six cells refuse in the poses "at rest" and "turned about z". It is
green at the default ε on the same build. `25d30e264` is `main` with the
Boolean joiner's folded-run change on it. The refusal is the pierce pass's,
before any join, and each of the row's 210 ring runs reads as it did
before that change, none of them folded. It was not run on `main` itself.
The red's cause was not looked for.
