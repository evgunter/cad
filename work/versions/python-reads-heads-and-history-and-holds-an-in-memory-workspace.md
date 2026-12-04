---
id: python-reads-heads-and-history-and-holds-an-in-memory-workspace
kind: unit
title: Python's Workspace reads heads and a document's history, and can be an in-memory store
status: parked
opened: 2026-12-03
priority: P0
cost: M
parent: the-store-keeps-every-version-and-history-undoes-without-destroying
blocked_on: [undo-persists-every-action-into-the-folders-history]
---


Unit 5 of the build cut from the X row. Owner: `crates/pncad-py` (PYDOOR/BIND ground). Python's `Workspace` gains `head(id)`, reads of a document's history (parents and children of a node), and an in-memory constructor; error tags for `NotHeld` and the moved-head refusal; `.pyi` and the Python author suite follow. After the store and history units.
