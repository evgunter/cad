# Implementer brief: the chart lane's pole guard takes the least column count

From the TESSLANE orchestrator (session_01BJC3B1cF4p5C8uaoTcK91p). You are an implementer lane.

**Read first, in full:** `docs/prompts/implementer-discipline.md` (binding), then the unit's row, `work/tesslane/the-chart-lanes-pole-guard-doubles-its-columns-where-one-more-clears-it.md`, on your branch `tesslane/pole-least-count` (off main).

## The change

`crates/mesh/src/trimmed.rs`, `repeat_columns`: return the least column count at or above the one handed in that clears the guard (no mesh id held at two chart places with exactly one lattice column strictly between two of its `u`s), instead of doubling until it clears. The row has the argument and the measurement. Re-word the function's doc to the rule it now implements (state the invariant and the termination bound; no history). `ceil_count`'s cap stays.

A measurement-only version exists on `origin/tesslane/rectangle-measure` (search `CAD_MESH_POLE_LEAST` in `crates/mesh/src/trimmed.rs` there). Read it as a hint; do not merge that branch, and ship no env switch.

## What to check, and report

1. The unit test beside the function (`repeat_columns_doubles_past_one_column_between`) pins doubling: re-state it as the least count, with a row a bug could break in each direction (a count that does not clear the guard; a count one more than needed).
2. Every other row that moves: say which, and by how much (triangle counts on trimmed sphere faces with a pole fall; nothing should rise; no face that meshed should refuse). If anything rises or refuses, stop and report it rather than adjust.
3. Whether any other caller or doc leans on "doubling keeps every column" (grep the shape, not the symbol; report the hit list and each hit's disposition).
4. D9 goldens or tour budget rows that move: re-baseline and list them. PRs do not render; if a tour frame would move, say so and the orchestrator decides on a `[render]` commit.

## Rules of the lane

- Never arm waiters or background chains for your own builds or tests. Launch any job that outlives a 600 s foreground call `setsid`-detached and poll it in the foreground.
- One `CARGO_TARGET_DIR` of your own, outside the checkout (`/home/user/pole-target`); private scratch at `/home/user/pole-scratch`. Nothing in a shared scratchpad.
- Commit and push to `tesslane/pole-least-count` after every coherent step. Merge-only; never rewrite history. No model name in commits beyond the harness's own trailer.
- Do NOT open a pull request and do NOT comment on GitHub; the orchestrator does both. Do not edit `work/tesslane/log.md` or the row's header.
- Hosted CI is the verification of record, but there is no PR yet: run what the gate would on your change locally (`cargo nextest run -p mesh` with the `ci` profile, the mesh crate's slow tests your diff names, clippy `--all-features`, fmt, `python3 scripts/work.py lint`) and list what you ran.
- When done: push, then send the orchestrator (the session above) one message with (a) your report, at most 150 lines, and (b) a PR body: what changed and why, the rows that moved, the sweep's hit list, what you ran. If you cannot message, write both to `/home/user/pole-scratch/REPORT.md` and stop; the orchestrator reads your transcript.
