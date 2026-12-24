---
id: viewer-app-feature-tests-are-timed-by-no-fast-set-check
kind: issue
title: The viewer's app-feature tests are timed by no fast-set check
status: open
opened: 2026-11-25
priority: P2
cost: E
---


The 0.25 s fast-set bar (`docs/prompts/implementer-discipline.md` §2)
is enforced by `scripts/check-fast-set-times.py`, which
`.github/workflows/ci.yml` runs in the `test` job's default-eps step. That
job builds `viewer` without the `app` feature, so no `app::` test is in
the timed pass. The `viewer` job ("viewer app feature (eframe + wgpu,
wasm32)") runs those tests (`cargo nextest run --profile ci -p viewer
--features app`) and calls `check-fast-set-times.py` only with
`--new-since`, to choose the slow set; it never times a row. So every
test under `crates/viewer/src/app.rs` and the other `#[cfg(feature =
"app")]` modules can sit past both the 0.25 s and the 1 s bar unseen.

Evidence (`vgeom/step-focus`, PR 7766):
`app::properties_pane_tests::profile_editor_fields::a_held_step_field_lights_its_wall`
measured 0.880 s in that job's parallel pass and passed the gate. Its
siblings in `profile_editor_fields` run 0.8–2.9 s there, none of them in
`.config/nextest.toml`'s `ci` filter. That PR moves its own row into the
filter; the rest of the class is this row's.

Likely shape: time the `viewer` job's run as the `test` job's is timed,
then move or speed up what it finds.

## Merged from `the-viewer-app-feature-job-times-no-fast-set-row` (2026-12-24, tracker clean-up)

More tests over the 1 s bar, read in parallel in PR 8180's app-feature job (2026-12-04), none of them in `.config/nextest.toml`'s `ci` filter:

- 4.02 s `app::properties_pane_tests::profile_outline_picks::the_mate_tool_picks_no_profile_under_any_mate_kind`
- 3.07 s `app::tests::the_toolbars_status_line_is_drawn_inside_the_panel_at_every_width`
- 2.92 s `app::tests::the_toolbars_canceled_line_begins_every_line_in_the_same_place`
- 2.24 s `app::properties_pane_tests::trace_tool::a_structural_edit_around_a_trace_step_is_held_and_said`
- 2.13 s `app::properties_pane_tests::seated_homed::every_tool_commit_waiting_on_a_pick_is_withheld_and_names_the_pick`
- 1.1 to 1.3 s: `a_held_face_on_a_copy_a_feature_re_points_stays_held`, `an_open_tools_pick_on_a_taken_over_copy_follows`, `a_boss_combined_on_the_held_face_moves_the_selection_and_the_held_face`, and at least seven more.

The check re-runs a slow row alone before it calls it over the bar, so these are candidates.
