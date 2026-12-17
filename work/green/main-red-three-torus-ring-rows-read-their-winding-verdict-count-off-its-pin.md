---
id: main-red-three-torus-ring-rows-read-their-winding-verdict-count-off-its-pin
kind: issue
title: Main red (slow set): three chord_join::torus_ring_rows read their winding's verdict count off its pin (10,272,960 against 9,658,560 and two like it)
status: closed
opened: 2026-12-01
priority: P0
cost: E
closed: 2026-12-01
branch: onehome/torus-ring-k-record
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

## Done

**Bisected, and the merge is ONEROUND's PR 7543, not 7631.** `a_torus_ring_run_winds_its_island_as_the_oracle_does` (topo, `--all-features`, default ε) holds its old pin, 9,658,560, at every first-parent commit of `onehome/mints-g3` from `6f34471d47` to its tip `7ceb5e148e`, at main just before 7631's merge (`d140bf195a`), and at that merge (`56610d06aa`). A first-parent bisect of main from `56610d06aa` (good) to `5ef37498d3` (bad) names `a956fd3f7e`, PR 7543's merge (`oneround/conic-pair-readers`); its first parent `f5f7eac6b3` holds the pin. 7543 did not edit these rows, so its gate did not run them.

**The cause is one counted decision per read, not a changed reading.** A histogram of the winding's recorded verdicts by predicate, at `f5f7eac6b3` and at `a956fd3f7e`, differs in one row only: `conic_harmonic_crest`, 0 → 30,720 over the 960 runs, 32 a run. Every other predicate's count is unchanged, and every winding still reads the oracle's. 7543 reads a plane-conic height's roots about its centre from its extremes (`geom::Height::roots_from`), about the crest's angle (`Height::crest`), which it reads through `Azimuth::principal_as("conic_harmonic_crest", Band::least())`. That read records the angle's cut side once per read. So the record grows by decide calls, with no more work per call.

The three rows are re-pinned to main's measured values, in twentieths a run: 10,701, 10,919 and 10,415 (from 10,061, 10,259 and 9,775). With both of `conic.rs`'s crest-angle reads unrecorded (`atan2`, in `Height::crest` and in `centred_roots`), the rows read the old pins exactly (9,658,560, 9,848,640 and 7,507,200). With `centred_roots`'s alone unrecorded, they still read the new ones: `Height::crest` is the read these rows reach.
