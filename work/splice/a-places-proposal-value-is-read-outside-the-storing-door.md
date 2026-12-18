---
id: a-places-proposal-value-is-read-outside-the-storing-door
kind: issue
title: Place::value hands a proposal's candidate out on the value channel, outside the storing door
status: open
opened: 2026-12-14
priority: P3
cost: M
---


Found by the delta review of PR 9200 (SCALAR, `scalar/the-door-takes-the-enclosure`, note F), filed there as this program's ground (`crates/geom-brep/src/curve_face/cross.rs`).

`geom_brep::curve_face::Place::value` returns a proposal's candidate (`Proposal::candidate`) as `T::Value`, which is `T` itself at `f64` and `Interval`. So a searched root's number leaves the table without passing the storing door (`Place::stored`, `geom_core::solved::decide_admit`). The door is the only way to a `Stored`, not to the number. Its production readers, each to place or choose a meeting, never to store it:

- `geom_brep::curve_face::spiric_plane` (`OnSpan::Inside => m.place.value()`);
- `conic_oracle`;
- `carrier_distance`;
- `plane_crossing`;
- `curve_pair::on_surface` (`OnEdge::Inside { t: m.place.value() }`);
- topo's `offset_derive::plane_spline_root`, to pick the root nearest its seed.

The question for this row: which of them only compare (DL5.1, which allows that), and which hand the number on to something that stores or decides along it. `OnEdge::Inside { t }` is the one to read first. PR 9200 answered the same question for its own `BesideEnd::value` by naming its one reader.
