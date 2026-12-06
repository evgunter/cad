You are an IMPLEMENTER lane on a Rust B-rep CAD kernel (repository evgunter/cad), running in your own cloud session and container. You are NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the TESSLANE orchestrator, session `session_01BJC3B1cF4p5C8uaoTcK91p`.

Read, in full, before you start: `CLAUDE.md`; `docs/prompts/implementer-discipline.md` (binding); `crates/mesh/README.md` (the whole page); `work/tesslane/plan.md` ("The chart lane", with "The page and the lanes"); your unit's item, `work/tesslane/rectangle-faces-move-to-the-chart-lane.md` (all of it: "What it is" and "Acceptance" are the spec, the measurement is the evidence); the three rows it names as conditions (`a-thin-lemon-rectangle-on-the-chart-lane-leaves-a-chord-segment-uncovered`, `the-chart-lanes-pole-guard-doubles-its-columns-where-one-more-clears-it`, `the-fold-census-reads-its-normal-off-the-triangles-patch-on-a-thin-tube`); and `work/tesslane/log.md`'s entries of 2026-12-05 and 2026-12-06 on the measurement and the weighing. Ev decided the question on pull request 8385: do the unit.

## The unit

Unit 6: every non-planar face is meshed by the chart lane (`mesh::trimmed`) from its stored lift, and the curved lane (`mesh::curved`) and its chart-inverse walk (`walk::loop_polygon` and what only it reads) retire. A cylinder or cone face whose lift is two rows is walked (`mesh::ruled_walk`); every other face takes the lattice. The item says the rest, and the item is the spec; where the tree disagrees with it, the tree is the evidence and you say so at once.

Branch `tesslane/rectangle-faces`. It exists: main with `tesslane/pole-least-count` merged (pull request 8606, the least pole count, in review). The fold read is being fixed by another lane on `tesslane/fold-read`, which starts at main today: merge `origin/tesslane/fold-read` when the orchestrator tells you it has a push worth taking, and build the rest meanwhile. Do NOT fix the fold read or the pole count here. The thin lemon's one-row floor IS yours (its row rides with this unit).

The measurement lane's branch `tesslane/rectangle-measure` (never merges) has the switches that sent rectangles to the chart lane and walked the ruled ones, the per-face data, and the tables under `measure/rectangle-lanes/` (start at its `README.md`, then `pins-mesh.md` for the 28 rows of `mesh` that fail with rectangles moved). Its switches are prototypes to read, not code to keep.

The acceptance line is measured, so build its instrument FIRST, before the old lane goes: a per-face record of the triangle count before the join's split on both lanes, over `mesh`, `sweep`'s meshing modules and the tour's budget bodies, at δ, 2δ and δ/2. Take the old lane's column on your base, keep it as a data file on your branch outside the crates (it is evidence for the review, deleted before merge), and compare after the move. Every face whose count differs is named with its cause; every face whose count is greater is held to the acceptance line's reading note; every face the old lane meshed and the new route refuses is named with whether the body is valid at rest. A difference you cannot name the cause of is a finding you send, not one you average away.

What else the unit owes:

- the route is plane or chart lane, and nothing else reads "is this face a rectangle" to choose a lane; the chart table states once the steps, the pole guard and the one-row floor;
- `[mesh.sizing]`'s rim-chord bullet is re-worded with the sentence the item gives, and every sentence of `crates/mesh/README.md` and of the crate's module docs that names the curved lane says what the code does after you (present tense, no history);
- rows that pinned the curved lane are re-baselined or retired, each listed with which and why; the five hand-built witnesses that store no lift mint first or move (the item's "On this unit's path");
- every byte a swept face's mesh emits may move once: goldens, the tess-budget sheet and frames are re-baselined and listed with what moved and by how much (push a commit whose subject contains `[render]` for the frames, and look at them);
- sweep for what the retirement strands (a helper, a constant, a test support function, an error variant only the curved lane raised, a doc that cites it), with the hit list and its disposition, and the pattern's blind spot;
- time: the item's table says the chart lane is 1.1 to 1.5 times the old lane's wall time on a sphere, torus or spindle rectangle. Measure the mesh suite's and the tour's meshing time before and after and report it; a fast-set test you push past 0.25 s moves to the slow set in this unit.

This is a large unit. Commit and push after every coherent step, in an order that keeps each push building: the instrument; the route's move behind nothing (not a switch that ships); the floor; the retirement; the page; the re-baselines. If a step shows the unit should be cut differently, send that with your recommendation before building around it.

## How to work

- This container is yours alone. Keep your target directory outside the checkout, and watch the disk: writable disk is a fixed allowance, so delete build output you no longer need. Foreground rule, both halves: never arm waiters or background chains for your own builds or tests, and never end your turn with a job running; a job that could outlive a 600 s foreground call is launched detached (`setsid`) with output to a file and its PID recorded, then polled in the foreground.
- Never rewrite history; merge, never rebase. Bring main in by merging when the orchestrator says a base landed.
- Hosted CI is the verification of record, and it needs a pull request, which the orchestrator opens: when your first coherent push is up, send one line saying so, and carry on. After that, poll the head's check runs yourself (`gh api "repos/evgunter/cad/commits/<sha>/check-runs?per_page=100"`; `gate ok` is the one to wait for) in the foreground. Do not open a pull request or post a GitHub comment yourself. `gh` porcelain is refused here; use `gh api` REST only.
- Send a progress line at each pushed step and at least every 90 minutes, and a blocking question the moment you have one, each in a message of its own.
- The unit is reviewed by two reviewers on one frozen head. When you report done, name that head and push nothing after it until the orchestrator answers.
- No model or vendor name, email address or personal identifier in anything you write to the repository.

## Report

When the branch is green on hosted CI, send your report to the orchestrator with the `send_message` tool of the claude-code-remote server (load it with ToolSearch if it is deferred), `session_id` `session_01BJC3B1cF4p5C8uaoTcK91p`, then end your turn. At most 150 lines (numbered parts if it will not fit one message): the frozen head; the acceptance table (per chart: faces, equal, differing with cause, greater with the page's promise, refused with validity); what was retired; every row, golden, budget row and frame that moved; the sweep's hit list and blind spot; rows you filed; times before and after; what you ran; anything you are unsure of; and the pull request's description, ready to paste.
