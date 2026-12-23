---
id: the-landing-door-replays-nodes-its-asking-rows-do-not-read
kind: issue
title: The coincidence door replays the whole document at each landing that asks it, whatever the asking rows read
status: closed
closed: 2026-12-23
opened: 2026-12-22
priority: P2
cost: E
branch: ux/door-cone
pr: 9873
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

## Closed (2026-12-23, UX's certify-cone lane)

Landed on `ux/door-cone`: `coincide::replay::rungs` replays through `evaluate_reads`.

**A proof does read outside its row's own cone.** An at-rest row stands under its first copy's placement, which reads nothing of the second copy's. So the nodes replayed are every node an asking row names (the operations its cells were taken in through, the profile its heading is read off and, for a row not at rest, the node that decided it) and what those read (`replay::reads_of`). The replay is read only through `ReadEvaluation`'s checked reads, so a node the rule left out stops the door with a panic wherever a proof reads it.

**What else is replayed changes no answer.** A variable's symbol is keyed by its document and its id, an opaque value's name by its node and its place there, and an atom by a hash of what it is an atom of. None counts over the session. Only the member budget is shared by the whole document, so a row that ran out of it because of a family no row reads is now answered. That needs a door given a smaller budget than the run had, which the viewer and Python never do: at one budget the run stops at the family and decides no row after it.

**Compared**: both replays were run at every call of the door in the default test set and in most of the slow set. 693 calls from 150 tests, 3180 rows, 587 of the calls replaying fewer nodes, and no answer different, reason and recourse included. The review compared over 960 calls and about 5800 rows on its own, with the same result.

**Measured**, release, native, one thread, the block mirrored across its own face, each landing's whole replay beside its narrowed one:

| Beside the mirror | Nodes, whole and now | Door, whole and now |
|---|---|---|
| nothing | 4, 4 | 0.40 s, 0.41 s |
| a fillet | 5, 4 | 7.2 s, 0.50 s |
| a fillet, a chamfer and a shell | 7, 4 | 5.9 to 7.3 s, 0.34 to 0.44 s |

Pinned by `door_reads.rs`, in nodes and not in time, and by `door_reads_review.rs`, which asks each row alone and beside every other.
