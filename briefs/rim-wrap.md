# Lane `heldrecords/rim-wrap` — a rim whose vertex lies on a wrap edge divides its face

Row: `work/heldrecords/a-rim-whose-vertex-lies-on-a-wrap-edge-refuses-shared.md` (P1, M). Read it whole, both dated sections included. It blocks INSIDE's P1 `work/inside/a-tube-touching-a-ball-from-inside-along-its-rim-refuses-the-extent-scan.md`; read that too.

Branch `heldrecords/rim-wrap` off `origin/main`; PR base `main`.

**The finding.** A rim vertex on a face's wrap edge joins a vertex the face's loop passes twice. On main, some poses refuse `EndOnBoundary` (`boolean/slit.rs` `touches_boundary_between`) and some still refuse `Shared` (`part`'s second joint finds the end already fused). Pinned in `crates/sweep/tests/a_closed_rider_lying_in_a_face.rs` `a_rim_whose_vertex_lies_on_a_wrap_edge_refuses_there` and `::a_rim_on_a_sphere_divides_its_face`.

Owed:
1. Re-measure every pose the row names on main first (each one's refusal today). Report a premise that has moved.
2. "Done when", as the row states it: the face divides there, and each copy of the end is parted or joined at the pass of the loop on its own side. Find where the class starts. If it is the wrap edge's two passes being one vertex to `part_riders`/`joined`, fix it there, not by special-casing `Shared`. The `EndOnBoundary` refusals are the same configuration read earlier; they build too, or you say what distinguishes them.
3. The rows build at their closed forms with tiers 3 and 3′ at three ε, or meet `PartsTouch` where the result parts into pieces (the torus less the puck: `∩ = 13.381483883`). Re-pin the two tests to what now holds, and the INSIDE row's `ball ∖ tube` if it builds. Then unpark that row with a dated note, or say what still holds it.
4. **A parallel lane** (`heldrecords/output-merge`) reorders the Boolean's output stages in `boolean/ops.rs` (merge vs parting). Stay in `slit.rs`. If you need `ops.rs`, say so to the orchestrator before changing it.
5. Evidence: the bar in `briefs/common.md` against the merge base. Hosted `probe.yml` for the topo, sweep and editor-core ci profile at default ε and 1e-12. You may push `heldrecords/rim-wrap-base`.
6. Report: head sha, the premise re-measure, the fix's site, the per-test diff at both ε, `gate ok`. Do not merge.

Review tier: single FULL review (Opus 5.5; Fable is unavailable this sitting and the user asked for Opus throughout). The reason: it changes the parting's topology surgery.

Standing rules: `briefs/common.md` on this branch.
