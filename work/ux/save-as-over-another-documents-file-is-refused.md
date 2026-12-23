---
id: save-as-over-another-documents-file-is-refused
kind: issue
title: Save As onto an existing file of another document refuses with 'remove that document from the store first', which a person has no way to do
status: open
opened: 2026-12-13
priority: P2
cost: M
design: true
---


## Finding

Driven (exploratory drive 2). A folder holding `plate.pncad` from an
earlier session; a new document, then `save …/plate.pncad` (what Save
As… ends in once the dialog answers, after the dialog's own "replace?"
has been accepted). The status reads

> workspace: `…/plate.pncad` holds document
> a92db11f256b433deb0d99acb15508b9, a different document, so saving
> there would replace it. Recourse: save under another name, or
> remove that document from the store first

(`crates/pncad/src/workspace.rs:128`), and nothing is saved; the
toolbar still reads `untitled`. "The store" is the
hidden `.pncad-store` folder beside the file. Replacing a file by
saving over it is ordinary; the dialog already asked.

The refusal is deliberate (`work/pydoor/save-at-overwrites-a-file-holding-another-document.md`,
`SaveWouldReplaceDocument`, PR 6135: one id per path in the folder's
index). The question is what the GUI does with it.

## Design question

Whether Save As over another document's file replaces it (dropping the
old document from the folder's index, which is what the person who
confirmed "replace" asked for), or the GUI refuses before the dialog
returns with words a person can act on. A document that other
documents use as a part is the case that wants care.

The refusal lives on PYDOOR's ground (`crates/pncad/src/workspace.rs`); the row is filed here for what the GUI says and offers, and a change to the refusal itself goes to PYDOOR.
