---
id: an-extrude-pressed-while-its-profile-is-worked-out-is-a-centimetre-deep
kind: issue
title: An extrude pressed while its profile is still being worked out is a centimetre deep, whatever its size
status: closed
opened: 2026-12-24
priority: P2
cost: E
closed: 2026-12-24
pr: 10755
---

The Extrude button's depth is a quarter of the profile's longer side, read off the landed run. While a run is awaited there is no size to read (`crates/viewer/src/pane/create.rs:3369`), so the depth is `NOTHING_DRAWN`, a centimetre, and nobody is told. A person who types a width and presses Extrude before the run lands gets a depth that has nothing to do with the profile. The slower the document, the wider that gap.

The slow row `viewer::all review_9997::driven::an_extrude_made_by_the_landing_press_reads_the_new_profile` (`crates/viewer/tests/review_9997.rs`) meets it: it gives the worker thread two frames to land the width, and on a busy machine that is not always enough. It read 0.01 where it wants 0.005 once in about 28 runs beside other builds, and passes alone.

Found by the lane on PR 10479, which does not touch the button. Two ways out: the depth is read off the recipe where the run is awaited, or the press waits for the run. The row should then wait for the run and not count frames.

## Closed (2026-12-24)

The press works the profile out by itself and takes its depth from it (`read_profile` in `crates/viewer/src/session.rs`). Where the profile is drawn on a body, or traces one, the button is greyed and says that the last change is not evaluated yet, since the body can take any time. A profile with no value, or whose frame fails, closes the button with its reason. Rows: `an_extrude_pressed_while_a_run_is_awaited_is_as_deep_as_its_profile_asks` and `an_extrude_of_a_changed_profile_on_a_body_says_that_it_waits`, through the app's own frames; `review_9997`'s row waits for the run in place of two frames.
