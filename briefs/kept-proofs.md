**Branch:** `ux/kept-proofs`, from `ux/checks-off-the-window` (merge that in when it moves, and main once it has landed). **Row (P1):** `work/ux/the-coincidence-door-proves-everything-again-after-every-edit.md`, which this lane filed. Take it: `branch: ux/kept-proofs`, `status: dispatched`.

After any edit the coincidence row stays pending for as long as all of its proofs take, though the edit changed nothing that they read.

**What must be true.**
- An edit that changes nothing a row reads leaves that row's settled answer standing. The badge does not go to pending for it, and a report with nothing left to prove never says pending at all.
- An edit that changes what some rows read proves those rows again and no others.
- **A kept answer is the answer the door would give now.** This is the whole risk of the unit: a wrong reuse is a false verdict that nobody sees. So the comparison is of what the proof *read*, as it was written, and by equality. A hash alone, an `f64` value or a node id does not stand in for it.

**How: yours to design, within this.**
- What a proof read is *recorded while it runs*, and not predicted by a second walk that has to be kept in step with the first. A read that nobody records has to be impossible, or be caught by a test that makes one. PR 9873 made the door replay only what its rows read; start from what it holds (`reads_of`, `prove`).
- Think of everything that reaches a verdict: the cone of nodes as written, the variables and what they are defined by, the stated mates, the ε and the scale, the row's own names, the rung that was tried first, a cancelled run, a budget that ran out. A verdict that depends on a budget is not kept as though it did not.
- What a row *says* (names, labels) may change when its verdict does not. Say it from the document of now.
- Whether to keep each row's answer or the replay's node values is open. If one row per landing is asked again for a reason that keeping node values would cure, say so with a measurement and file it.
- An undo back to a document that was proved is the ordinary case, not a special one. Say what bounds what is kept.

**Tests.** A differential one carries the unit: random edits over documents with coincidence rows, the kept answer against a door with nothing kept, equal at every step (the ignored, long one and a short one in the fast set). And one row for each thing in the list above, red when that thing is left out of the comparison.

**Measure** the row's two documents before and after, after an edit beside the rows and after one that a row reads. Give the first proof's cost too: recording must not make it dearer by more than a few percent.

It touches what two open units write: `ux/crossing-read-back` (PR 10277, which rows the kernel hands up) and `ux/copys-names-on-delete` (PR 10367, names). Neither changes `coincide.rs` much; merge main as they land.

**Review:** this is one where a mistake is silent, so it gets two full reviews. Keep the PR a draft and list the claims to break.
