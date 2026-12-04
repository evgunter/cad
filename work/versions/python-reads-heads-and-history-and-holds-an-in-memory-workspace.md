---
id: python-reads-heads-and-history-and-holds-an-in-memory-workspace
kind: unit
title: Python's Workspace reads heads and a document's history, and can be an in-memory store
status: dispatched
branch: versions/python-reads-the-store
opened: 2026-12-03
priority: P0
cost: M
parent: the-store-keeps-every-version-and-history-undoes-without-destroying
---

Letter M; review tier SINGLE, FULL (Opus, Fable outage): a public Python surface over the store and history, believed only by exercising it. Dispatched during the Fable outage of 2026-12-04 (Ev: proceed on Opus): implementer Opus, no draw, no model-compare row.


Unit 5 of the build cut from the X row. Owner: `crates/pncad-py` (PYDOOR/BIND ground). Python's `Workspace` gains `head(id)`, reads of a document's history (parents and children of a node), and an in-memory constructor; error tags for `NotHeld` and the moved-head refusal; `.pyi` and the Python author suite follow. After the store and history units.

- **Sources (`from=`).** Python's four write doors (`create`, `resave`, `save_at`, `save_as_new_document`) name no source today, so the first half of `NOT_HELD_RECOURSE` ("save it from the store that holds it") cannot be followed from Python. This unit adds a `from=` argument to each (one or more `Workspace`s), as the Rust doors' `from: &[&dyn VersionSource]` (unit 2, PR 8184).
