---
id: an-untitled-or-browser-session-reads-versions-from-no-store
kind: issue
title: An untitled or browser session reads versions from no store
status: open
priority: P3
parent: the-store-keeps-every-version-and-history-undoes-without-destroying
opened: 2026-12-04
cost: M
---

A session with no folder (an untitled native session, and every browser session) has its *history* on the store's in-memory backend (`viewer::history::History::new` over `pncad::workspace::HistoryArea::in_memory`), but its *versions* side is on no store at all: `DocSession::new_document` and the session's start set `resolver: None` and `store: parts::StoreRead::unbacked()` (`crates/viewer/src/parts.rs`, `StoreRead::unbacked`), whose every question refuses `Refusal::NoDocumentDirectory`. ASSEMBLY AQ1 names the in-memory backend for an untitled session and the browser; the versions read is the half that does not use it.

Switching the read to an empty in-memory `pncad::workspace::Workspace` (`Workspace::in_memory`) is not a store change only: Add part's chooser would then list an empty folder instead of refusing "no document directory", and what the chrome says to a session with no folder is a CHROME question (an empty list against a refusal that names what to do). Decide that first; the store side is a resolver over `Workspace::in_memory` beside `DirResolver` (`crates/viewer/src/docio.rs`).

Found in the fix pass of PR 8231 (VERSIONS unit 6).
