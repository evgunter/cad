---
id: a-small-window-in-a-donut-is-over-the-fast-sets-time-bar
kind: issue
title: A torus row of the fast set, a_small_window_in_a_donut_is_sound, costs 2.5 s against the bar of 1.0 s, and turns every closure run red
status: open
opened: 2026-12-25
---


`sweep::all a_torus_is_claimed_once::a_small_window_in_a_donut_is_sound`
(`crates/sweep/tests/a_torus_is_claimed_once.rs:209`) is in the fast set and
costs 2.5 s on a median runner, where the bar for any fast row is 1.0 s. It came
to main on 2026-12-25 with SCALAR's count over a torus. No test fails by it, but
`closure tests (outside the gate)` is red on each PR whose closure holds `sweep`,
as on [PR 11053](https://github.com/evgunter/cad/pull/11053) (2.543 s, and
2.560 s on the next run).

**Done when** it takes a smaller sample under the bar, or stands in the slow set
of `.config/nextest.toml` with its time.
