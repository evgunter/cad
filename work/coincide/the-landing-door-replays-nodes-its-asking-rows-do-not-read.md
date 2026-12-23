---
id: the-landing-door-replays-nodes-its-asking-rows-do-not-read
kind: issue
title: The coincidence door replays the whole document at each landing that asks it, whatever the asking rows read
status: open
opened: 2026-12-22
priority: P2
cost: E
---

Found by the sweep of `ux/certify-cone` for whole-document evaluations handed no earlier run.

`coincide::prove` replays the document at `Sym` at the first row that asks (`crates/editor-core/src/coincide/replay.rs:221`, `evaluate(doc, None, ..)`). The rows it then proves sit on the nodes in its `nodes` argument, and a node no asking row reads is replayed for nothing. An earlier replay cannot be reused, because a symbolic session's values do not outlive it, so narrowing the schedule is the saving that is left.

`editor_core::evaluate_reads` evaluates a set of nodes and what they read. It serves the certify job for the same reason.

In the browser build this runs in the frame that lands an edit (`the-wasm-viewer-runs-the-door-inside-the-landing-pump`), and Python pays it per call (`python-coincidences-replays-the-document-per-node`).

Not checked: whether a proof reads a node outside its row's own upstream cone. Check that before narrowing.

Done when a landing whose asking rows read part of the document replays that part.

## Measured on 2026-12-22

`node_labels::every_creation_labelled_is_one_undo_whatever_door_commits_it`, each sampled creation landing three times, with the libraries at opt level 1:

| Document after | Each sample takes |
|---|---|
| about 20 nodes, before a mirror | up to 0.2 s |
| a mirror of a block across its own face | 1.4 s |
| the same, and a fillet, a chamfer and a shell of that block, which no asking row reads | 12.5 to 14 s, on every later sample, a new datum's included |

Ten stack samples of ten were in the door's replay, seven of them in the fillet. The mirror's rows are the ones that ask (`a-mirror-across-its-own-face-reports-unproven-coincidences`). In the browser build the page stops for that long, scaled to its build, at every landing.

The test now takes its mirrors on a scene of their own, so it no longer shows this.
