---
id: a-kernel-refusal-names-two-spaces-alike
kind: issue
title: A kernel refusal over two spaces with one label, or two unlabelled bodies, names both the same
status: open
opened: 2026-12-24
priority: P2
cost: M
---

A refusal of the kernel's says a space by what `SpokenSpace`
(`crates/editor-core/src/spoken.rs`) holds: its variable's name, else its
`new_space()`'s node, else "the space of" its construction. Nothing there
knows the document's other spaces, so a sentence about two spaces that
share a label says "X would read bay and bay, and only a placement relates
two spaces". Two unlabelled bodies of one kind read alike the same way:
"the space of Extrude and the space of Extrude".

The sentences are `EditError::SpaceMismatch` and
`Maintenance::StrandedSpace` (`crates/editor-core/src/edit.rs`), and those
that `Speaker::space` says: the evaluation's `SpaceMismatch`
(`eval/mod.rs`), and the clearance, hit and mate refusals
(`clearance.rs`, `resolve/hit.rs`, `mate/solve.rs`). Read in the code, not
reproduced on screen.

A space with a variable's name and a label is also said by the name there,
in backticks, and by the label in the viewer and the graph.

**Why P2, though `crates/viewer/README.md` marks it *Not yet***
(`work/README.md`, Priority): its effect is small. The sentence is true,
it links each space that has a label to its own node, and it takes two
spaces that a person gave one name, or two unlabelled bodies of one kind.

**What would close it.** The viewer already says the document's spaces
apart (`spaces::name_of`). A sentence could carry a space as a mention of
its own, beside `Mentioned::Node` and `Mentioned::Var`
(`crates/editor-core/src/spoken/sentence.rs`), so each surface spells it
as it does a node. `Mentioned` is matched in about 25 places.

## Read 2026-12-26 (nothing run)

- Half of the cure is in the viewer already. `nodes::called` says an
  unlabelled `new_space()` node by `spaces::name_of`, so a mention of one,
  written over a document, is told apart from the others.
- What still reads alike there is a space with a label (`spelled` gives the
  label alone), and "the space of" a construction, whose node `called` says by
  its label or its kind. `SpokenSpace`'s `say` (`spoken.rs`) writes both as a
  plain node mention, so the viewer cannot see that a space was meant.
