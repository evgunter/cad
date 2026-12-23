---
id: main-red-the-drivers-failed-revolve-row-loses-the-profiles-graph-box-one-run-in-sixty-under-load
kind: issue
title: main red (intermittent): drive::driven::a_failed_revolve_does_not_hide_the_sphere_revolved_after_it finds no graph box for its profile, about one run in sixty under load
status: open
opened: 2026-12-22
priority: P2
cost: E
---


## Finding

`viewer::all drive::driven::a_failed_revolve_does_not_hide_the_sphere_revolved_after_it`
(`crates/viewer/tests/drive.rs`) panics now and then with "the profile's
graph box is on screen": after `settle`, no run reading `Profile 1` has a
visible rectangle.

Measured on main's own head `070c2daef1` (four-core box, opt 1, six busy
loops beside it, `--stress-count 200`): 3 of 200 runs fail, all at that
line. Alone, on the UX lane's branch, 15 of 15 pass. It was met there in
one of two full runs of the viewer suite.

Not diagnosed. That it needs load suggests `settle` returns on a frame
where the graph pane has not yet placed or scrolled to its boxes, so what
is on screen then turns on how long the frames took. The first thing to
read is what `settle` waits for against what the graph pane animates by
the clock.
