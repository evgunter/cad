---
id: topo-stands-and-shell-moved-walls-re-spell-a-conics-frame-by-kind
kind: issue
title: stands::line_meetings re-spells a conic's frame per kind instead of reading Curve3::conic
status: open
opened: 2026-11-03
priority: P4
cost: E
---


`line_meetings` (`crates/topo/src/stands.rs`) has a `Curve3::Circle` arm
and a `Curve3::Ellipse` arm that each take the frame apart and hand it to a
local `conic` closure, which rebuilds `v = axis.cross(u)`. One arm that
reads `carrier.conic()` and its semi-axis vectors covers both.

Its twin in `shell::moved_walls` is done: `EdgeArc::Conic` holds the
carrier and the two kinds share one arm.

Found by the PCERT sweep for `harmonic3-circle-and-ellipse-arms-re-spell-conic-of`.
`stands.rs` has no owning program in `work.py territory`.
