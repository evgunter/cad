---
id: the-callee-question-mark-gate-cannot-see-a-question-mark-after-a-closure-that-takes-the-band
kind: issue
title: The callee question-mark gate cannot see a ? on a call whose band is read inside a closure
status: closed
opened: 2026-12-03
closed: 2026-12-24
priority: P2
---


Found by the two reviews of PR 7746 (SCALAR's crossing-parameter unit), their m5 and F6; filed by that PR's fix pass on the gate's owner, 2026-12-03.

`scripts/gates/escalation-question-marks.sh` holds each `?` that returns an escalation from a callee that decides (its callee shape; until the census conversion each was counted per file in `escalation-question-marks-callee.counts`, now each carries a `// question-mark:` marker). PR 7746 moved two containment readings behind `topo::contain::placed_within_reach(candidates, band, |band| read(.., band), ..)`: the callee that decides is called inside the closure, at the band the reach moved, and the `?` that returns its escalation stands after `placed_within_reach(..)`.

- `crates/topo/src/boolean/face_reading.rs`, `face_crossings`: `placed_within_reach(.., |band| place_meeting(.., band), ..)?`. The count went 4 → 3.
- `crates/topo/src/boolean/reduce.rs`, `spline_interior`: the same shape, now through `meeting_on_rim(..).map_err(esc_y)?`. The count went 5 → 4.

Neither `?` went away. Each still returns the containment's escalation ahead of the readings after it; the matcher reads a band argument at the call the `?` is on, and here the band is the closure's parameter, so it does not see a deciding callee. The counts were lowered because the gate reds on slack, and each entry says why.

What it asks: the matcher follows a closure that takes a `Band` into the call it makes (as the rung register already follows a parameter reader), or `placed_within_reach` is registered as a deciding callee by name, and the two entries go back up by one.

**2026-12-22 (SCALAR's trim-side unit).** `placed_within_reach` and `meeting_on_rim` are gone. Both `?`s now stand on a call that reads the band directly (`face_crossings` on `trim_side(.., band)`, `spline_interior` on `curved_boundary_containment(.., band)`), and each carries its `question-mark:` marker. The gate's blind spot is unchanged, but neither site cited above shows it any more.

## Closed (2026-12-24, tracker clean-up): moot

`placed_within_reach` and `meeting_on_rim`, the two calls that hid a `?` from the gate, are gone, and both sites now carry their `question-mark:` markers. No site of the shape is known, and the gate's header lists the calls it cannot see.
