---
id: the-store-keeps-every-version-and-history-undoes-without-destroying
kind: unit
title: Work out what the document store keeps, so a pin is always honoured and any undo is non-destructive, and then build it
status: closed
closed: 2026-12-04
opened: 2026-11-23
priority: P0
cost: X
points: 30
refs: [7462]
---

Ruled into existence by Ev on PR 7462 (2026-11-23): "maybe open a new program for it where it just has an extra hard P0 like 'figure out how to do this and then do it'". Ev on what the version control was meant to be: "i don't think it was entirely planned out, just that it should allow arbitrary non-destructive undo". Filed by the VSEAM orchestrator.

## The problem

- **The store forgets what pins name.** `pncad::Workspace` holds one file per document id, so re-saving a part destroys the version every older assembly pins (`ContentPin`, the SHA-256 of the canonical bytes, `[assemblies.pins]`). A reopen then fails `PinMismatch`, and the break cascades through nesting. ASSEMBLY AQ1 has this open: "how a one-version-per-id store serves mixed-pin state".
- **The open session cannot see the store change.** This is `document-seam-no-in-session-change-detection`, parked on this row: the memo keeps serving the old version, green, while a reopen would refuse it. The **Accept updated version** offer can only be read off a broken instance.
- **Undo ends at a reopen.** `viewer::history` keeps a tree-shaped undo that nothing persists. GUI-6 (`crates/viewer/GUI-DESIGN.md`, "Banked post-v1"; `docs/LONGTERM-IDEAS.md`, "Undo as a history tree") banks a separable history store and a branch picker. GQ3 says a document's file never depends on that store.

Ev wants arbitrary non-destructive undo. These three are one question about what the store keeps, and the design should treat them together.

## Evidence to start from

Two designers converged on one recommendation for the store-change row (fork-log row 301; PR 7462's body has both reports verbatim). It was made before version control was in view, so take it as input:
- a folder keeps the bytes of every pin written into it, as `(id, pin)` snapshots, until an explicit prune whose roots are what the heads pin;
- every save keeps its document's pins in the target folder;
- the kernel memo reuses a carried part only while the store it is given still holds that pin and every pin beneath it (`PartResolver::holds`, a lookup in a read value);
- the session reads the store once, as a value, with a transitive per-reference standing that the Accept offer reads, and a **Re-read parts** door;
- build order: the store, then the kernel check, then the session.

The VSEAM orchestrator's answer to Ev on PR 7462 noted that those pinned snapshots are content-addressed objects. Under a version control system that keeps every saved state, retention follows automatically, and the only rule it adds is that a pinned version is a root for the prune. So the kept area should be that system's object store, not a second mechanism.

## Open, for the design

- **Scope:** per folder (commits spanning documents) or per document (GUI-6 as written)?
- **What "arbitrary non-destructive undo" spans:** sessions, documents, a fork or a split?
- **Git:** does git track the store's hidden area?
- **The wasm lane:** how does it hold a store with no filesystem?

Each of these is a design question. A change to IDENTITY DI2, ASSEMBLY AQ1, GQ3 or GUI-6 is an `[ev]` PR.

## Price

X, 30 points by hand. The row covers a design fork with three ratified texts in play, a store-format change in `pncad::workspace`, a kernel reuse rule in editor-core, the session's read in the viewer and a history store: about four hard units' work.

## 2026-12-03 — weighed: one store per folder that only grows

Three designers weighed the row over five rounds of reconciliation and converged (fork-log row, this row's `[ev]` PR). The agreed design is written into the docs it governs: ASSEMBLY AQ1 (the store), A4, IDENTITY DI2 (the session's read; the memo half stands), DESIGN `[assemblies.pins]` (the store only grows), GQ3 and GUI-6 (undo across a reopen; the branch picker stays banked) and LONGTERM's "Undo as a history tree".

What the evidence above proposed and the weighing changed:
- the kernel `holds` check is dropped: the pinned content is the correct result, a fresh run's `NotHeld` is a missing input, and Save writes back what the store lacks from the evaluation;
- prune is banked, not built, with the roots the evidence named (every head and what it pins);
- the kept area is the store's versions area, keyed by pin alone, beside a history area; git tracks both by default.

Build order, from the designers' cuts (the orchestrator's to settle at dispatch): the session's read and the offer from pin vs head, which on today's store changes no meaning; the store with Python's save doors (`NotHeld`, `replaces`, both backends); retiring `same_resolver` and the re-mount, only after the store; history across reopen; Python's reads; wasm wiring. No kernel unit. (VERSIONS orchestrator)

## 2026-12-04 — Ev's answer (PR 8166)

"this sounds great!" — the design is approved as written. On the two smaller choices:
1. "my lean is 'after every action', but i could definitely imagine that not working well and needing to be reverted later". History is written as each action is taken, not at Save (the designers had all leaned at Save). AQ1 says so. If per-action writing proves costly (folder churn, a git tree that changes on every edit, write latency), going back to writing at Save is a known, sanctioned revert, and the history unit should keep the write point in one place so that revert stays small.
2. "i agree with the 'every action's state' lean". Every action's state is kept.

`design` is cleared: the build is cut into units here (VERSIONS orchestrator).

## Closed

2026-12-04. Built in six units, as weighed and ratified (PR 8166): the heads read once per session (PR 8173); the store's versions area with per-id marks and the write doors' `from`, `replaces` and `missing` (PR 8184); the memo ungated and Save writing back what the evaluation holds (PR 8217); every action persisted into the history area and reattached at a reopen (PR 8197); Python's reads, sources and in-memory store (PR 8237); a history with no folder on the in-memory store (PR 8231). A pin written into a folder is now always held, and any undo is non-destructive across a reopen. Still open, each its own row: prune and the export/compact door stay banked (AQ1 *Open*); the branch picker stays banked (GUI-6); the follow-ups filed under `work/versions/` (P2 standing of a reference whose version is gone; P3 the chooser's assemblies, nested standing, clone without cursors, the no-folder session's versions read).
