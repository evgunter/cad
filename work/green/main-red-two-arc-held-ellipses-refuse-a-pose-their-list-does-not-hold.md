---
id: main-red-two-arc-held-ellipses-refuse-a-pose-their-list-does-not-hold
kind: issue
title: Main red (the slow set): two_arc_held_ellipses_through_one_point_meet refuses a pose in one plane that its refusing list does not hold
status: open
opened: 2026-12-27
priority: P2
cost: E
---


A slow row of `geom-brep`, red on main `f5c157f43d4` at the default ε, alone and on every
run (`cargo test -p geom-brep --lib two_arc_held_ellipses_through_one_point_meet`):

    a = 1e6, b = 1.04e3, θ = 4.807692307692308e-3, in one plane at Interval: refused,
    Escalated(geom::CarrierRead::Gap), a pose REFUSING does not list:
    ("1e-9", "two in one plane", 1000000.0, true, 5.0, "Interval", false, "geom::CarrierRead::Gap")

It fails at `crates/geom-brep/src/curve_pair/arc_held_rows.rs:2998` (`all_green`), and is the
row's only failure. It is in the slow set of `.config/nextest.toml`, so a merge's fast set does
not show it.

**Not known: what turned it.** Not bisected. `REFUSING` was last edited by PR 11771, which took
six poses off it for two fast rows
(`main-red-two-arc-held-rows-answer-poses-listed-as-refusing-at-1e-6-and-the-least-eps`); this
pose is none of the six.

**What would close it:** the pose answers again, or it is put on `REFUSING` with the reason that
it refuses. A refusal where the pose answered before is the worse reading, so what turned it is
looked for first. Found on PR 11779's hosted slow job, which has no part in it.
