---
id: an-imported-cell-does-not-say-which-entity-of-the-file-states-it
kind: unit
title: An imported body's cells do not say which entity of the file states them
status: closed
opened: 2026-12-26
priority: P1
cost: M
branch: export/import-cell-origins
closed: 2026-12-26
---


The first step of `a-document-cannot-hold-an-imported-body`'s first unit.
`import_step` drops what each cell of the finished body came from, so
nothing can name one (names README, NS4: no cell goes unnamed).

**Done when** `step-import` answers, for every face, edge and vertex of
the finished body, one of: the entity that states it, under the occurrence
that placed it; the entities that import merged or joined into it; the
entity that import split, and which piece it is; or the cell that it was
made for (a seam, a wrap edge, a pole), and as what. A cell without an
answer is not representable. Every STEP file in the tree is covered.

`work/importgate/a-gate-finding-does-not-name-the-files-entity.md` wants
the same table.

**Tier: single, full.** Whether the table is right for a cell that healing
moved, joined or split takes more than reading.

## Closed

2026-12-26, branch `export/import-cell-origins`. `StepImport::Solid` holds
`origins`, a `CellOrigins` (`crates/step-import/src/origin.rs`) that
answers for each live cell of the body and for no other key; an import
whose cells are not all answered refuses. An answer names entities, knots
by their place in the file's list, and other answers, and never a float, an
arena key or a mint's number.

One occurrence id does not name a copy of a part: a sub-assembly that is
placed twice holds one occurrence of its part. `PlacedInstance::within`
states the placements above it, so an answer is scoped by its instance.
