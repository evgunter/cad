---
id: a-change-across-a-jump-within-the-ambiguity-band-is-placed-a-band-off
kind: issue
title: Where two walls' lean jumps over a stretch between one and ten bands long, the change of sign is placed more than a band from it
status: open
opened: 2026-12-29
priority: P4
cost: M
---


Met by the lane of PR 12204 while it ran fuzz rows at the least ε. Main reads the same.

`CAD_FUZZ_SEED=0x062c796854dae196 CAD_TOLERANCE_EPS=1.37e-12 cargo test -p geom-brep --lib the_changes_of_two_walls`, on 611e5595b7f (the row's draws have changed since)

`the_changes_of_two_walls_are_where_their_sine_changes_sign` (`crates/geom-brep/src/contact/two_walls_rows.rs`) reds: the one change is placed at 9.842673932035447e-3, and with each wall slid by up to ε the margin there still runs from -5.6e-2 to -2.1e-3, so it is not within the band of zero.

The two walls have breakpoints at 9.842673930220924e-3 and 9.842673933712244e-3, 3.5e-12 apart, which is 2.5 ε. The sine goes from -0.32 before them to about 4e-12 after, so it jumps over a stretch that is neither within the band nor decided to be past it. `root` (`crates/geom-brep/src/contact/change.rs`) finds the change at the start of the cut after the stretch, where the sine is a rounding past zero, and the Newton step that forms the place (`place_at`, beside it) then goes 1.7e-12 back into the stretch, 1.2 ε from the cut it was read in.

A sign that jumps has no place and is refused. This one is let through since the step is short as a part of its cut (`SETTLED`), and is asked nothing in metres.

It is one draw of a synthetic pair of walls with breakpoints near the band. Fewer than two hundred runs of the row at the least ε met it once. No loft has shown it.
