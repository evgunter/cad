---
id: main-red-three-torus-ring-rows-read-their-winding-verdict-count-off-its-pin
kind: issue
title: Main red (slow set): three chord_join::torus_ring_rows read their winding's verdict count off its pin (10,272,960 against 9,658,560 and two like it)
status: open
opened: 2026-12-01
priority: P0
cost: E
---


Filed by the ONEROUND orchestrator on 2026-12-01, from a measurement by ONEROUND's `box-region` lane (PR 7225), whose diff does not reach these rows' count (it found them red in its hosted `test (kernel)` job, job 142492646734 on `590c7ffabe`, after merging main; they were green on its previous head, which held main at `e5e94ac33c`).

**Measured on main, not inferred.** On clean worktrees of main `5ef37498d3` and of main's tip `82af42db4a`, `cargo nextest run --ignore-default-filter -p topo --lib -E 'test(/chord_join::torus_ring_rows::/)'` at the default ε: two pass, three fail at `crates/topo/src/chord_join/torus_ring_rows.rs:352` ("twenty times the verdicts the winding records, per run … a change here moves the K record"), with the same values the hosted runner reads:

| row | reads | pin |
|---|---|---|
| `a_torus_ring_run_winds_its_island_as_the_oracle_does` | 10,272,960 | 9,658,560 |
| `a_run_on_a_spiric_oval_winds_its_island_as_the_oracle_does` | 10,482,240 | 9,848,640 |
| `a_run_on_the_tubes_top_or_bottom_circle_winds_its_island_as_the_oracle_does` | 7,998,720 | 7,507,200 |

**Whose merge, by the file's history and not by a bisect:** between `e5e94ac33c` (green) and `5ef37498d3` (red) the only commits that touch `crates/topo/src/chord_join.rs` are ONEHOME's PR 7631 (`onehome/mints-g3`, merge `56610d06aa`): `c67f17ae03` (two `chord_spec` frames squared about the stated section normal) and `94def15039` (one escalation read). These rows are slow-set tests in a file that PR did not edit, so its gate did not run them; they run only on a PR that edits `chord_join/torus_ring_rows.rs` or spells them, and at the nightly. Not bisected inside that PR, and whether the new counts are right (more verdicts recorded per run for the same windings) or a path now read past a reference's first that decides is not looked at.

**Owed, by the lane whose merge moved it (a note is on ONEHOME's log):** say which commit moves the count and why, then re-pin with that account or undo the move.
