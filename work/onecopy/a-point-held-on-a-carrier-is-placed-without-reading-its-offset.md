---
id: a-point-held-on-a-carrier-is-placed-without-reading-its-offset
kind: issue
title: A point trusted on a face's carrier is placed on a plane without its offset being read, so one in band is placed silently
status: open
opened: 2026-12-24
priority: P2
cost: M
---

`carrier-held-points-are-trusted-not-decided` chose to trust a caller that
holds a point on a face's carrier, and named what would flip the choice to
deciding: a trusting site that reads a point non-`Zero`. That has happened
(`the-boolean-holds-another-cells-point-on-a-carrier-by-construction`). Its
sites now state the premise that is true. The premise is only a debug check,
but for a settled point on a curved face that reads definitely off it: where
debug assertions are off, that is `OffCarrier` too, and its callers refuse.

**What is settled is not asked again (PR 10706).** The premise a site states
is one of two. `Held::settled`: another quantity decided the point `Zero`, or
a record did, so nothing measures it again and a curved face reads its region
alone. `Held::in_band`: the point's own offset did not decide, which settles
nothing. Four sites hold a point so: the two readings of a face at a pierce
(`crates/topo/src/boolean/vtxfac.rs`), a section's witness
(`boolean::ops::place_witness`) and a tangency's node (`boolean::node::placed`).
A curved face reads its carrier there and refuses in band. What is below is
about these points, and a plane's.

**What is left open.**

- **A planar point in band is placed silently.** `contain::placement_unheld`
  asks a plane's `contfp_decided`, which reads the region and never the
  offset. A curved face reads its carrier and refuses. So `Held::in_band`
  answers `In` on a plane and escalates on a cylinder. The review of
  PR 10354 swept `vertex_on_face`: 24 holds in band, and all 24 unions ended
  in a typed refusal, but by a neighbouring crossing and not by the vertex's
  own reading. No wrong body is known.
- **Planar doors with no premise at all**: `place_meeting`
  (`crates/topo/src/boolean/face_reading.rs:773`), the middle of a lying
  piece (`crates/topo/src/boolean/reduce.rs:2172`), and the section circle's
  witness (`crates/topo/src/boolean/ops.rs:7803`).
- **The dispatch written by hand**: `place`
  (`crates/topo/src/cell_region.rs:357`) checks a held station and then
  matches plane against curved itself, beside `placement_on_carrier`.
- **Which premise a site states is held by few rows.** Turned to `in_band`
  one at a time, `settled` at ten sites reds none of the unit rows that the
  review of PR 10706 ran, nor, at the five it also ran end to end, any
  operation of a cut torus: `curved_midpoint`, `landing`,
  `ends_of_a_lying_curve` and `factored_crossing` (`boolean/reduce.rs`),
  `fate::lies` and `fate::rehome`, `overlap`, `rim_wedge`, the census's
  `placed` and `ops::piece_reading`. A site sorted wrongly would refuse a
  point in band that is settled, or place one that is not, and no row would
  say so.
- **`Held::decided` takes any margin.** Nothing ties it to the surface the
  point is then checked against. `one_run_vertices` handed it a margin
  decided on the cut plane for a face wearing another plane, and the split
  panicked.

**The switch.** One door decides the point against the surface it is placed
on, as `contain::placement_region_first` does for a split's vertex: `Zero`
is placed, in band refuses typed, definitely off is the caller's to answer,
as a fault where a construction held the point. The door mints the decided
premise itself, so no caller hands it a margin. Read the region first: the
offset of a point the region already puts outside asks nothing, and reading
it first refuses splits that build
(`a_corner_beside_a_tilted_cut_face_is_outside_it`).

It moves outcomes: a planar vertex in band refuses where it is now placed.
Count what moves over the suites before choosing, and measure the logged
decisions it adds.
