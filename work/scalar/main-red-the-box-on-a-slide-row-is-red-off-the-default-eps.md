---
id: main-red-the-box-on-a-slide-row-is-red-off-the-default-eps
kind: issue
title: Main red at 1e-6 and the least eps: a box on a slide places only where its shortest member does
status: open
opened: 2026-12-25
priority: P1
---


`a_placements_pole_is_read_at_its_shortest_arm_interval::a_box_on_a_slide_places_only_where_its_shortest_member_does`
(`crates/editor-core/tests/a_placements_pole_is_read_at_its_shortest_arm_interval.rs:126`),
added by PR 10934. Run on main alone at `f85c72e16`: green at 1e-9, and red at

- 1e-6: `places(tilt, 5e-3) && places(tilt, 1e-2)` fails (line 129);
- 1.37e-12: `!places(tilt, 0.0) && !places(tilt, 1e-5)` fails (line 128).

The tilts are fixed (3e-5, 2.2e-5, 5e-5) over a cube of 1e-4, which lies in the
band at 1e-9 only. Stated in ε instead (3, 2.2 and 5 times ε over 1e-4), the row
is green at 1e-9 and 1e-6, and still red at 1.37e-12, now at line 129's
assertion: a tilt of about 4e-8 does not place at a slide of 5e-3 or 1e-2, where
the lever clears the band many times over. Not looked into: why. The geom-core
row of the same PR is red at the same ε, also at the arm that should turn
(`main-red-the-pole-over-a-box-row-does-not-turn-at-the-least-eps`).

It turns the app job red for each PR that runs the ε-sensitive set of
`editor-core`.

**Done** when the row passes at 1e-9, 1e-6 and the least ε.
