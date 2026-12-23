# PR 9825: meeting main's new end rule, and one walk for a run

Your fix 2 at `f7c35c582` is read and accepted as it stands. It cannot merge: main landed PR 9953 (11:12Z), PR 9799 and PR 9850 this morning, and four files conflict (`carrier_distance.rs`, `slack_end_rows.rs`, `torus_ring_rows.rs`, `revalue_corpus.rs`). This replaces nothing in fix 2; do both parts without stopping between them.

## 1. The merge

- **The ends.** PR 9953 asks the span's end first too, as one question (`curve_face_end_run_off`), over `Run { root, end }`. Take main's form whole, its record rules and its docs of the ends included. Your end order and its comment in `cross.rs` go.
- **The torus counts and the revalue counts.** Main has re-pinned or restored all of them. Take main's numbers and docs, `cut_cylinder`'s included. If a row then moves under part 2, say which decision moved it before you pin.
- **What this PR still changes** after that: the walk of the pieces, its rows in `slack_end_rows.rs`, the mesh digests, the `review_s2_probe` tail, and the items. Close each of the four rows' items if its row is green on the merged head, whoever made it so, and say who.
- **PR 9793 (SPLICE)** rewrites the same function's answer for an end in the gap, and is close to landing. Fetch main again just before you push. If it is in, merge it too: its rule for what an uncertified run means stands, and yours for how the pieces are walked.

## 2. One walk, not two

PR 9799 added `carrier_distance::between`, which walks the same pieces with the same bounds to answer nearly the same question: on throughout, a point off, or neither. It is depth first on the same 64 pieces, so it has the fault you fixed: which end the run is given from can decide whether it finds the point that is off before its budget ends. And its doc says the end rule "stops at the first middle in the gap", which your walk makes false.

Write the walk once and have both callers read its answer.
- **Order:** yours, widest level first, a level whole or not at all.
- **A piece:** `between`'s three rules, which are better than halving every gap piece. A piece within the zero throughout settles. A piece whose middle is in the gap and which the bound holds within the escalation throughout settles as in the gap, since no point of it can be decided off. A middle decided off ends the walk.
- **Answer:** on; off; or neither, with the first gap reading on the widest level that has one, or none.
- Each caller keeps what is its own: the ends and what a gap end means for the end rule, the cone's reach for `between`, and each one's rule for what stays on the record. Keep the two enums unless one plainly becomes the other's copy.
- If you find a caller that needs the two walks to differ, stop there and tell me what it is, with the pose.

## 3. Rows and counts

- Re-take your count table's "after" column on the new walk, for the end rule, and the same measure for `between` before and after. A run that read off or on before must read the same after; list any that does not.
- One row for `between`: a run it reads differently from its two ends on main, reading `Leaves` from both here. If a search of a few minutes finds none, say so and add no row.
- The mutants that matter: depth-first order; a gap piece settled without the bound; a gap piece's settling forgotten, so the run reads on.

## 4. Runs

The code changes, so the slow sets on `5242103978` no longer stand. Run them in **release**, where they finish: PR 10017's lane took `topo`, `geom-brep` and `sweep` whole that way on a box like yours (its body lists its reds). Split them and run at most what the box holds at once.
- At the default ε: `geom-brep`, `topo` and `sweep`, slow sets included, to the end. Name every red and the open item that holds it. A red with no item is run on main before you call it main's. "The log names no other four" is not an answer this time.
- At 1e-6 and 1e-12: `curve_face`, the revalue rows, the torus rows.
- clippy, fmt, `run-gates.sh`, `work.py lint`.

Then rewrite the PR body to what the PR now is: rows 2 and 3 are main's, in a line each. Push once and send me the head, the counts, every red with its owner, and at most 20 lines. The first reviewer reads part 2; I read the rest.
