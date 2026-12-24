---
id: a-corners-slide-off-its-vertex-is-read-by-two-functions
kind: issue
title: A corner's slide along its face off a shared vertex is read by two functions, each deciding it within the band
status: open
opened: 2026-12-24
priority: P3
---

## Finding

A corner that a face presents at a vertex may slide along the face's carrier
off the vertex's stored point, which a separator the corner slides along does
not see. `crates/topo/src/injective.rs` decides that slide within the band in
two places, both the offset less its part along the surface's normal:

- `slides_within`, from the gate's PR 10028, where a corner of two curves is
  presented (`present_curves_corner`);
- `Presented::slid_from`, from main's PR 10100, where a separator through the
  vertex reads a corner (`sign_on`).

They met in the gate's third merge of main, which kept both, so a corner of
two curves is held to each. They differ in spelling: `slid_from` sums a
plane's offset in its frame, so that a body far from the origin loses no
digits, and answers the whole distance where the chart has no normal;
`slides_within` does neither, and refuses there. They are decided under two
names, `one_vertex`'s site and `is_zero`'s.

## What to do

One function for the slide, `slid_from`'s, read at both places, and see
whether the presentation still needs its own once every separator through the
vertex asks for it.
