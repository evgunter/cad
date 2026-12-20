You are an IMPLEMENTER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust), dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/implementer-discipline.md` (binding on every implementer lane); `work/README.md` (the tracker's rules).

## The unit
- **Branch:** `boxfinish/line-edge-one-spelling`.
- **Spec:** the row `work/boxfinish/a-line-edges-description-lerps-its-two-points-beside-a-carrier-that-reads-its-stride.md` on `origin/main`, whole, including its 2026-12-20 re-take section ("STANDS"; "the smallest unit that would close it is the row's own"). Its closing test is the row's.
- **Review:** a single review on Fable, claims and style (the orchestrator dispatches it once you report). The reason: one spelling of a line replaces two, at every edge a sweep makes, so a missed reader is a wrong edge rather than a refusal. Write the PR body so a reviewer can falsify it: what holds the line once, every reader of the old spelling you found and its disposition (`implementer-discipline.md` §5), and what your sweep could not match.
- Set the row `status: dispatched`, `branch:` and `pr:` in your PR, and close it (`status: closed`, `closed:`) once the closing test is green in your PR.

## Rules of the lane
- Work on the branch named above, off `origin/main`. Commit and push after every coherent step. Merge-only: never rebase, never force-push any ref, scratch refs included.
- Never arm waiters or background chains for your own builds or tests. Launch any job that outlives a 600 s foreground call `setsid`-detached, then poll it in the foreground. Never end your turn with a job running.
- `CARGO_TARGET_DIR` outside the checkout. Private scratch under `/home/user/<branch-leaf>-scratch/`, never the session scratchpad.
- Hosted CI is the verification of record. Open the PR with `gh api repos/evgunter/cad/pulls -f title=... -f head=<branch> -f base=main -F body=@<file>`; `gh` porcelain does not work here. Poll the run's jobs in the foreground until it concludes. Main is red today on four rows the two doors turned red (sweep `an_aimed_ray_over_boxed_door_bodies::a_ray_whose_own_crossing_is_as_wide_as_the_box_reads_no_pair` and three topo `side_reader::boxed_brick_rows::tilted_cap_rows` rows). Another BOXFINISH lane fixes those; a red on them alone is main's.
- File what you find outside your fence on the owning program's slate, in your PR (`python3 scripts/work.py territory --files -` says who owns a path). `python3 scripts/work.py lint` must pass.
- Do NOT merge. Report to the orchestrator with the `send_message` tool of the claude-code-remote MCP server (load it with ToolSearch if needed), `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, in at most 80 lines: what changed, the PR, its head, the hosted run, what you could not do, and the rows you filed.
