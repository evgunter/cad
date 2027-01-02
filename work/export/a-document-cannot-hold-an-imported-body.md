---
id: a-document-cannot-hold-an-imported-body
kind: issue
title: A document cannot hold an imported body, so no verb reaches one from a document or from Python
status: closed
opened: 2026-12-24
priority: P1
cost: H
refs: [step-import-discards-the-entity-ids-that-are-its-identity-channel]
closed: 2026-12-26
branch: export/import-node
pr: 11679
---

Found by the review of PR 10322 (a draft as a document node).

`import_step` (`crates/step-import/src/lib.rs`) hands back a body at the
kernel seat, and no `Node` variant (`crates/editor-core/src/node.rs`)
defines one: a document's bodies are those that its own recipe builds.
Python imports a file as a value (`py/value.rs`) and has no edit that puts
it in a `Doc`. So every verb that a document reaches (fillet, shell,
split, draft) is out of an imported part's reach, though the kernel door
under each takes it.

`docs/DRAFT-DESIGN.md` (DR2) gives drafting an imported body as one of the
two uses that the verb is for, and marks this as *Not yet*.

**The design** is `[import.document]` and `[import.revision]` in
`docs/DESIGN.md`. The first version of this row took the file's entity ids
as the candidate for a selection that survives a re-import. They are not:
`die.step` and `filleted_die.step` (`crates/step-export/tests/fixtures`)
share four surfaces and no number, and `cube.step` and `voided.step` share
six face numbers, each on another surface. The closed row in `refs` is
about which faces share a surface record, and says nothing about
selections.

**Means, chosen and logged** (easy to change):

- **The node** holds the file itself, and not a variable of a file kind:
  a file has one reader, where a font has many.
- **How to read it** is on the node from the start: at each part's
  declared uncertainty, or at a written length. A file that declares none
  refuses without it (`MissingUncertainty`).
- **The bytes** go in the saved document, and the store and the canonical
  bytes spell them by their hash, since the history keeps a state for each
  action. *To check when building:* whether anything takes a saved head's
  bytes to be its canonical bytes. The font's file wants the same means
  (`[variables.text]`). *Checked:* nothing does. A head is loaded and its
  pin is derived again (`Workspace::load_head`). What stands in the way is
  a **version's** bytes, which many readers load as the whole document, so
  the file is whole in them today and
  `the-store-keeps-an-imported-file-whole-in-every-version` (VERSIONS)
  says where it can be kept once.
- **A name's scope** is an id minted by the edit, and not the file's hash.
  Under a hash, putting an old file back could give one name to two cells,
  or refuse what the author states. It would have restored the old names
  unasked. Changing how the file is read mints nothing.
- **A file that does not read** is a valid document whose node faults
  (`[recipe.doors]`), with the import's own refusal.

**The first unit:**

1. `step-import` answers, for every cell of the finished body, the entity
   that states it, the entities that it merged, or the face it was made
   for (names README, NS4: no cell goes unnamed). Done:
   `step_import::CellOrigins`, and `SolidCopy` for the copy it is under.
2. The node: insert, evaluate, save, load, replay, and names. Its value
   carries the import's report. A file of one solid has no touch between
   solids, so it has no coincidences to carry, and
   `step-import-anchor-rows-are-recorded-and-not-linted` (COINCIDE) waits
   for the files of several.
3. A replace edit that keeps nothing and reports what it strands.
4. Python's door.

It takes files of one solid. Whether an operation acts on an imported
assembly piece by piece is the assembly row's
(`an-import-does-not-arrive-as-an-assembly-document`, IMPORTGATE).

**Then**, each its own row:

- `the-store-keeps-an-imported-file-whole-in-every-version` (VERSIONS),
  which comes before the viewer's part, since that writes a state for each
  action;
- `the-viewer-cannot-place-a-step-file`: open, insert and replace;
- `what-a-replaced-file-kept-is-not-proposed`: what a replacement keeps, and
  its proposal;
- `an-import-is-built-at-f64-alone`: the other scalars.

**Done when** a STEP part stands in a document as a body variable, its
faces can be selected, one verb is run on it, and it saves, loads and
replays.

**Tier of the node: dual**, letter H. It adds a node, a saved form and a
kind of name, which are hard to change once documents hold them.

- 2026-12-26 — **What a scene does without it**, from the tour's
  `bearingplate` stop (`demos/tour/src/bearingplate.rs`), which fits a plate
  to an imported bracket. Every kernel door that it tried holds on the
  imported body. What it lacks is all the document's: it finds the bracket's
  flange by its shape, since no face has a name and the selectors read a
  document (`Flange::read`); it asks its clearance of the engine's sweep, and
  not as an assertion; its sizes are numbers copied out of the bracket, so
  another bracket changes the plate only by a new run; and Python can import
  the bracket and measure it whole, and neither read a face nor drill it.

## Closed

The first unit is built: `Node::Import`, its names (`RoleSeg::Imported`),
`DocEdit::ReplaceImportFile` and `DocEdit::SetImportUncertainty`, and their
Python doors. `crates/pncad-py/tests/test_import_node.py` drafts and fillets
an imported part, deletes the file, and saves, loads and rebuilds it; and puts
a second file in the first's place, whose entity numbers collide with it, and
no old name resolves. What is left is the rows listed under **Then**.
