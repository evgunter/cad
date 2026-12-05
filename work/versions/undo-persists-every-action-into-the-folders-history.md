---
id: undo-persists-every-action-into-the-folders-history
kind: unit
title: The session writes each action's history node and state into the store as it is taken, and a reopen attaches undo at the head's node
status: closed
closed: 2026-12-04
branch: versions/undo-persists-history
pr: 8197
opened: 2026-12-03
priority: P0
cost: H
parent: the-store-keeps-every-version-and-history-undoes-without-destroying
---


Unit 4 of the build cut from the X row (ASSEMBLY AQ1's history bullet and GQ3, as ratified on PR 8166). Letter H; review tier DUAL. Dispatched during the Fable outage of 2026-12-04 (Ev: proceed on Opus): implementer Opus, no draw, no model-compare row.

Owner: `viewer::history`, with the store's history-area API from unit 2.

- **Per action** (Ev, PR 8166: "after every action", with the caveat that it may need reverting to write at Save): each action's history node (document id, parent node, pin; named by its own hash; no clock, no edits) and its state are written into the history area as the action is taken. Keep the write point in ONE place, so going back to writing at Save is a small change.
- `viewer::history` becomes a view over the store's nodes plus nothing else in memory beyond a cache, with old states loaded lazily. Every action's state is kept (Ev).
- Reopen attaches at the head's node through a local, git-ignored cursor file per document (the one ignore entry the store writes); with no usable cursor, the one node holding the head's pin, else the smallest node id; a head the store has never seen starts a new root.
- A fork (save as a new document) copies its nodes under the new id, sharing versions (DI4).
- Fix on the way: `history.rs`'s "ends at an open", `persist/mod.rs`'s "no edit history is written".

After the store unit; may run beside the session-gate unit. Measure and report the per-action write cost (latency and bytes per action on a tour document): it is the number Ev's caveat turns on.

- **History naming is this unit's to set** (unit 2's review, PR 8184). Unit 2's `Area::path` types an entry as a `ContentPin`, but AQ1 names a history node by its own hash, so states and nodes would share `history/<hex>` with nothing in the name telling them apart. This unit sets that naming and may change the `Area` API to fit. A subdirectory split (`history/nodes/<hash>` beside `history/states/<pin>`) would keep the two kinds apart in the name, and is worth taking before any store holds history, since after that a change of naming is a migration. The store's `format` file (`pncad-store 1 sha256`) is what such a change bumps.

## Closed

2026-12-04, PR 8197. Each action writes its history node (`history/nodes/<id>/<node>`, named by the hash of its bytes) and, where neither area holds it, its state (`history/states/<pin>`, which a save that makes it a version removes); `cursors/<id>` (git-ignored by the store's own `.gitignore`) names the head's node, and a reopen attaches there, so undo reaches past the open. A fork or a save elsewhere copies the history under the target id before the head. Opening never depends on the history (a store of another format or a bad node opens the head with a typed notice), and an action whose history the folder cannot keep lands unwritten with a notice. Per-action cost on hosted CI, release: about 15 ms on the tour die (serialising), about 1 ms on `die_tool`; one whole state per action. Dual review (two Opus reviewers, the Fable outage) plus a fix pass off their union; the orchestrator confirmed the cursor and order rows with mutants (runs 47401629145, 47401607534). Dispatched during the outage: no model-compare row.
