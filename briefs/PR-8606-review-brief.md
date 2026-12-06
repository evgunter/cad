You are a REVIEWER lane on a Rust B-rep CAD kernel (repository evgunter/cad), running in your own cloud session and container. You are NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the TESSLANE orchestrator, session `session_01BJC3B1cF4p5C8uaoTcK91p`.

Read `CLAUDE.md`, then `docs/prompts/reviewer-style-lane.md` IN FULL (the standing second half of every review; it binds you), then `memories/review-and-dependency-policy.md` and `memories/output-stability-as-justification.md`.

This is a FULL review: explicit claims to falsify, alongside the style lane. The claims below are the dispatcher's hypotheses about the change; check them against the tree before you build on them. Correcting the dispatcher is this lane working, not a malfunction.

Do not fetch or read any branch under `analysis/`. Of pull request 8606 read the description and the check runs only, and read no other pull request's thread.

## What to review

Pull request evgunter/cad#8606, branch `tesslane/pole-least-count`, at the FROZEN HEAD `b1dd52a4014325c296ddb1697ed07751312768d7`: `git fetch origin tesslane/pole-least-count main && git checkout --detach b1dd52a4014325c296ddb1697ed07751312768d7`. The unit is `git diff origin/main...b1dd52a4014325c296ddb1697ed07751312768d7`: one function and two tests in `crates/mesh/src/trimmed.rs`, and the item `work/tesslane/the-chart-lanes-pole-guard-doubles-its-columns-where-one-more-clears-it.md` (read all of it).

Background, with the terms defined. `mesh::tessellate` meshes each face of a solid within δ, the chordal tolerance. A curved face that is not a rectangle of its chart goes to the chart lane (`mesh::trimmed`), which lays a lattice of columns (constant `u`) and rows over the face's trim box and triangulates the boundary polygon with it. A mesh vertex can sit at two places of the chart: a pole's copies along a pole side, or a seam vertex met from both sides a period apart. If exactly one lattice column falls strictly between two such copies, the triangulation can close a non-manifold fan there (issue #678; `curved::pole_columns` carries the argument). `trimmed::repeat_columns` is the guard: handed a column count `nu`, it returns a count at which no such pair has exactly one column between. Until this unit it doubled `nu` until the guard cleared; the unit makes it step by one, so it returns the LEAST clearing count at or above `nu`. The other curved lane's guard (`curved::pole_columns`) already takes the least count. `crates/mesh/README.md` `[mesh.sizing]` is the page that says the lattice is as coarse as its bound allows.

## Claims to falsify

1. **The returned count clears the guard.** For every polygon and box `repeat_columns` can be handed, the count it returns leaves no mesh id held at two chart places with exactly one lattice column strictly between two of its `u`s, under the same reading of "between" the triangulation's failure needs (check the column positions the guard reads against the positions the lattice actually lays: same count, same box, same endpoints, same strictness).
2. **It is the least.** No count at or above the one handed in and below the one returned clears the guard.
3. **It ends, and nothing that meshed refuses.** The loop terminates for every input that terminated under doubling, within `ceil_count`'s cap; a face that meshed under doubling does not now refuse, fold or panic; and the number of steps the loop can take is not a cost anyone would notice (say how many it can take at the worst, and whether each step's work is bounded).
4. **Nothing on main moves, and the rows pin the contract.** The pull request says the guard raises no count on any face main meshes today, so no golden, budget row or frame moves. Falsify it: find a face the chart lane takes on main (a suite fixture, a tour scene, or one you build through the public API) where the guard fires. Then the tests: does `repeat_columns_answers_the_least_count_that_clears` go red under doubling, under a step of two, under an off-by-one in "between", and under a guard that returns its input? Does `repeat_columns_holds_every_pole_side` still pin anything the first row does not?
5. **The docs say what the code does.** The function's doc, the tests' docs and the item file, each sentence held against the tree; the `[mesh.sizing]` page against the function (does any sentence of the page now describe the old behaviour, or was any already false?).
6. **Anything not named above.** The claims are the dispatcher's guess at where the risk is.

## How to work

- This container is yours alone; build freely (`-p mesh`). Execute wherever a claim can be run: probes, mutants. Say in the report what you executed. Keep your target directory outside the checkout.
- Foreground rule, both halves: never arm waiters or background chains and never end your turn with a job running; a job that could outlive a 600 s foreground call is launched detached (`setsid`) with output to a file and its PID recorded, then polled in the foreground.
- **Send a MAJOR the moment it is demonstrated**, with the source that shows it, in a message of its own. This is a small unit: aim to report within about 45 minutes.
- Commit nothing, push nothing, open no pull request and post no GitHub comment. If you write a test worth keeping, give it in the report.
- **Your report does not name your model or vendor**, and neither does anything else you write. No email addresses or personal identifiers.

## Report

Send your report to the orchestrator with the `send_message` tool of the claude-code-remote server (load it with ToolSearch if it is deferred), `session_id` `session_01BJC3B1cF4p5C8uaoTcK91p`, then end your turn. The report, at most 100 lines:

- **Verdict**, one of: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- **Each claim**: held / falsified / corrected, with what you ran.
- **Findings** as MAJOR / MINOR / NOTE, each with file and name (a line may ride along), each marked DEMONSTRATED (a red probe, a mutant gone red, a measured wrong value) or BY-INSPECTION.
- **`## Style`**: per `reviewer-style-lane.md` §3, every finding with `sure` / `likely` / `unsure`, no proposed fixes, and the list of questions you actually exercised.
- What you executed, and what you read only.
