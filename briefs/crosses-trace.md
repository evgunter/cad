# EMBEDCORNER: the verdict door reads Crosses on valid fillet-junction bodies (P0, trace first)

**Row:** `work/embedcorner/valid-fillet-junction-boxes-read-crosses-at-a-shared-line-on-main.md`. It is on the orchestrator branch `embedcorner/orchestrator` and is synced to main shortly. Read it in full.

Read `docs/prompts/implementer-discipline.md` in full before you start. It governs this lane.

**Branch:** `embedcorner/crosses-trace` for any probe commits, marked MEASUREMENT ONLY. No PR unless step 4 says so.

## The work

1. **Reproduce** on current `origin/main`, using EMBEDWALK's gate-log instrument (`embedwalk/budget-remeasure-instrument`: `c35a079c5`, `e8fce50e3`, `d134adc17`, cherry-picked onto a probe branch).
   - Run the three `sweep` tests `a_box_along_a_fillets_line_arc_junction::{a_box_along_the_junction_at_rest, a_box_along_the_junction_turned, a_box_along_an_inflection_ruling}`.
   - Count verdicts by kind, and list every `Crosses` with its pair, its distance and the arm or exit that produced it.
   - First confirm that the hook asks what main's gate asks: read the instrument's diff against the gate's call site on main.
2. **Is it live?** Find whether any verb on main (finish, Boolean, sweep, fillet) returns or acts on this `Crosses` for these bodies, or whether only the instrument sees it. Say how each of the three tests is pinned on main today.
3. **Bisect** the Plane/Plane `Crosses` (d < 3e-15) between `2ec87308a4` (where they read `Uncertified { Departure }`) and the current main, over first-parent merges.
   - The suspects are PR 8991 (`embedwalk/loft-crosses`) and PR 8948 (`embedwalk/radial-depth`), but bisect; do not assume.
   - Name the merge, and the line in it, that turns them into `Crosses`.
   - Explain why a pair whose distance lies inside the band is reported as a crossing.
4. **Stop and report.** Do not fix unless the cause is in EMBEDCORNER's own code (`injective.rs` readings), the fix is local, and no verdict moves outside these tests. In that case open a PR `embedcorner/crosses-trace: …` and say so in the report.
   - Do the same bisect for the 20 Plane/Cylinder `Crosses` at d ≈ 2.28e-10 on the inflection ruling, but report them apart: they belong to a design question in flight.
   - Add your findings to the row as a dated section, pushed on your branch.

## Operations

- **Builds:** run builds in the foreground, and never arm waiters for them. Launch any job longer than 600 s `setsid`-detached, record its PID, and poll it in the foreground.
- **Commits:** use the default identity, plain messages, no trailers.
- **Report** to the orchestrator session (session_013QoYWYZh9ZWmc6J4cNuMUc) with send_message, and put the same report in your final message:
  - the verdict counts;
  - liveness;
  - the bisected merge and line;
  - the mechanism;
  - who should own the fix (EMBEDCORNER, or the program whose merge caused it).
