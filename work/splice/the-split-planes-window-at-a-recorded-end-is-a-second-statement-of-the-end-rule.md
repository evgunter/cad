---
id: the-split-planes-window-at-a-recorded-end-is-a-second-statement-of-the-end-rule
kind: issue
title: classify's window at a recorded end reads a gap-chord root as the vertex's by the record alone, a second statement of the end rule
status: closed
pr: 9688
branch: splice/one-owner-of-an-end
opened: 2026-11-30
priority: P1
cost: M
closed: 2026-12-21
---


Found by the `one-end-rule-for-every-lane` lane (2026-11-30), sweeping the readers of a root near a span's end.

## What

`topo::splitting::classify::edge_roots` has an end rule of its own. Where `cross` refuses with a placement window (a root whose chord to an end is in the band's gap) and a vertex of the edge is recorded on the split plane, `window_at_an_end` reads the window as that vertex's: "a root in band of a vertex on the plane is the vertex's". Its premise is the vertex's record, and it reads no run.

The end rule (C5's curve × face clause, `crates/geom-brep/README.md`; `geom_brep::curve_pair::Span::place_root`) gives a root to an end only where a run everywhere decided on the object joins them. Since that rule landed, `cross` gives such a root to the end itself and no window is left, so this path is reached only by a window the run's certificate did not certify (and a run-joined end is read by that end's own vertex's record, `ends_recorded`): a run whose greatest distance stands near the band's zero, two roots in band of each other at the end, or a spline composite's stretch. On those the record alone still decides.

The row `a_window_at_a_vertex_on_the_plane_is_the_vertexs_and_elsewhere_refuses` now passes through `cross`'s joined end and never reaches `window_at_an_end`. Whether another row still reaches the window path on a plane-crossing window is not measured.

## Where

- `crates/topo/src/splitting/classify.rs`: `edge_roots`, `window_at_an_end`.

## What to decide

Whether the window path may be deleted for the plane-crossing door (every window left is one the rule refuses), and what the spline composite's end stretch reads once the stretch reading (`a-stretch-near-a-faces-boundary-is-read-by-the-boundary-pass-and-the-door`) lands. `classify.rs` is shared ground (`python3 scripts/work.py territory --files -`); the row is on SPLICE's slate because the rule is.

## Closed

PR 9688 (`one-owner-of-an-end`), 2026-12-21. `edge_roots`' window arm and `curve_face::window_at_an_end`, its only caller, are deleted, and with them the line short-circuit in `insert_crossings` that skipped a line with an end recorded on the plane. A window left at an end, a spline composite's end stretch included, refuses `CrossingEscalated` like any other window. The joined arm's record check stays: a root `cross` gives an end by a run is that end's, and the end's vertex must agree (`curve_face::ends_agree`).

`classify::a_dip_beside_a_vertex_on_the_plane_is_its_only_by_the_end_rule` measures what the window arm decided. A conic edge has a vertex recorded on the split plane and dips across the plane beside it. Past the band, main answered no crossing (`Ok(([], true))`, swallowed by the window arm), and the branch refuses on the second root's chord. A dip within the zero band is the vertex's. A `4ε` dip already refused at that pose on main, its belly in the gap, so the window arm only ever swallowed dips past the band.

The row this section's measurement names is now `a_joined_root_beside_a_vertex_on_the_plane_is_its_ends_and_off_it_contradicts` (renamed in PR 9688's fix pass, since no window arm is left for it to read).
