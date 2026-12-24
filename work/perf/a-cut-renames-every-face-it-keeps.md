---
id: a-cut-renames-every-face-it-keeps
kind: issue
title: a cut, a fillet, a chamfer and a shell rename every face and edge that they keep
status: open
opened: 2026-12-24
priority: P1
cost: H
---

**What is wrong.** A cut, a fillet, a chamfer and a shell each continue
one body, and wrap the name of every face, edge and vertex that they keep
in `From { read, of }`. So a name records how many operations the entity
has passed through. Inserting or reordering an earlier step then breaks
every later selection, and paint given to a face before a cut does not
show after it. Each step also pays for every name in the body.

**The rule** is N1's in `crates/editor-core/src/names/README.md`: such an
operation passes the names on.

**Where to look.**

- The wrap: `name1` in `name_boolean`, and the blend and shell emitters
  under `crates/editor-core/src/names/`. The `RoleSeg::From` doc in
  `role.rs` lists the one-input operations and has to change.
- Two cases that would collide, both read and not run. An instance passes
  its part's names in the part's own ids, and a part can hold an id that
  this document also minted (`Doc::spelled_at`). And
  `wire/distribute.rs` cuts each piece of a `⊔` under one node, so what
  the cut mints keeps the piece's key.
- Readers that peel or match a `From` alone: `names::successors` (through
  `take_over::rebinds_of`) must match the minting node too, since one
  tool cut twice in a chain gives two rows with one read; `verbatim_edge`,
  `passed_on` and `carried_back` gain the continued seat; an n-ary
  subtract wraps its `from` through `member_view` like any member.
- `appearance::resolve`: the later read's paint wins, where today the
  last key in map order does. The docs in `appearance.rs` that say paint
  stops at a boolean narrow to one that gathers.
- Diagnosis: the ladder's first rung walks the operations that passed the
  name on.

**Test it on** one tool that cuts twice with a fillet between; a part
whose instance is cut in a document that shares its first edits; a cut of
two copies; and an insertion, a deletion and a reorder below a selection
made at the end of a chain.

**Done when** those hold, and naming a cut costs in proportion to what
the cut changed.
