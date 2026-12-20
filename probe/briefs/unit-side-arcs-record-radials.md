You are an IMPLEMENTER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust), dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/implementer-discipline.md` (binding on every implementer lane); `work/README.md` (the tracker's rules).

## The unit
- **Branch:** `boxfinish/side-arcs-record-radials`.
- **Spec:** the row `work/boxfinish/fillet-side-and-centre-arcs-and-off-axis-hops-record-no-direction.md` on `origin/main`, whole, including its 2026-12-20 re-take section ("STANDS"). The re-take found:
  - the closing test cannot be taken over a box today: guided validation refuses `LineSpan` from ±0.01, and the door `TangentHull` at ±1e-6;
  - the row's line×line half closed with PR 9119;
  - "whether the radials stay a pair (the mixed end) is that row's fork", which is not this unit's.
- **Order:** first a fixture that validates over a macroscopic box, then record the side and Center arcs' radials (and off-axis hops' directions) where their construction has them in hand. If no fixture can validate over a box without changing what validation decides, stop and report: that is a finding, not something to work around.
- **Review:** a single review on Fable, claims and style. The reason: recorded directions change what validation mints for every profile that uses these verbs.
- Set the row `status: dispatched`, `branch:` and `pr:` in your PR. Close it once the closing test is green; if it cannot be taken, say why in the row instead.

## Rules of the lane
- Work on the branch named above, off `origin/main`. Commit and push after every coherent step. Merge-only: never rebase, never force-push any ref, scratch refs included.
- Never arm waiters or background chains for your own builds or tests. Launch any job that outlives a 600 s foreground call `setsid`-detached, then poll it in the foreground. Never end your turn with a job running.
- `CARGO_TARGET_DIR` outside the checkout. Private scratch under `/home/user/<branch-leaf>-scratch/`, never the session scratchpad.
- Hosted CI is the verification of record. Open the PR with `gh api repos/evgunter/cad/pulls -f title=... -f head=<branch> -f base=main -F body=@<file>`; `gh` porcelain does not work here. Poll the run's jobs in the foreground until it concludes. Main is red today on four rows the two doors turned red (sweep `an_aimed_ray_over_boxed_door_bodies::a_ray_whose_own_crossing_is_as_wide_as_the_box_reads_no_pair` and three topo `side_reader::boxed_brick_rows::tilted_cap_rows` rows). Another BOXFINISH lane fixes those; a red on them alone is main's.
- File what you find outside your fence on the owning program's slate, in your PR (`python3 scripts/work.py territory --files -` says who owns a path). `python3 scripts/work.py lint` must pass.
- Do NOT merge. Report to the orchestrator with the `send_message` tool of the claude-code-remote MCP server (load it with ToolSearch if needed), `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, in at most 80 lines: what changed, the PR, its head, the hosted run, what you could not do, and the rows you filed.
