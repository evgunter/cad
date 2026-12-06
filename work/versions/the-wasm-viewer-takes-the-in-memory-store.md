---
id: the-wasm-viewer-takes-the-in-memory-store
kind: unit
title: The wasm viewer, and a native session with no file, run on the in-memory store, copied into the folder at the first save
status: closed
closed: 2026-12-04
branch: versions/the-wasm-viewer-takes-the-in-memory-store
opened: 2026-12-03
priority: P0
cost: E
parent: the-store-keeps-every-version-and-history-undoes-without-destroying
---

Letter E; review tier SINGLE, STYLE (Opus, Fable outage): wiring the browser session to the in-memory backend unit 2 built; it can be read and believed. Dispatched during the Fable outage of 2026-12-04 (Ev: proceed on Opus): implementer Opus, no draw, no model-compare row.


Unit 6 of the build cut from the X row. The browser session, and a native session with no file yet, run on the store's in-memory backend; at a native session's first save its versions and history nodes are copied into the folder's store. Browser persistence stays with GUI-5. After the history unit; may merge into it.

## Closed

2026-12-04, PR 8231. A history with no folder (the browser's, and a native untitled session's) runs on the store's in-memory backend (`HistoryArea::in_memory`, `MemoryBackend::unrooted`); a native untitled session's history is copied into the folder at its first save (unit 4's `rehome`); whether a history is a folder's is the backend's answer (`Backend::dir`). No browser path reaches the directory backend: every `DirBackend` needs a path from Open, Save, Overwrite, SaveAsNewDocument or SaveAnyway, which the browser cannot produce. Browser persistence stays with GUI-5; the versions read of such a session is filed as `an-untitled-or-browser-session-reads-versions-from-no-store` (P3). Single STYLE review (Opus, the Fable outage) plus a fix pass. Dispatched during the outage: no model-compare row.
