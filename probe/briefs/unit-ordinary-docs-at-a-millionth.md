You are an IMPLEMENTER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust), dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/implementer-discipline.md` (binding on every implementer lane); `work/README.md` (the tracker's rules).

## The unit
- **Branch:** `boxfinish/ordinary-docs-at-a-millionth`.
- **Spec:** the row `work/boxfinish/ordinary-documents-fail-a-node-at-a-box-a-millionth-wide-that-builds-at-no-width.md` on `origin/main`, whole, including its 2026-12-20 re-take section ("MOVED"). The re-take found:
  - the Chamfer now builds;
  - the die's and the slot's Subtract, and nine union/intersect builds, now fail at width, on margins that enclose `[0, k·1e-6]`.

  It reads these as likely real straddles, and says "read each stop at f64 members across the offset. No fork".
- **The work:**
  - For each document and stop, evaluate the deciding margin at `f64` at members across the box (the offset's two ends, the middle, and a few between) and say whether the margin's sign changes across the box.
    - Where it does, the box holds members on both sides: the refusal is right. Record it as such.
    - Where it does not, the box is read wider than its members. Say which site, file it as its own row on the slate that owns the site (the re-take's sentence: "One whose margin stays on one side … as its own row at its site"), and say what reads wide if you can trace it in under an hour.
  - Then close the row with a table: document · stop · margin at the members · verdict (straddle / wide) · row filed.
- **Tests:** measurement rows that assert nothing are `#[ignore]`d with their run command, or dropped (`implementer-discipline.md` §8). A real straddle is pinned by a row that asserts the members' signs differ, if that is cheap; otherwise the table is the record.
- **Review:** the orchestrator's read, since this changes no production code. If you find you must change production code, stop and report first.

## Rules of the lane
- Work on the branch named above, off `origin/main`. Commit and push after every coherent step. Merge-only: never rebase, never force-push any ref, scratch refs included.
- Never arm waiters or background chains for your own builds or tests. Launch any job that outlives a 600 s foreground call `setsid`-detached, then poll it in the foreground. Never end your turn with a job running.
- `CARGO_TARGET_DIR` outside the checkout. Private scratch under `/home/user/<branch-leaf>-scratch/`, never the session scratchpad.
- Hosted CI is the verification of record. Open the PR with `gh api repos/evgunter/cad/pulls -f title=... -f head=<branch> -f base=main -F body=@<file>`; `gh` porcelain does not work here. Poll the run's jobs in the foreground until it concludes. Main is red today on four rows the two doors turned red (sweep `an_aimed_ray_over_boxed_door_bodies::a_ray_whose_own_crossing_is_as_wide_as_the_box_reads_no_pair` and three topo `side_reader::boxed_brick_rows::tilted_cap_rows` rows). Another BOXFINISH lane fixes those; a red on them alone is main's.
- File what you find outside your fence on the owning program's slate, in your PR (`python3 scripts/work.py territory --files -` says who owns a path). `python3 scripts/work.py lint` must pass.
- Do NOT merge. Report to the orchestrator with the `send_message` tool of the claude-code-remote MCP server (load it with ToolSearch if needed), `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, in at most 80 lines: what changed, the PR, its head, the hosted run, what you could not do, and the rows you filed.
