---
id: a-keel-along-a-revolved-cylinders-ruling-refuses-at-the-revolves-seam
kind: issue
title: A V-keel along a ruling of a revolved cylinder refuses ResultInvalid on the revolve's seam (DescriptionNotAdjacent, MergeableFacesAtRest)
status: open
opened: 2026-12-07
priority: P2
cost: M
refs: [editor-core-cannot-name-a-partings-result-cell-row, a-sweeps-result-cell-row-is-not-named-or-proven-by-the-document]
---

Found by `heldrecords/spell-parting` (item 6b of its brief), re-running a
repro the designers of `editor-core-cannot-name-a-partings-result-cell-row`
hit while trying to reach a line-on-curved-floor parting
(`DecisionSite::LineOnCurvedFace`) through a document.

## What

A solid cylinder revolved about `y`, less a straight V-trench whose keel
lies along one of its rulings away from the revolve's seam, wall to wall
(through both caps), refuses at the result gate:

> `Boolean { error: ResultInvalid { findings: NotFinished { findings:
> [DescriptionNotAdjacent { edge: EdgeKey(2v1) }, MergeableFacesAtRest {
> edge: EdgeKey(2v1), faces: [FaceKey(3v1), FaceKey(9v5)] }] } } }`

`EdgeKey(2v1)` is the revolve's seam: once the ruling divides the
lateral face, its two pieces meet across the seam on one record and the
finish reads them as mergeable. The same on `main` at `1ca10b399` and on
the branch, for the keel at `z = 2` and at `x = −2`. On the seam's own
ruling the refusal is another
(`a-keel-on-a-revolves-seam-ruling-refuses-a-classification-invariant`).
`heldrecords/output-merge` (a second coplanar merge after the parting)
may settle the `MergeableFacesAtRest` half if its merge covers a curved
pair; this row is the evidence either way.

## Repro (an editor-core test, `crate::fixture` helpers)

- the cylinder: `desc(vec![vec![(0.0, 0.0), (2.0, 0.0), (2.0, 4.0), (0.0, 4.0)]])`
  revolved `axis_through: [len(0.0), len(0.0)]`, `axis_heading: along_y()`,
  `angle: ang(TAU)`;
- the trench: `desc(vec![vec![(0.0, 0.0), (1.5, 0.6), (1.5, -0.6)]])`
  extruded `len(5.0)`, placed by `against(doc, Operand::output(cyl, 0),
  prism, &axes_at([0.0, 4.5, 2.0], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0]))`
  (keel on the ruling `x = 0, z = 2`), or `axes_at([-2.0, 4.5, 0.0],
  [1.0, 0.0, 0.0], [0.0, 0.0, 1.0])` (`x = −2, z = 0`);
- `Node::Subtract { from: BodyRead::plain(Operand::output(cyl, 0)), tool: trench }`.

## Citations

- `crates/topo/src/finish.rs` `MergeableFacesAtRest` (the finding's
  class, `F::Merge`); `crates/topo/src/lib.rs` the finding's edge read.
- The parting that divides the lateral face: `crates/topo/src/boolean/slit.rs`
  `part_riders`.
