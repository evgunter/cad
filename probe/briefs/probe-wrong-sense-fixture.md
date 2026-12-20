You are an IMPLEMENTER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust), dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/implementer-discipline.md` (binding on every implementer lane); `work/README.md` (the tracker's rules).

## The probe
- **Branch:** `boxfinish/wrong-sense-fixture`.
- **Context:** the row `work/boxfinish/a-shell-whose-rays-read-nothing-takes-its-role-off-its-own-volume-so-a-wrong-sense-cavity-can-pass-check-10.md` on `origin/main`, whole, its 2026-12-20 re-take section last. The side reader (`topo::props::shell_role_reading`) reads a shell's role by its aimed rays and, when every ray is set aside, by the shell's own signed volume (`shell_volume_role`), which a wrong-sense shell signs by its winding. The row argues from the code that a wrong-sense cavity whose every ray is set aside can then pass check 10. No such body is known: the one wrong-sense fixture today (sweep `spline_subtract_intersect_census::a_cavity_with_its_spline_walls_unreversed_is_refused_at_the_gate`) is refused because its rays read.
- **The job:** build a body through public doors, as a user would, whose cavity shell is wound the wrong way and on which the side reader sets aside every aimed ray of that shell. Then say what the finish does with it, at `f64` and over a box if the body admits one.
  - If you can build it, add a test pinning what is correct (the gate refuses the wrong-sense cavity). Say whether it is red today; mark it `#[ignore]` with its run command if it is red, so main stays green. Push it, open a PR titled `boxfinish: a wrong-sense shell whose rays are all set aside`, and do not merge.
  - If you cannot build it, report how close you came: which ray still read, and why. If you conclude no public door can make it, say so with the argument. That is a finding too.
- **No production code changes.** A design fork on how the role should be read is being weighed separately; do not decide it.
- Time box: about 3 hours of work; report what you have at that point.

## Rules of the lane
- Work on the branch named above, off `origin/main`. Commit and push after every coherent step. Merge-only: never rebase, never force-push any ref, scratch refs included.
- Never arm waiters or background chains for your own builds or tests. Launch any job that outlives a 600 s foreground call `setsid`-detached, then poll it in the foreground. Never end your turn with a job running.
- `CARGO_TARGET_DIR` outside the checkout. Private scratch under `/home/user/<branch-leaf>-scratch/`, never the session scratchpad.
- Hosted CI is the verification of record. Open the PR with `gh api repos/evgunter/cad/pulls -f title=... -f head=<branch> -f base=main -F body=@<file>`; `gh` porcelain does not work here. Poll the run's jobs in the foreground until it concludes. Main is red today on four rows the two doors turned red (sweep `an_aimed_ray_over_boxed_door_bodies::a_ray_whose_own_crossing_is_as_wide_as_the_box_reads_no_pair` and three topo `side_reader::boxed_brick_rows::tilted_cap_rows` rows). Another BOXFINISH lane fixes those; a red on them alone is main's.
- File what you find outside your fence on the owning program's slate, in your PR (`python3 scripts/work.py territory --files -` says who owns a path). `python3 scripts/work.py lint` must pass.
- Do NOT merge. Report to the orchestrator with the `send_message` tool of the claude-code-remote MCP server (load it with ToolSearch if needed), `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, in at most 80 lines: what changed, the PR, its head, the hosted run, what you could not do, and the rows you filed.
