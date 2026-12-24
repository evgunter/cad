---
id: a-place-asks-its-name-after-its-body-is-gone
kind: issue
title: Place's name question stays open after an undo takes its body away
status: closed
opened: 2026-12-23
priority: P3
cost: E
closed: 2026-12-23
pr: 10194
---


## Finding

Driven on the app: place a body, press Place on it again so that the tool
asks for the shared source's name, and undo until the body is gone. The
question stays, and reads "placing an unnamed variable again shares its
source: name it", with `Name` disabled. Nothing crashes, and closing the
tool clears it.

`PlacementEditor::asking` (`crates/viewer/src/placement.rs`) holds the
question over the document it was asked of, and nothing reconciles it with
the document an undo lands.

## Outcome

The question is dropped where Place would no longer ask it of the
committed document: the body or a source it names is gone, or no
placement shares the source any more.
