---
id: a-v-ring-keel-on-a-blocks-face-refuses-naming-its-corner-copies
kind: issue
title: A V-ring whose apex circle rests on a block's face, subtracted, refuses naming its corner copies (Naming Emission)
status: open
opened: 2026-12-07
priority: P2
cost: M
refs: [editor-core-cannot-name-a-partings-result-cell-row, a-sweeps-result-cell-row-is-not-named-or-proven-by-the-document]
---

Found by `heldrecords/spell-parting` (item 6b of its brief), re-running a
repro the designers of `editor-core-cannot-name-a-partings-result-cell-row`
hit while trying to reach an arc parting through a document.

## What

A V-ring revolved about `y`, subtracted from a block whose `y = 0` face
holds the V's apex circle as a closed ring (a keel resting on the floor,
the ring a zero-area ring of it), refuses in editor-core's naming rather
than in the kernel:

> `Naming(Emission { what: "a copy of a corner held as several meets no
> recorded discard between them" })`

The same on `main` at `1ca10b399` and on the branch.

## Repro (an editor-core test, `crate::fixture` helpers)

- the V: `Node::Profile(desc(vec![vec![(1.7, 1.5), (2.0, 0.0), (2.3, 1.5)]]))`,
  revolved `axis_through: [len(0.0), len(0.0)]`, `axis_heading: along_y()`,
  `angle: ang(TAU)`;
- the block: `desc(vec![vec![(-3.0, 0.0), (3.0, 0.0), (3.0, 2.0), (-3.0, 2.0)]])`
  extruded `len(6.0)`, then `slid(doc, Operand::output(ring, 0), block, [0.0, 0.0, -3.0])`
  (the hint that resolves the Revolve port);
- `Node::Subtract { from: block, tool: BodyRead::plain(Operand::output(ring, 0)) }`.

## Citations

- `crates/editor-core/src/names/borders.rs` `split_corner`, the
  `walls(…, Some("a copy of a corner held as several meets no recorded
  discard between them"), …)` call.
- The parting that makes the corner copies: `crates/topo/src/boolean/slit.rs`
  `part_riders` → `part` (`Parted::copies`).

## Why it matters

This is the natural document that reaches an arc parting's own row
(`DecisionSite::ArcOnFace`); while it refuses, no editor-core test names
that row end to end, and the `unproven-coincidence` lint never sees one.
