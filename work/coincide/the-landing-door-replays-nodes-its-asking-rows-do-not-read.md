---
id: the-landing-door-replays-nodes-its-asking-rows-do-not-read
kind: issue
title: The coincidence door replays the whole document at each landing that asks it, whatever the asking rows read
status: open
opened: 2026-12-22
priority: P3
cost: E
---

Found by the sweep of `ux/certify-cone` for whole-document evaluations handed no earlier run.

`coincide::prove` replays the document at `Sym` at the first row that asks (`crates/editor-core/src/coincide/replay.rs:221`, `evaluate(doc, None, ..)`). The rows it then proves sit on the nodes in its `nodes` argument, and a node no asking row reads is replayed for nothing. An earlier replay cannot be reused, because a symbolic session's values do not outlive it, so narrowing the schedule is the saving that is left.

`editor_core::evaluate_reads` evaluates a set of nodes and what they read. It serves the certify job for the same reason.

In the browser build this runs in the frame that lands an edit (`the-wasm-viewer-runs-the-door-inside-the-landing-pump`), and Python pays it per call (`python-coincidences-replays-the-document-per-node`).

Not checked: whether a proof reads a node outside its row's own upstream cone. Check that before narrowing.

Done when a landing whose asking rows read part of the document replays that part.
