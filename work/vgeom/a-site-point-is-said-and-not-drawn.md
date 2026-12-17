---
id: a-site-point-is-said-and-not-drawn
kind: issue
title: a failure site's point is said in the failed row and not drawn: the viewer cannot place a point in the operands' computing frame
status: open
opened: 2026-12-01
priority: P3
cost: E
---


Found by `vgeom/site-mark`. A site entry may carry a point "in the
operands' computing frame" (`SiteEntry::point`,
`crates/editor-core/src/eval/site.rs`). The failed row says it
("near (x, y, z)", `crate::tree::site_lines`), but the viewport does not
draw it. The computing frame is the frame the node computed in
(`Framed::computing_among`), and the site does not record which one, so
the viewer cannot place the point in a drawn body's space.

No refusal carries a point today (`topo::BooleanError::site` answers
`None` everywhere), so nothing is lost yet. When the kernel fills points
(`cleavetail/a-refusal-citing-a-minted-vertex-names-nothing-its-input-holds`),
one of these is wanted:
- the site records the computing frame, as a read or a frame;
- the evaluator states the point in the entry's operand's own
  coordinates.
The viewer then marks it as a vertex cross in the site lane.
