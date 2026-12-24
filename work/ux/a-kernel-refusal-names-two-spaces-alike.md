---
id: a-kernel-refusal-names-two-spaces-alike
kind: issue
title: A kernel refusal over two spaces with one label, or two unlabelled bodies, names both the same
status: open
opened: 2026-12-24
priority: P2
cost: M
---


Read in the code while making the viewer say two spaces differently
(`a-space-named-in-text-says-its-body-by-kind-alone`); not reproduced on
screen.

`SpokenSpace`'s `Say` (`crates/editor-core/src/spoken.rs`) writes a space
as its variable's name, else its `new_space()`'s node, else "the space
of" its construction. It knows nothing of the document's other spaces. So
in these sentences (`crates/editor-core/src/edit.rs`), each of which is
about two spaces or could be:

- `EditError::SpaceMismatch`: "X would read bay and bay, and only a
  placement relates two spaces", where both are labelled `bay`; and "the
  space of Extrude and the space of Extrude" for two unlabelled bodies.
- `Maintenance::StrandedSpace`, the same pair.
- `Maintenance::ProductOutsideWorld` and the fault of a product's slot, which
  name one space.

A space with a variable's name and a label is also said by the name there,
and by the label in the viewer and the graph.

A `new_space()` with no label reads right in the viewer, since the viewer
says the node it mentions.

**What would close it.** The viewer already says the document's spaces
apart (`spaces::name_of`). A sentence could carry a space as a mention of
its own, beside `Mentioned::Node` and `Mentioned::Var`
(`crates/editor-core/src/spoken/sentence.rs`), so each surface spells it
as it does a node. `Mentioned` is matched in about 25 places.
