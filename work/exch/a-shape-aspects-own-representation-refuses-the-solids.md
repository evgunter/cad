---
id: a-shape-aspects-own-representation-refuses-the-solids
kind: issue
title: step-import: annotation, or a face or edge named a second time, beside a file's solids refuses the file, and what is skipped is never said
status: open
opened: 2026-12-24
priority: P2
cost: M
design: true
refs: [a-wireframe-beside-a-files-solids-refuses-the-solids, the-move-ledger-wants-its-own-row-type]
---

`resolve_shape` (`crates/step-import/src/entities.rs`) reads every
`SHAPE_REPRESENTATION` as a root of solid content, and refuses an item that
is neither a solid nor a placement. Two files refuse for items that are no
part of a solid the user would miss:

- `crates/step-import/tests/fixtures/wild/stepcode/io1-cm-214.stp`
  (CoCreate Modeling, AP214), committed, and pinned to this refusal. With
  every such item removed by hand, it imports as one solid.
- `bschwind/opencascade-rs` @ `3b6d77be7bf5`,
  `crates/viewer/models/nist_ftc_06.step` (US-Gov public domain; sha256
  `b87afb7f25ad`), not committed. It refuses at its wireframe first
  (`a-wireframe-beside-a-files-solids-refuses-the-solids`), and would then
  refuse here.

## The entity that links a representation does not settle it

The first plan was to pass over a representation that the file links to a
`SHAPE_ASPECT`. It fails in both directions.

1. **Annotation stands in the part's own representation.** In `io1-cm-214`,
   `#8850=SHAPE_DEFINITION_REPRESENTATION(#8750,#8840)`, where `#8750` is the
   `PRODUCT_DEFINITION_SHAPE`: by its link, `#8840` is the shape itself. Its
   items are the solid `#7370`, a placement, a `TEXT_LITERAL` (`#7510`) and
   five more texts and leader lines.
2. **Six representations are linked to an aspect** (`#8860` to `#7600`, by
   the `PROPERTY_DEFINITION` `#8870`, and five like it). Three name
   a part of the file's own solid: the faces `#1900` (today's refusal) and
   `#6440`, and the edge `#1240`. Three hold a `LEADER_DIRECTED_CALLOUT`.
   Passing over all six only moves the refusal to `#7510`.
3. **A representation linked to an aspect can hold the solid itself.** In
   `nist_ftc_06`, `#9322` and `#9323` hold the `MANIFOLD_SOLID_BREP` `#7516`,
   and are linked to the aspects `#2547` and `#2548`. Another representation
   holds it there as well, but nothing makes a file do that.
4. **The importer has nowhere to say what it passed over.** A
   `StructureNormalization` is a face id, a kind and two face censuses.

## Content is skipped in silence today

`resolve_shape` reads three representation keywords, and its last arm passes
over every other one unsaid. `io1-cm-214`'s `DRAUGHTING_MODEL` (`#9170`: its
annotation and its colours) is one. The report below cures this too, so it
has no row of its own.

PR 11529 builds that report (`StepImport`'s `passed_over`) and fills it from
the representations that `resolve_shape` does not read. What is left here is
the items of those that it does.

## Recommendation (EXCH lane, 2026-12-24)

One unit over this row and
`a-wireframe-beside-a-files-solids-refuses-the-solids`, deciding **by the
item and not by the link**. Where the file has a solid, an item beside it is
passed over, and reported by its id and keyword, if it is:

- **a face or an edge that a solid of the file already holds**: the solid brings it in;
- **an annotation type from a closed list** (`TEXT_LITERAL`,
  `COMPOSITE_TEXT`, `LEADER_DIRECTED_CALLOUT`, an `ANNOTATION_OCCURRENCE`
  complex): the schema gives it no part in a shape;
- **a curve or a point**: it bounds no material, so no solid or surface is
  lost with it. This is the open question.

All else still refuses: a face that no solid holds, any other surface or
shell, and any keyword that the reader does not know.

The report is a list of its own on `StepImport::Solid`, and on Python's
`ImportReport`. It is no move, so it does not belong in the ledger that
`the-move-ledger-wants-its-own-row-type` is about, but the two change the
same public result.

## Open question

**May curves beside a solid be passed over, if the import reports them?**
The code refuses them on purpose: `resolve_shape` ends in `solid and
wireframe content in one file is outside the subset`. If that stays,
`io1-cm-214` can still import, and `nist_ftc_06` cannot.

**Who decided it:** commit `e695415bc0` (2026-08-04), the fix pass of PR 183,
which first built the importer. It answered that PR's review, finding
MINOR-4, "silent-drop leniencies": content was being dropped unsaid, and the
cure was to refuse. The PR has no comment from Ev, and its body presents the
refusal as the review's. A report would answer the same finding.

**What is ratified** is DESIGN.md's `[import]`: import "refuses typed what it
cannot explain". Whoever takes this decides whether an item that is passed
over and reported is within that sentence. If it is not, the change to the
sentence is Ev's.

## Read 2026-12-26 (nothing run)

Whether "a face or an edge that a solid of the file already holds" can be asked
where the refusal stands: not yet at that point. `resolve_shape` walks `file.data`
in id order and refuses an unknown item at once, while the solids are pushed in
the same walk. An item can come before the representation that holds its solid. So the
decision by the item has to be put off to after the walk, with the items kept
aside until every solid is read. The same holds for "where the file has a solid".
