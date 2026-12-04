---
id: the-wasm-viewer-takes-the-in-memory-store
kind: unit
title: The wasm viewer, and a native session with no file, run on the in-memory store, copied into the folder at the first save
status: parked
opened: 2026-12-03
priority: P0
cost: E
parent: the-store-keeps-every-version-and-history-undoes-without-destroying
blocked_on: [undo-persists-every-action-into-the-folders-history]
---


Unit 6 of the build cut from the X row. The browser session, and a native session with no file yet, run on the store's in-memory backend; at a native session's first save its versions and history nodes are copied into the folder's store. Browser persistence stays with GUI-5. After the history unit; may merge into it.
