---
id: a-tangent-circle-is-placed-against-the-region-by-its-covering-ball
kind: issue
title: A tangent circle is placed against the region by its covering ball, so a region inside the circle's ball and clear of the circle keeps its tangency
status: open
opened: 2026-12-24
priority: P3
cost: E
---


Filed by the tangent-circle-clear lane (`sectcone/tangent-circle-clear`), the remainder of `a-tangent-circle-listed-whatever-the-region-reads-r-tan-past-it`.

## What

The arms read over a bounded side's ball list a tangent circle, and keep its tangency, only where the operation's region is not decided clear of the circle's covering ball (`crates/geom-brep/src/pair_section.rs` `locus_listed`, reading `cylinders::closed_form_ball` through `cylinders::placement`, the test every closed form's listing takes). A circle's ball is its disc's: a region inside that ball but clear of the circle itself (a small ball about the common axis, between the circle and its centre, or above the disc) is not decided clear, so the circle stays listed and the guard reads R-tan there as on main. The figure-eight of cylinder × sphere and cone × torus's tangent component are read against the bounded side's ball, coarser still.

A tighter test reads the region's distance from the circle itself, `√(h² + (ρ − r)²)` for the region's centre at height `h` over the circle's plane and `ρ` from its axis. The circle's centre and frame are not read directly (`geom::Circle::frame` is a disallowed method: "read where the circle is through its readings"), so the test wants a reading of the circle that answers that distance.

## Done when

A tangent circle the region is decided clear of, from any side, is not listed and leaves no tangency, pinned by a region about the axis inside the circle's disc and one above it, both operand orders, at ε 1e-6, 1e-9 and 1e-12.
