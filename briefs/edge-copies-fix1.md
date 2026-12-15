# edge-copies: fix pass 1 (PR 9340, review of 9239c4e511)

The review's findings are summarised below. Its file:line citations are on the probe branch's head. Probe branch: `heldrecords/review-edge-copies-a3f91c` (commit 1af478ac2). The mutant is `REVIEW_DROP` in `chord_join.rs`.

My rulings:

**M1 (MAJOR): a fix, not a fork.**
- `Sides::lineage` (finish.rs:661–687) counts a copy chord that bounds a divided face's piece as minted in that face's division. A missing copy row therefore still passes `accounted`, and 18 of 72 splits accept a split with every copy row dropped.
- The ratified text separates the two cases. A divided cell lists "its pieces and the cells the op minted between them". A cut "states each copy where it mints it", and "the cell is held by each copy". A copy is stated as a copy. It is not a cell minted between a face's pieces.
- So a chord that stands in for an edge lying in the plane is named only by its copy row, never by a face division's minted list. Either keep it out of `face_fragments`' minted chords, or have the lineage subtract the copy-standing chords from what a division names. Choose whichever keeps one read.
- A dropped row must then refuse `CellUnstated` for every row. Show this with the mutant on every copy row of the cube x=y pin, the figure-eight, the keel ring and slit, and the 18 accepted splits (13 tests).
- Make the keel's `Tree::slit` `unreachable!` either unreachable in fact or a typed refusal. A missing row must not reach it as a panic.
- Rewrite `every_cell_accounted` so it drops each row in turn, not only the `lone` one.
- If keeping copy chords out of the division breaks something the ratified text needs, stop and tell me. Don't work around it.

**m1 (MINOR): disclose it and file it.**
- Retiring `shared_segments` stops the split from recording two distinct operand edges on one line on one side, as at a straight pinch. 9330 licenses this, since the operand's record backs the pair.
- Say so in the PR body.
- Add the record-less-pinch operands, with the review's two-bricks probe, to the tier 3′ gate row's blocker population. Pin that probe at today's verdict, tier 3 ok, with a name that says what tier 3′ will refuse.

**m2 (MINOR):** complete the coupled-seams list from `python3 scripts/work.py territory`.

**Notes:**
- n1: correct the body. The closed-edge ring is the Boolean's lane only.
- n2: one line in the body.
- n3: correct the P3 row's "no fixture was found".
- n4: one line in the body.
- n5: re-probe the frozen head after this pass, slow set, base vs head. Run sweep at 1e-12 in two halves as before.
- n6, n7: one line each in the body. If n7's none-dropped-over-in-plane case is reachable once M1 is fixed, pin it.

**Style:**
- Fold `holds` into one helper shared with boolean/records.rs:373 and ops.rs:612.
- Make `edge_pairs` read the lineage's `held`.
- Build `Sides::lineage` once per split.
- Fix the doc mismatches: `CopiedEdge`, the keel pin's "red is Unmapped", the stale prose, and the `review_4996_r2_probes.rs:99` loosening.
- For the curved-piece `CopiedEdge.margin = None` question: if you can reach it, pin it; if you can't, say so.

Review numbers to check against: 862 corpus splits (836 identical pair records, 24 order-only, 2 content); topo 865 splits accounted ok at default and at 1e-12; sweep split subset 7,823 ok; 26,919 one-chord joins, all with stands_in; per-split mutant table: of 72 splits with every row dropped, 34 CellUnstated, 20 Tree::slit panic, 18 accepted.

Then merge main and push. Report to session_01BJC3B4hMz7j6aCEF4MEnj2 with the head, a per-finding disposition and the measurement. Do not merge.

