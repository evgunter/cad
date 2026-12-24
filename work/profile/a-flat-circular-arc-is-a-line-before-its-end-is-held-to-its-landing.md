---
id: a-flat-circular-arc-is-a-line-before-its-end-is-held-to-its-landing
kind: issue
title: a table arc flat to the band validates as a line with its end up to 8ε over its sweep from where the arc lands, a metre in the measured case
status: open
opened: 2026-12-24
priority: P3
cost: M
---

## What

`seg::classify` (`crates/profile/src/seg.rs`) reads a table arc's
straightness (`Gate::SegmentStraightness`) before it holds the arc to its
end vertex (`check_carrier`, `Gate::ArcLanding`). An arc that reads flat
is a line from then on, so its end is never compared with where the arc
lands.

Measured at ε = 1e-9: radius 10, sweep 3e-9 rad, end vertex 1 m from the
landing. The loop validates, with a line in the arc's place. The bound is
about `miss·|Δθ|/8 ≤ ε`, since the sagitta is read off the stored chord,
which the miss lengthens. So it takes a sweep near the sweep-length
gate's floor.

The result is the straight side between the two stored vertices, which
are authoritative. What is lost is the refusal: the row's carrier and its
vertices disagree by a metre, and nothing says so.

An ellipse arc is held to its vertices first (`seg::check_ellipse`).

## What a fix has to settle

Checking the carrier first reads it for every flat arc, and a flat arc's
radius can be far past scene resolution. Such a row is a line today, and
would refuse `ArcBelowSceneResolution` or escalate. So the order cannot
simply be swapped: a flat arc's end wants a reading that does not pass
through its centre, such as the landing alone, which `Arc2::point_from`
anchors at the start.
