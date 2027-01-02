---
id: an-edit-beside-every-coincidence-test-reads-checks-done-under-load
kind: issue
title: the badge test an_edit_beside_every_coincidence_leaves_the_badge_as_it_stands and two other frame-counting pane tests fail under parallel load and pass alone
status: open
opened: 2027-01-02
priority: P4
cost: M
---


## Finding

`app::properties_pane_tests::an_edit_beside_every_coincidence_leaves_the_badge_as_it_stands`
(`crates/viewer/src/app.rs`) failed once in a full release run of the
viewer's lib tests (`--test-threads 3`, 4 CPUs, branch
`ux/caret-select-on-click`, whose change is to text fields only), at its
`assert_eq!(badge(&painted).0, crate::frame::CHECKS_PENDING)`: the badge
read `checks: 4 cautions`, not `checks: pending`. Run alone, three times
in a row, it passes in about 3 s.

The step before the assertion draws six frames after the boss is
deepened and expects the checks to be still out. It reads as a count of
frames standing in for a time: on a loaded machine the door may answer
within them. It failed the same way in a second full run. Running only
`properties_pane_tests` three times at `--test-threads 3`, one run was
green and the others each failed one different test:
`plane_marks::a_re_pick_of_a_draft_draws_its_pull` and
`review_an_undo_while_the_door_is_out_says_what_was_proved`. So it looks
like a class (tests that count frames while a background job runs), not
one test; each passes alone.

Filed by the UX lane fixing the click-selects row (PR 12520).
