---
id: a-shape-aspects-own-representation-refuses-the-solids
kind: issue
title: step-import: a shape representation that holds a face or an annotation beside the solids refuses the whole file
status: open
opened: 2026-12-24
priority: P2
cost: E
---


Found by `exch/undecoded-strings`, as the next obstacle of the committed
`crates/step-import/tests/fixtures/wild/stepcode/io1-cm-214.stp` (CoCreate
Modeling, AP214) once its Japanese annotation text stopped refusing.

`resolve_shape` (`crates/step-import/src/entities.rs`) reads every
`SHAPE_REPRESENTATION` as a root of solid content, and refuses an item that
is neither a solid nor a placement. This file has two kinds of other item:

- **A tolerance's own geometry.** A `SHAPE_ASPECT` has a
  `SHAPE_DEFINITION_REPRESENTATION` whose representation names the face that
  the aspect is about: `#7600=SHAPE_REPRESENTATION('',(#1900),#7580)`, where
  `#1900` is an `ADVANCED_FACE` of the file's one solid. There are six, and
  the first refuses the file: `entity #1900 (ADVANCED_FACE) is outside the
  imported subset`.
- **Annotation in the part's own representation.** `#8840` lists the
  `MANIFOLD_SOLID_BREP` `#7370` beside a `TEXT_LITERAL` (`#7510`) and other
  annotation items.

**Past both, the file imports.** With the six representations emptied by
hand it refuses at `#7510`. With `#8840` cut down to its solid as well, it
imports as one solid, with 47 normalizations. So no geometry stands behind
this refusal.

A fix has to keep what the refusal protects: a file whose shape is stated in
a form the reader does not take must not import as if that shape were not
there. A face that a solid of the file already owns is one test for the
first kind. The second is the question of
`a-wireframe-beside-a-files-solids-refuses-the-solids`: import the solids,
and report what was left out.
