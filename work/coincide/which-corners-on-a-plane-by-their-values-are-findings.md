---
id: which-corners-on-a-plane-by-their-values-are-findings
kind: issue
title: Which corners that lie on a plane by their values alone are findings of their own
status: open
opened: 2026-12-24
priority: P2
cost: E
design: true
---

Found by PR 10706. Only the `unproven-coincidence` lint's findings are at
stake here, and no built body.

## The question

`[coincidence.door]` (`docs/DESIGN.md`) records "every coincidence the
kernel infers from values", and names as instances a boolean's glue, a
split's ON verdict that makes pieces of one result touch, and a contact the
census finds. Two kinds of corner are pinned today as follows, and the
clause does not say which it asks for.

**A corner that a split's tool passes through by its values, where the
plane only cuts.** The split decides it ON the tool and records nothing
(`crates/editor-core/tests/coincidence_door.rs`,
`a_split_through_a_vertex_that_only_cuts_records_nothing`). A union that
then glues the half on that plane records the corner's row, and the lint
reports it unproven
(`a_corner_the_tool_passes_through_is_not_on_it_by_construction`, there).
So the finding shows only where a union follows, at the union and not at
the split that decided it.

**A corner of a face that a boolean glues.** The glue decides that it is on
the partner, and the corner still has a row of its own, which quotes its
own offset (`crates/topo/src/boolean/reduce.rs`, `OnFace::Glue`). A plate
flush on a block gives five findings, the glue's and four corners'
(`a_glued_rest_and_its_corners_are_unproven_rows_named_by_their_operands`),
though the corners follow from the glue.

## What bears on it

- The kernel cannot tell a corner that was built on its face from one that
  values put there. The editor's names can, by where the vertex and its
  face were minted (`OnToolVertex` against `SectionFace`).
- Dropping the second kind's rows without recording the first leaves the
  first with no finding at all: the glue there is one construction, and
  proven.
- Recording the first gives a finding to each cut through a corner that no
  union follows, which has none today.


## Read 2026-12-26 (nothing run)

On telling the second kind apart: the boolean knows it where it decides.
`vertex_on_plane` (`topo` `boolean/reduce.rs`) answers `OnFace::Glue` for a
corner that the glue's record puts there and `OnFace::Read` otherwise. That
is not kept as such: `held_by` turns it into `Held::settled_by` or
`Held::decided`, and what the record takes is the margin alone. So leaving
out, or marking, only the corners that follow from a glue needs one more
field on the record, and no new decision.

On the first kind, the editor already takes one side when it proves a row:
`on_its_tool` (`editor-core` `coincide.rs`) says an `OnToolVertex` "lies
there by its values alone, and is not one", so such a corner is never proven
by construction.
