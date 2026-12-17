# EMBEDCORNER: horn-beside-vertex (implementer brief)

- **Branch:** `embedcorner/horn-beside-vertex`, from `origin/main` (`8bb750d9d5` or later).
- **Common terms:** `briefs/duet-common.md` is binding.
- **Review tier: DUAL, letter M.** A horn read beside its vertex certifies the pair.

**Unit:** `work/embedcorner/a-concave-crease-between-a-cylinder-and-a-plane-beside-a-seams-vertex-refuses-departure.md` (P0, M). Read it whole, especially "Traced by `embedchart/concave-crease`".
- On the plane `10v3` of `verbs_germarms::a_bar_tangent_to_the_wall_answers_at_its_closed_forms` (pipe ∪ bar), the line `12v5` ends at `14v1` where the arc `13v3` leaves it tangent and doubles back: a horn. Cells beside the horn hold the line and the arc with the vertex about `6e-6` off and not in reach. Each is `Local(None)` via `present_curved_as` → `graph` → `graph_read` → `line_onward`, which is `Structural` at `14v1` because a horn's line does not advance onward.
- The cylinder's partner cell in the vertex's column presents `Past(YHi, 13v3)`; one column left it presents `Side` and the pair certifies.

**Read first:** the closed rows `a-plane-horn-at-one-tied-end-is-read-from-its-line` and `a-cell-holding-two-converging-walls-is-left-to-a-smaller-cell-that-never-comes` (git history if gone), and the parked `a-plane-cell-where-a-line-and-an-arc-leave-a-vertex-tangent-is-presented-by-no-reading-on-the-departure-path`: say whether your exit is that row's. EMBEDCHART's trace `origin/embedchart/concave-crease-measure` (`149da776e4`, `CC_TRACE=<face>`) is yours to port into `embedcorner/horn-beside-vertex-measure`.

**Witness** (gate-only): the test above, refused `Uncertified { 4v1, 10v3, Edge(13v3), Departure }` on main merged with `origin/embedgate/gate`, `--profile ci`, at the depth floor. Untraced and to report on: its second body (`Uncertified { 1v1, 10v7, Edge(32v1), Departure }`; the sibling lane `lens-one-vertex` reads whether that one is the one-vertex lens) and the 30 editor-core readings named in the row's Finding (`intent_s6_d_tangency.rs`, `intent_s6_e_traced_on_a_face.rs`), via their own probe, never a local `editor-core` all-test build. A `topo` body row of the horn-beside-its-vertex shape is owed, so the reading is pinned on main.

**Guards to pin**: every guard your soundness argument rests on, each with a mutant and a red row. Likely candidates (check them, do not take them on my word): the horn's two edges read as one wall pair only where the vertex is decided beside the cell, not merely near; which side the arc doubles back to, read from tier 3's tie and never an angle; the partner's `Past` signed only where it is the horn's own wall.
