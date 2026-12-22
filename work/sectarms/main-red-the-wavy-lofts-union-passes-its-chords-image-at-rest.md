---
id: main-red-the-wavy-lofts-union-passes-its-chords-image-at-rest
kind: issue
title: Main red: editor-core's wavy loft union passes the chord image its row pins as the stop
status: open
opened: 2026-12-22
priority: P1
cost: E
---

Filed by the `sectarms/tracker-after-7537` lane, from the nightly.

`editor-core`'s
`names::emit_topo::wavy_loft::a_union_across_a_nurbs_edge_stops_at_its_chords_image_at_rest`
(`crates/editor-core/src/names/emit_topo.rs:7037`) is red on main at the
default ε and at 1e-12. The nightly's attribution bisected both to PR 7537
(`15aa795a0c`; run 50980679397, at `3787c9bca9`). Its doc says it reds the
day the chord's image holds at rest, and that day has come:

- **default ε:** no refusal (`got None`): the union builds;
- **1e-12:** the join passes and the result's volume stops,
  `VolumeUncomputable` over `QuadratureUnsupported`, a trim image of more
  than 1024 knot spans. That limit is
  `a-trimmed-faces-round-cost-does-not-count-its-images-own-knots`'s.

The 1e-6 shard's report was not uploaded, so that row was not seen.

## Done when

The row is re-pinned to what it now reads. At the default ε it becomes the
end-to-end row its doc describes: the crossings are named through the
boolean, the first and third, of one sense, tying. At 1e-12 it pins the
volume's stop by name. The module doc's "No body the kernel builds puts a
face across such an edge yet" moves with it, and so do the row's name and
its citation in
`work/splice/a-spline-wall-holding-a-pierce-point-has-no-operand-that-reaches-it.md`.
