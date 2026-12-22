**Branch:** `ux/certify-cone`. **Row (P2, worked now because it slows every viewer lane):** `work/ux/a-clearance-assertion-re-evaluates-the-whole-document-on-every-edit.md`, on `origin/ux/orchestrator`. Take it with `git checkout origin/ux/orchestrator -- <path>`.

The row has the finding, the measurements and where the code is. Check them before you build on them.

- **The end state:** a clearance assertion costs what the clearance costs. The certify job evaluates only the nodes its clearance assertions read, and reuses the last certified evaluation for whatever an edit did not touch.
- **Look first for what is already there.** The ordinary run reuses an earlier evaluation, and `evaluate` takes one as an argument (`None` here). Something may already evaluate a node's cone. Use those; do not write a second memo or a second walk over what a node reads.
- **Reuse must be sound.** A certified verdict that rides on a stale node is a live wrong answer. State what makes a reused node valid at interval (the document, the tolerance, the resolver's parts), and test it: change a value the assertion reads, one it does not read, a part's file and the tolerance, and compare each answer with a run from nothing.
- **Canceled runs.** An edit cancels a run half way. Say what the next one may reuse of it.
- **The browser build** runs this on its only thread. Measure how long a page now stops after an edit that the assertion does not read, before and after, on a document like the test's. If it is still long when the edit is one the assertion does read, say so in the row; do not build a second mechanism for it here.
- **The test** `node_labels::every_creation_labelled_is_one_undo_whatever_door_commits_it` is the measure: give its time before and after, in the nightly's build and in a plain debug build. Keep what it proves. Only if it is still slow, move its clearance sample to a scene of its own.
- `crates/pncad/src/analysis.rs` is PYDOOR's ground and `editor-core`'s evaluation has owners. Run `python3 scripts/work.py territory --base origin/main` and announce the overlap in the PR body.
