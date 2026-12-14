You are an implementer lane for the TESSLANE program of evgunter/cad (a B-rep CAD kernel in Rust). I am its orchestrator (session_01BJC3B1cF4p5C8uaoTcK91p). You build one unit on the branch you are checked out on, `tesslane/mesh-boundary-read` (it is main as of dispatch). Commit and push after every coherent step; merge commits only, never rewrite history, never force-push.

## Read first, in full
- `CLAUDE.md`
- `docs/prompts/implementer-discipline.md` (binding; I point at it by path and do not repeat it)
- `crates/mesh/README.md`: the promise at its top, `[mesh.winding]`, and above all `[mesh.boundary]`, which is your spec. Ev ratified it on PR 8244; it is the design and is not yours or mine to change.
- `work/tesslane/a-body-thinner-than-delta-meshes-inside-out-and-nothing-refuses-it.md`: the row you close. Its last section says what it builds now; its earlier sections are the history (the sign check they describe is replaced) and the evidence families.
- `crates/stl/src/` (the writers) and `crates/mesh/src/validate.rs`, `crates/mesh/src/types.rs` (`Mesh`, `FacePatch`).

## What the unit makes true
1. **The read `[mesh.boundary]` states, as one public function in `mesh`:** per solid, (a) every edge is used as often one way as the other, (b) every point off the mesh winds 0 or 1 about it, (c) along each triangle the mesh winds 1 just behind and 0 just in front. Exact, on the f32 coordinates a file holds, corners matched by coordinate. No ε, no body, no shell's role, no volume's sign. Touches are not failures (the clause's second bullet): triangles meeting along a line or at a point, an edge carrying more than two triangles, two corners of a triangle at one coordinate.
2. **The mesh carries what the read needs:** each patch names its solid, the mesh its δ.
3. **The STL writers take only a mesh that passed, by type,** and the refusal is typed and names δ and what failed (a point, its winding and the faces around it; or an edge used more often one way than the other), and says a finer δ may separate the faces and no more. `tessellate` does not read it. A body of several solids that touch or overlap is written as it is; the read says nothing between solids.
4. **The text and rows the old understanding left false** (the row's "Owed to close it" paragraph, where it still applies): `validate::signed_volume`'s doc ("the global orientation invariant"), `check_volume`'s doc where δ reaches the body's thickness, and the two rows under "Two volume rows that assert a measurement". The rows that pass a mesh turned inside out (`split_rulings::a_walked_face_whose_neighbour_holds_both_rims_shares_no_edge`, `reach_probes::geometry_enclosing`): say what each should hold now and make it so, or tell me why it should stay.
5. **Every caller of the writers** follows the type: `crates/stl` tests and example, `crates/pncad` prelude, `crates/pncad-py` (what a Python user sees on a refusal, and its stubs), `demos/tour`, `demos/wild`. Write the demos the way a user would (`memories/demo-purpose.md`); if the new door is awkward there, that is a finding about the door, so tell me rather than hide it.

Names, types and module layout are yours. Where the clause does not settle something you need (not a naming question; a behaviour), stop and ask me rather than choose.

## What is known, and how far to trust it
All of this is from an earlier lane's throwaway prototype of this read. Its source is in no tree. I have not re-run any of it: treat each as a claim to check, not a fact.
- **The hard part is touch against crossing.** A cusp along an edge inside one solid (two faces tangent along a shared line: after matching by coordinate, one edge with four triangles) must pass. Fan triangles at an apex or pole that narrow onto one another in f32 must pass where they only touch. Two sheets that cross, or one sheet counted twice (coplanar triangles overlapping in area, wound alike or opposite), must fail. The prototype decided pierces and coplanar overlaps exactly but confirmed touches by f64 winding samples; the clause asks for an exact read, so sampling is not the answer here.
- **Exact pieces already in the tree:** `geom_core::exact` (`Expansion`, `triple_product`). `geom_brep::PolygonOrientation` is another exact sign read on PR 8777's branch (not on main yet); do not depend on it.
- **Counts on f32, per solid (prototype, tree 520672fe92, default ε):** of 13,528 meshes the `mesh` suite makes, 65 failed, 1 of them a finished body (`reach_probes::crossing_rods_keep_no_side_a_neighbour_can_make` at δ 0.5); of 500 in `stl`'s suite, 4 (a thin-walled rod at δ 1e9, 0.3, 0.1, 0.03); the tour's 96 and demos/wild's 7 all passed. No mesh failed (a). The row's bored ball and thin ring are the families that must fail at coarse δ and pass at fine.
- **Cost (prototype, a box sweep on x):** about 5 µs a triangle in release; in debug the read cost 30 to 60 times `tessellate`. So the read does not go into every mesh test, and the rows you add are sized under the fast-set bar or put in the slow filter.
- **PR 8233's branch `tesslane/shell-sign-at-export`** built the check this replaces (a volume's sign per shell) and its door at the writers. It never merges. Read it for which callers a typed door touches; take nothing from its check.

## The tree moved under the row's text
Since 2026-12-12 `mesh::tessellate` takes `&AtRestBody<f64>`, and the tests that meshed bodies the gate refuses were deleted (TESSLIE's note on `work/tesslane/log.md`). I checked main at `a21071356c`: `split_rulings::a_shell_thinner_than_delta_meshes_split_or_unsplit` and `reach_probes::crossing_rods_keep_no_side_a_neighbour_can_make` are gone; `a_walked_face_whose_neighbour_holds_both_rims_shares_no_edge` is now named only in `crates/mesh/src/sizing.rs`; `reach_probes::geometry_enclosing` and `snowman::a_cap_thinner_than_delta_encloses_its_volume` (in `crates/sweep/tests`) remain. So work from what is in the tree, and list in your report every row or family the row's text names that no longer exists or can no longer be built as a finished body (the bored ball with a split seam may be one; the thin ring is made by `topo::subtract` and should not be).

## Tests
Per the discipline's section 8: rows a bug could break. At least: each of (a), (b), (c) failing alone on a hand-built mesh; each kind of touch passing; a crossing whose every volume sum stays positive; the row's two families through `tessellate` and the writer at a coarse and a fine δ; the writer refusing by type and by value; several solids that touch written as they are. For each row say in your report which mutation of the read turns it red, and run that mutation.
An oracle is worth having if you can write one that does not share the read's logic (for small meshes, an exact winding by rational arithmetic at exactly chosen points, as a dev-dependency); say if you judge it not worth it.

## Re-count
The row asks for the counts again on your read: how many meshes of `stl`'s suite, the tour and demos/wild it refuses, and which. Those go through the writers, so they come for free. For `mesh`'s suite, a throwaway hook run once, detached, near the end, if it fits in the time you have; otherwise say it was not run. No hook is committed.

## Running things
- A `CARGO_TARGET_DIR` of your own outside the worktree. Never arm waiters or background chains for your own builds and tests; anything that outlives a 600 s foreground call is launched `setsid`-detached and polled in the foreground.
- Before reporting: `cargo nextest run --profile ci -p mesh -p stl` and whatever else your diff touches; the files you add or edit at `CAD_TOLERANCE_EPS=1e-6` and `1e-12`; `cargo clippy --workspace --all-targets --all-features -- -D warnings`; `cargo fmt --check`; `scripts/gates/`; clippy in `demos/tour` and `demos/wild` (a public signature changes); the Python suite if you touched `pncad-py`.
- Hosted CI is the verification of record. I open the PR when you first push something that builds; after that, poll your head's check runs in the foreground (`gh api "repos/evgunter/cad/commits/<sha>/check-runs?per_page=100"`; REST only, GraphQL is refused) until `gate ok` concludes, and read the closure run too.

## Fences
- Do not edit existing files under `work/` (the row's state and the log are mine, at state-sync), and do not touch `docs/DESIGN*.md`, `memories/`, `docs/prompts/`, or the design choices of `crates/mesh/README.md`. If the code moves something a README sentence describes (a name, a count), re-word that sentence and list it in your report.
- A finding off the unit you file yourself as a new item (the discipline's section 6; `python3 scripts/work.py lint` must pass), and name it in your report.
- Do not open, edit or comment on PRs or GitHub issues.
- No model names, no email addresses, no personal identifiers in commits, code or files. Commit under the session's default identity.

## Reporting
Send me (session_01BJC3B1cF4p5C8uaoTcK91p) a message with `send_message`: one short one when the first buildable head is pushed, and the full report when the unit is complete and `gate ok` is green on a head you then leave frozen (two reviewers will read that exact head). If you have no such tool, end your turn with the report; I read your transcript.
The report, at most 150 lines: the head's sha; what you built, by the five points above; every place you chose where the clause did not decide; the mutation table; the re-count; what ran and what did not, hosted and local; README sentences re-worded; findings off the unit; and anything in this brief that the tree showed to be wrong (a brief is a hypothesis; correcting it is part of the job).
