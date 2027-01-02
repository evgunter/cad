---
id: a-spline-edge-cut-beside-its-turn-and-a-knot-is-not-read-again
kind: issue
title: A spline edge that touches a plane beside a knot, and is cut within a fraction of √ε of the touch, is refused where its halves are read again
status: open
opened: 2026-12-29
priority: P2
cost: M
---


A spline edge that turns back from a plane is one touch where the turn stands
within the band's zero, inside a knot span or at a knot
(`crates/geom-brep/src/curve_face/composite/walk.rs`). Two things beside a knot
still leave a window.

- **A cut beside the touch.** The edge is cut within the band of the plane, but
  not at its turn, and the knot stands between the cut and the turn or just past
  it. The end's run then crosses the knot, and the half is refused. Read for the
  quadratics of `touch_rows.rs` with their knot at t = 0.5 and their turn on it,
  or 1e-5 or a rounding from it, cut at 0.1·√ε either side of the touch, ε 1e-9
  and its neighbours (`each_half_of_a_carrier_split_at_its_touch_touches_at_the_split`,
  which states the window). Cut at the touch itself, both halves are read, and
  that is where the Boolean cuts.
- **A plane 30 ε past the touch.** The edge crosses it twice, about √(30 ε)
  either side of the knot. A crossing's reach is sized by the greatest speed over
  its whole piece, so the two may be read as one place (`PlaceWhy::Reach`) and
  the pair refused (`a_turn_is_read_against_the_band_wherever_it_stands`, at
  ±30 ε). At 10⁴ ε the two are read apart.

Nothing is read wrongly in either. Done: the first by a run read over the knot as
a turn is, the second by a speed over the crossing's own bracket.
