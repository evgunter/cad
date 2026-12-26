---
id: the-viewer-cannot-place-a-step-file
kind: issue
title: The viewer cannot open a STEP file, put one in a document, or replace one
status: parked
opened: 2026-12-26
priority: P1
cost: H
blocked_on: [the-store-keeps-an-imported-file-whole-in-every-version]
---

Filed by the import node (`a-document-cannot-hold-an-imported-body`).

A document can hold a STEP file (`Node::Import`), and the viewer shows a
document that does: its body is drawn, its faces are picked and named, and a
file that does not read shows the import's own refusal at the node. No
gesture makes one. A person has to build the document from Python or Rust.

## What closing it takes

- **Open** a STEP file as a new document that holds it, and **insert** one
  into the open document.
- **Replace** an import's file, showing what the edit strands, and set the
  distance that it is read at. The recourse for a file that does not read
  (`node_act` in `crates/viewer/src/recourse.rs`, today no act) is this
  gesture.
- What a replacement keeps is
  `what-a-replaced-file-kept-is-not-proposed`; a first version can go
  without it.

**It waits for the store to keep a file once**, since the viewer writes a
state for each action and each would hold the file whole. The band is the
one that `a-document-cannot-hold-an-imported-body` had. A verb that the GUI
cannot author at all is P0 by `work/README.md`, so whoever takes this up may
raise it, and its blocker with it.
