---
id: a-press-offered-by-the-checks-window-is-worked-out-again-under-load
kind: issue
title: viewer: the first of many offered acts is now and then worked out again at the press, when the suite runs in parallel
status: open
opened: 2026-12-26
---


`review_11044::driven::the_first_of_many_offered_acts_is_pressed_for_nothing`
(`crates/viewer/tests/review_11044.rs:390`) found two nodes recomputed where
it asks for none, once, in a run of the whole viewer suite on a loaded
four-core machine. Run alone it passed five times of five. The run was on
`sketching/drawn-numbers`, whose documents there hold no sketched number, and
it was not tried on main.

Read: a trial's work is kept for as long as its offer holds on to it, so an
offer made again between the settle and the press would do it. Not run down.
