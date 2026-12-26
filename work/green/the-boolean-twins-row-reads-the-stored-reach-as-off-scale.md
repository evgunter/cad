---
id: the-boolean-twins-row-reads-the-stored-reach-as-off-scale
kind: issue
title: The boolean twins row is red again: the session box's stored reach does not scale with the model
status: open
opened: 2026-12-24
priority: P2
cost: E
---

`rim_dim_boolean_twins::boolean_margin_streams_scale_linearly_with_the_model`
(`crates/topo/tests/rim_dim_boolean_twins.rs`, built with the `probe`
feature) wants each margin of a metre body to be a thousand times that of
its millimetre twin. At main `9b8bb98f04` (2026-12-24, local, opt 0) it
fails on one predicate:

```
geom_brep::SessionBoxRead::StoredReach (worst rel dev 9.990e-1)
```

The two margins are nearly equal, as a margin set by the session box and
not by the model is. The suspect is `eacb689e54` ("The stored extent's
bound enters as the band's literal"); it is not bisected.
`main-red-the-boolean-twins-row-reads-a-search-stepped-in-the-band-as-off-scale`
was the same row red on another predicate, closed by PR 10148.
