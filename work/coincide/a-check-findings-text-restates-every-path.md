---
id: a-check-findings-text-restates-every-path
kind: issue
title: a check finding's text spells every read path and both margins, and is unreadable
status: closed
closed: 2026-12-23
opened: 2026-10-31
priority: P1
cost: M
branch: coincide/findings-text
---


## Finding

Ev (in chat, 2026-10-31), reading the Checks window in the viewer,
called this finding text "crazy verbose":

> check unproven-coincidence: copies Place 8e8a553cb250 and Place
> 599f7cca2f65: the side wall over loop 0 step 1 of Extrude
> a59299af4a92, through read e1a972ff4570 at Assemble 2fb2165d1430
> continues on one carrier with the side wall over loop 0 step 1 of
> Extrude "Extrude 2" (92f3ffaab5c3), through read a2f825fc834b at
> Assemble 2fb2165d1430, decided from values (two cells at rest the
> census read as one, margin 0e0), is not proven structural: the two
> cells are two constructions, placed or reflected apart; with every
> variable a symbol, neither the carriers' verdict nor the deciding
> margin is shown identically zero within the door's budget — Recourse:
> assert the coincidence at its site; what decided it, read as a
> function of the variables, outgrew the door's budget

It is one sentence of about 120 words, and most of it is provenance a
person does not act on: two `through read <tag> at Assemble <tag>`
paths, the census's internal reading ("two cells at rest the census
read as one, margin 0e0"), and the budget's mechanics said twice.
What the person needs is which two faces, that they look coincident
but could not be proven so, and what to do. The composing site is
`evidence_story` in `crates/editor-core/src/checks.rs` (the
`decided from values ({}, margin {:e}), is not proven structural`
format) with its reason from `crates/editor-core/src/coincide.rs`
(`outgrew the door's budget`).

The at-rest overlap finding has the same shape: reproduced with
`examples/drive.rs` (two rectangles extruded at the origin, the second
placement added to the product), its text names six bounding faces in
full and a three-way recourse, also as one block (`INTERFERENCE_RECOURSE`,
`checks.rs`).

## Direction

A short headline (the two faces, the verdict in plain words, the
recourse), with the provenance available on demand rather than inline
— the full text stays the `Display` a log or a test reads. The faces
should be links the person can click, which the GUI half of
`work/chrome/a-findings-face-reference-reads-as-stale.md` needs anyway.

## Evidence: the "through read … at Assemble" paths were a misnamed cell (CHROME, 2026-12-04)

The two `through read <tag> at Assemble <tag>` clauses in Ev's quote are how `names::words` says a `From { read, of }` name. An at-rest row's cells carried the product's spelling of each copy's face (`checks::at_rest::copy_cell`, fed the product's table), not the copy's own name, which `NamedCell::Entity` documents. That same misnaming made the face links stale (`work/chrome/a-findings-face-reference-reads-as-stale.md`). PR 8180 keys the cell by the copy's read (`checks::at_rest::keyed_by`), so `evidence_story`'s `by.name(name)` now says each face as its copy names it, e.g. "the side wall over loop 0 step 1 of Extrude a59299af4a92", with no product path. `intent_s5_c_at_rest_check::a_contacts_cells_are_named_in_each_copys_own_table` pins that the report says no "through read".

The rest of this row stands: the census's internal reading, the margin, the budget mechanics said twice, the sentence's length, and the overlap finding's six faces.

## Closed

A finding says a headline (`CheckFinding::headline`: which cells, how
they stand, what to do) and the whole, which `Display` prints; one
writer says both. The Checks window lists the headline, with the cells
as buttons, and folds the whole under "details", with an overlap's
bounding faces as buttons there. Where two things would be shown alike,
the headline and the buttons say they are two (`names/words/beside.rs`): "one
copy of Extrude" and "another copy of Extrude".
