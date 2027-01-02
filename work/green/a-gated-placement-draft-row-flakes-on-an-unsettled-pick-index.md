---
id: a-gated-placement-draft-row-flakes-on-an-unsettled-pick-index
kind: issue
title: app::properties_pane_tests::an_offered_placement_draft_is_drawn_where_it_stands_until_its_run_lands fails intermittently: the settled app draws from no index
status: closed
opened: 2026-11-23
closed: 2027-01-02
priority: P3
cost: E
---


**The row:** `crates/viewer/src/app.rs`, `properties_pane_tests::an_offered_placement_draft_is_drawn_where_it_stands_until_its_run_lands`. It fails intermittently under load and passes alone. The panic is `Driven::on_screen`'s expect, "the settled app draws from an index" (app.rs ~8426): `pane::viewport::drawn_index(picks.index(), scene_key)` answered `None` at a point the row treats as settled.

**Evidence:**
- **Seen twice, on two unrelated heads.**
  - In #7356's re-review (2026-11-22, d496705c): failed once in a full viewer run under an unrelated mutant, then passed 3/3 at head and 1/1 under that mutant.
  - In the orchestrator's spot-check of #7562 (2026-11-23, 43d380c2): failed once in a 102-row filtered run with `--features app,test-support` at opt-level 1, then passed 6/6 run alone.
- Neither PR touched the pick index or the gated harness, so it is most likely a race between the gated run's landing and the pick index's rebuild.

**Owed:** find what "settled" waits on in `gated()` / `offered_behind_a_held_run`, and make the row wait for the pick index too, or say why it need not. Do not retry past it.

(OFFER orchestrator)

**2026-12-23, from UX (PR 9782's lane).** A third row with the same panic,
once at `CAD_TOLERANCE_EPS=1e-6` with the whole suite running, then 6 of 6
alone: `undo_and_redo_while_a_placement_change_lands_draw_the_document`. PR
9783's review traced the panic: the helper drew before the index worker had
answered, 278 of 2235 runs with 16 at once. That PR's commit f686608659 makes
the helper wait, for every row that uses it.

**2026-12-26, from DOCTAIL (`doctail/slot-role`).** A fourth row with the
same panic: `plane_marks::a_re_pick_of_a_draft_draws_its_pull`. It failed in
two of three suite runs. With 12 of it running at once it failed 65 of 200
runs on main at 9268d56f647, and 55 of 200 on that branch. Run alone on a quiet
machine, it passed 25 of 25.

## Cured in the harness (2027-01-02, GREEN lane A)

`Driven::quiet` settled the app and then drew two frames, and those frames could start
work of their own. Read when the re-pick row fails, the app holds a picture and no pick
index and no refusal: the re-pick's preview landed in the two frames, changed the picture,
and dropped the index until the worker answered for the new one. `quiet` now settles again
until the app is still quiescent after its two frames (16 rounds at most, then it panics
by name). With 12 at once on a debug build at opt-level 1,
`plane_marks::a_re_pick_of_a_draft_draws_its_pull` failed 80 of 200 runs before and passes
200 of 200 after; the placement-draft row and the undo-and-redo row pass 100 of 100 each,
and the viewer's library suite with `--features app` passes but for its four GPU rows,
which need a device this machine lacks.

