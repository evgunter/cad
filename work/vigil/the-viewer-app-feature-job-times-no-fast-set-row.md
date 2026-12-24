---
id: the-viewer-app-feature-job-times-no-fast-set-row
kind: issue
title: The viewer app-feature job runs its fast set untimed, so the 0.25 s and 1 s bars are unenforced for every app-gated row
status: closed
opened: 2026-12-04
closed: 2026-12-24
priority: P4
cost: E
---

Found by CHROME's PR 8180 (2026-12-04).

In `.github/workflows/ci.yml`, the `viewer app feature (eframe + wgpu, wasm32)` job's step "viewer app-feature rows (chrome + gpu pipeline smoke)" runs `cargo nextest run --profile ci -p viewer --features app`. It does not pass the result through `scripts/check-fast-set-times.py`, which the test job runs on its default-eps pass. The test job builds viewer without `app`, so an `app::` row is not timed anywhere. Implementer-discipline §2's bars (0.25 s for a row added or edited, 1 s for any fast-set row) do not hold for any of them, and nothing goes red when one is broken.

Witness: the passing app-feature job of PR 8180's run 47291496734 (job 144901470716). These fast-set rows, none of them in `.config/nextest.toml`'s `ci` filter, read in parallel:
- 4.02 s `app::properties_pane_tests::profile_outline_picks::the_mate_tool_picks_no_profile_under_any_mate_kind`
- 3.07 s `app::tests::the_toolbars_status_line_is_drawn_inside_the_panel_at_every_width`
- 2.92 s `app::tests::the_toolbars_canceled_line_begins_every_line_in_the_same_place`
- 2.24 s `app::properties_pane_tests::trace_tool::a_structural_edit_around_a_trace_step_is_held_and_said`
- 2.13 s `app::properties_pane_tests::seated_homed::every_tool_commit_waiting_on_a_pick_is_withheld_and_names_the_pick`
- 1.1–1.3 s, the held-pick neighbours of PR 8180's own row: `a_held_face_on_a_copy_a_feature_re_points_stays_held` (1.29), `an_open_tools_pick_on_a_taken_over_copy_follows` (1.15) and `a_boss_combined_on_the_held_face_moves_the_selection_and_the_held_face` (1.10), all under `app::properties_pane_tests::`, and at least seven more between 1.0 and 1.2 s in the same pass.

These are parallel readings, so the re-run alone that the check makes would decide which ones really break a bar.

The fix is to time this step the way the test job times its own pass: write the run's JUnit or libtest JSON and hand it to `check-fast-set-times.py` with this job's scope. Then re-home whatever reads over the bar. Related: GREEN's `the-slow-set-name-check-cannot-see-app-feature-tests` (the name half, since fixed by the listing step beside it).

## Closed (2026-12-24, tracker clean-up): merged into `viewer-app-feature-tests-are-timed-by-no-fast-set-check`

The same finding, filed twice. The slow tests it names are carried there.
