You are an IMPLEMENTER lane on a Rust B-rep CAD kernel (repository evgunter/cad), running in your own cloud session and container. You are NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the TESSLANE orchestrator, session `session_01BJC3B1cF4p5C8uaoTcK91p`.

Read, in full, before you start: `CLAUDE.md`; `docs/prompts/implementer-discipline.md` (binding); `crates/mesh/README.md` (`[mesh.winding]`, `[mesh.sizing]`); and your unit's item, `work/tesslane/the-fold-census-reads-its-normal-off-the-triangles-patch-on-a-thin-tube.md` (all of it: it is the spec).

## The unit

Branch `tesslane/fold-read` (it exists, at main). The item's "The fix" is the task: one read of a triangle's winding against its surface, at the image of the triangle's chart centroid, owned once in `validate`, called by `trimmed.rs`'s emit pass, its ruled walk and `join::held`; no reader hands a flat centroid to the carrier. The item's statement of the cause was measured by another lane on a branch that does not merge (`tesslane/rectangle-measure`, `measure/rectangle-lanes/thin-torus.md`; its `CAD_MEASURE_FOLD_READ=chart` switch is a prototype of the read on the emit pass only). Read it for the evidence; none of its code is the unit.

The item is a hypothesis about the tree, as every brief is. Reproduce the misread first (`review_m2_pr6_errors`'s `extreme_torus`, a half-tube face, δ 3 to 0.18), from the payload and the raising site, before you change anything; if what you measure differs from the item, say so at once, in a message of its own, and correct the item in your branch.

What the read must hold, each with a row that goes red when it does not:

- a folded triangle still reads folded, on every analytic chart, under either face sense;
- a triangle with a corner at a pole or an apex (the corner's chart `u` is a copy's) and a triangle across a seam (copies a period apart) are read at their own patch;
- the thin torus meshes at δ 3, 1.4, 0.7, 0.35 and 0.18 at the counts the item gives, or at the counts you measure with the reason for the difference.

Two open ends the item names, yours to close: why the old lane's inward-reading triangles pass `join::held` on that body today (did `held` not run on them, or not refuse them?), and whether any reader outside `mesh` hands an off-surface point to `geom_brep::implicit_outward_normal` to decide a triangle's or a facet's side (sweep for the SHAPE, list every hit with its disposition; a hit on another program's ground is filed on its slate, not fixed).

If the chart-centroid read turns out wrong for a reason the item did not see (a chart where the centroid of the copies is not in the triangle's patch, say), stop and send the finding with your recommendation; do not build a second read beside the first.

## How to work

- This container is yours alone. Keep your target directory outside the checkout. Foreground rule, both halves: never arm waiters or background chains for your own builds or tests, and never end your turn with a job running; a job that could outlive a 600 s foreground call is launched detached (`setsid`) with output to a file and its PID recorded, then polled in the foreground.
- Commit and push to `tesslane/fold-read` after every coherent step. Another lane (unit 6, `tesslane/rectangle-faces`) stacks on this branch and merges it as you push: push the read itself as early as it stands, and never rewrite history.
- Hosted CI is the verification of record, and it needs a pull request, which the orchestrator opens: when your first coherent push is up, send one line saying so, and carry on. After that, poll the head's check runs yourself (`gh api "repos/evgunter/cad/commits/<sha>/check-runs?per_page=100"`; `gate ok` is the one to wait for) in the foreground. Do not open a pull request or post a GitHub comment yourself. `gh` porcelain is refused here; use `gh api` REST only.
- What moves is evidence, not a cost: a golden, a budget row or a frame that changes is re-baselined and listed with why. If you expect frames to move, push a commit whose subject contains `[render]`.
- No model or vendor name, email address or personal identifier in anything you write to the repository.

## Report

When the branch is green on hosted CI, send your report to the orchestrator with the `send_message` tool of the claude-code-remote server (load it with ToolSearch if it is deferred), `session_id` `session_01BJC3B1cF4p5C8uaoTcK91p`, then end your turn. At most 150 lines: the head; what you measured before the change; what you built; every row, golden, budget row and frame that moved, by how much; the sweep's hit list and blind spot; rows you filed; what you ran; anything you are unsure of; and the pull request's description, ready to paste. Send a blocking question the moment you have one rather than at the end.
