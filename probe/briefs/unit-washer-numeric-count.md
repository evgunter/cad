You are an IMPLEMENTER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust), dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/implementer-discipline.md` (binding on every implementer lane); `work/README.md` (the tracker's rules).

## The unit
- **Branch:** `boxfinish/washer-numeric-count`.
- **The red:** `sweep`'s slow-set row `a_sweep_keeps_the_frame_it_is_handed::a_revolves_latitude_identity_is_symbolic_without_a_registration` (`crates/sweep/tests/a_sweep_keeps_the_frame_it_is_handed.rs`) reads `(true, 291, 570)` for the full washer, against its pin `(true, 291, 394)`. PR 9413 set that pin, and the pin's doc lists each earlier move with its cause. Reproduced on `origin/main` `553da751c4`. The row runs in the slow set, so a PR gate runs it only when a diff edits its file, and the drift can sit unseen. 176 more numeric decisions and the same symbolic count: something now asks a class of decisions numerically that it did not ask before, or asks them more often.
- **Rows:** `work/green/main-red-the-full-washers-numeric-count-reads-570-where-394-is-pinned.md` (filed by PR 9690's lane; it may not be on main yet: `git fetch origin boxfinish/boxed-vector-walls` and read it there, then file your own copy). The older `work/green/main-red-the-full-washers-latitude-counts-read-291-and-394-where-535-and-502-are-pinned.md` is the previous move's record.
- **What:**
  1. Bisect over main's first-parent merges from the last commit where the row was green at 291/394 to `553da751c4`. Use the nightly runs (`gh api repos/evgunter/cad/actions/workflows/nightly.yml/runs`) to narrow it before building. Recent suspects are PR 9657 (the form's remainder bound in `sym/read.rs`), PR 9650, PR 9656 and PR 9641, but bisect, do not guess.
  2. Say what the extra decisions are: which call sites, and why they are asked now.
  3. If they are a regression (cost, or decisions that should settle symbolically), fix it in the PR that caused it, or file it on the owning program's slate with the evidence if the fix is not small.
  4. If the move is right, re-pin with one more cause sentence in the pin's doc, as the doc does for earlier moves.
  5. Read the partial washer's half of the row too, which the red has kept from running. Pin it, or file what it reads.
- **Done when:** the row is green on your branch with its cause written, and the hosted slow set runs it (your diff edits its file). Both `work/green/` rows are closed or updated to say what is true.
- **The tracker, in your PR:** the green row(s) you close, with `pr:`. The orchestrator closes BOXFINISH's at merge.
- **Review:** orchestrator's read for a re-pin with its cause, or a single review if the fix touches code. The orchestrator decides on your report.

## Rules of the lane
- Work on the branch named above, off `origin/main`. Commit and push after every coherent step. Merge-only: never rebase, never force-push any ref, scratch refs included.
- Never arm waiters or background chains for your own builds or tests. Launch any job that outlives a 600 s foreground call `setsid`-detached, then poll it in the foreground. Never end your turn with a job running.
- `CARGO_TARGET_DIR` outside the checkout. Private scratch under `/home/user/<branch-leaf>-scratch/`, never the session scratchpad.
- Hosted CI is the verification of record. Open the PR with `gh api repos/evgunter/cad/pulls -f title=... -f head=<branch> -f base=main -F body=@<file>`; `gh` porcelain does not work here. Poll the run's jobs in the foreground until it concludes. Main's slow set is red today on `certified_endpoint_census` (another program's GREEN row) and on the row this unit fixes. Build one job at a time (`-j1` or `CARGO_BUILD_JOBS=1` for the large crates): parallel builds have been killed for memory in these containers.
- File what you find outside your fence on the owning program's slate, in your PR (`python3 scripts/work.py territory --files -` says who owns a path). `python3 scripts/work.py lint` must pass.
- Do NOT merge. Report to the orchestrator with the `send_message` tool of the claude-code-remote MCP server (load it with ToolSearch if needed), `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, in at most 80 lines: what changed, the PR, its head, the hosted run, what you could not do, and the rows you filed.
