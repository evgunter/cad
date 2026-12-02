# PR 7573: after the outage — the integration with main

Confirm receipt in one line. (Usage ran out for eight days an hour before your push report arrived; it is 2026-12-02. Your report, the corrected body and the delivery note are all read and used; thank you. Your container has very likely been rebuilt from the branch, so anything unpushed is gone: say what you find.)

## Where things stand

- `c58b8f5294` is the fix pass's head. Both reviewers are being sent the delta on it now, apart, on one brief, with that head frozen for them. **Do not rewrite or amend it; new work goes on top.**
- Hosted CI on `c58b8f5294`: every job green but two, neither yours: `test (kernel)` on `sweep`'s prism-corner union (main's, ε 1e-12) and `test (app)` on `pncad-py`'s `prose_census` row (main's, as you said).
- Main has moved 5,245 commits (to `cff2be1fe6`), 54 of them under `crates/mesh/src` (the LATHE program: the pole-side rule and `repeat_columns`, a cone's gaps graded in the trimmed lane, `gap_bound` reading the turn from `Period::angle`; WALKS: fixtures through the fixture door, the surface slot; ORBIT: the iso-rectangle lane and the cut-in pip). A test merge of main conflicts in `.config/nextest.toml`, `crates/mesh/src/trimmed_collapsed_rows.rs`, `crates/mesh/tests/reach_probes.rs` and two `work/tesslane` files, and auto-merges `chart_table.rs`, `chords.rs` and `editor-core`'s `pick.rs`.
- The owner's question on what `tessellate` owes a thin body (PR 7592) is still open; it does not gate this PR.

## What I need

1. **Merge main** (`git fetch origin main && git merge origin/main`), as one merge commit. Resolve by meaning, not by side: main's rows keep main's intent and yours keep yours; where main moved a mechanism your unit also moved, say which lines and why in the report. Run `python3 scripts/work.py incoming --base origin/main --program tesslane` first and read what main carries into `work/tesslane/`.
2. **Measure before repairing.** With the merge compiled: `mesh` whole with the slow set at ε 1e-9. List every red row and say for each whether it is (a) main's own (red on `origin/main` too: show it), (b) a pin of yours that main's change moved (re-pin with a base run on `origin/main`), or (c) a real interaction between the unit and main's change. Send me the (c) list BEFORE repairing any of it; (a) and (b) you handle.
3. **The unit's conditions on the merged tree**, since main changed how sphere and cone faces mesh near a pole and the class sits there: the 636-cell thin-cap table (no cell refused that `origin/main` meshes, none flat or negative where `origin/main` is positive, δ 1 and 1e9 included), the bored ball's table, and the count of triangles the pair trigger adds over `mesh` and `sweep`'s meshing modules against the merged tree with the trigger off. If a condition fails, stop and tell me.
4. **The three items you named as not done**, now on the merged tree: the two mutants (pieces read with two chart corners swapped; pieces read on the wrong row), each red on a named row or said to survive; the `shell8_r2` time is dropped (not this diff's). And one thing your report raised that I rule here: **the memo key reading past a lone-vertex ring stays in this PR** (the two doors must answer alike, and your row holds that); the rest of that row's call sites stay with its own unit.
5. **The whole pre-push list on the tree you push, after the last commit** (as in the fix list's F), then ONE push. Hosted lint now runs fmt, clippy and the doc gate.
6. **Report**: head; the merge's conflicts and how each was resolved; the (a) / (b) / (c) lists; the conditions' tables; the mutants; what ran on which tree; the PR body's changed sections (the moved lists are against a new merge-base: say which numbers changed). The reviewers read the merge as an addendum to their delta.

If the session cannot finish this (context or usage), say so at once with what is committed and pushed, so a fresh lane can take the merge from the branch.
