---
id: an-imported-cell-does-not-say-which-entity-of-the-file-states-it
kind: unit
title: An imported body's cells do not say which entity of the file states them
status: dispatched
opened: 2026-12-26
priority: P1
cost: M
branch: export/import-cell-origins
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
