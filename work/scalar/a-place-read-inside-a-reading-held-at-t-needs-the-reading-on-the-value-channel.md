---
id: a-place-read-inside-a-reading-held-at-t-needs-the-reading-on-the-value-channel
kind: issue
title: A place read inside a reading held at T: the reading has to run on the value channel first
status: closed
opened: 2026-11-20
priority: P2
cost: M
closed: 2026-12-25
pr: 11127
---


Found by `a-place-is-an-f64-argument-answered-on-the-value-channel`. Each site below is a place by DL5.2 (`crates/geom-core/README.md`): an `f64` the code chose to evaluate at, whose reading ends in a decision. Each still enters as `T::from_computed`, because what it evaluates is handed to a reading that runs at `T` beside values with real tangents, so handing it to a place-taking evaluator (`geom`'s `eval_at`, which exists only at a scalar that carries no tangent, after the geometry's `value_view()`) means moving that whole reading there, not the site.

- `topo/src/pcurves_rings.rs`, `Outer::side`: the window `v ± rv` the chart's arms are read over; the arms go to `ray_parity_as` with the chain's `T` pieces. Classified by `a-value-view-door-may-return-a-number-and-spline-walls-feet-do`: a place held as a `T`, and nothing built on it is stored or returned (`rv`, the window's ends and the arms are locals; `side` returns `Side`, and its one caller keeps `shift.deck`, integer counts). Moving it means moving `arms` and `ray_parity_as` to the value view together, since the arms are read beside the chain's pieces.
- `topo/src/chart_region.rs`, `interior_witness`'s stage 2 (two calls): the candidate `(x, y)` is a plane point handed to `contain::contfp` on the bodies at `T`. The bound is `Decide + Bounds`, which admits a dual, so `eval_at` (bounded `Value = T`) is not available. A bound that excludes a dual and states `Value = T` would make it so; `Certifies` as PR 7190 declares it (`Decide + Sealed`) does not state the equation.
- `sweep/src/blend/reach.rs`, `Cell::new` and the two `corner` closures: **done, 2026-12-24** (`scalar/a-place-enters-as-a-place-2`). `band_reach` builds the reaches at `T`, then reads them over cells on the value channel (`read_cells`), where a corner enters by `from_place` at one step (`box_corner`). Those readings read brackets, and `geom_core::Bounds::on_value` runs them for a caller that holds the scalar's own.
- `geom-brep/src/pair_section/ruling.rs`, `Cell::new` (two calls): a cell's end angles, at `T: Real`, where the cell's cosine and sine are read. Not every use of a cell is a decision. Three groups leave the sweep:
  1. `Swept::witness` and the cut ends, which `SectionComponent` holds as points at `T`. Every reader traced decides on them or starts an `f64` march from them.
  2. `RuledCone::crossing`, a cone pair's crossing at the angle the sweep *found*, which `SectionNode` holds and `topo` stores as a vertex's point.
  3. `Nodes::end` (`pair_section/cones.rs`), a node's index, line and sense: a selection.

  The first and third are `the-ruling-sweep-reads-its-cells-at-t-and-hands-out-selections-as-t-points`'s, the second `a-cone-pairs-crossing-is-stored-at-its-found-angle-as-if-the-angle-stood-still`'s.

Whether any of these readings keeps what it evaluates was traced by reading only (consumers named above); the one found stored in a body is `RuledCone::crossing`'s.

`topo/src/ring_path/spline_wall.rs` was on this list (`SplineWall::outward`, `SplineWall::piece`) and is done: the wall, its pieces and its paths are declared over a scalar with no tangent (`V: Real<Value = V>`), a build reaches them as `SplineWall<T::Value>`, and its readers are handed a lean's `Sign` and a parity (`ring_path::CarrierPath`). That is the shape the sites above are owed: the reading that holds the place moves to the value view whole, and what leaves it is a selection.

**2026-12-20 (`boxfinish/place-node`, PR 9653).** A place the code
chose now has `Real::from_place` (at `Sym` a node the read door takes at
its number); a value found by iteration stays `from_computed`. Every
site this row owns enters a chosen number, so each is `from_place`'s
when it moves: `pair_section/ruling.rs` `Cell::new` (a cell end),
`sweep/src/blend/reach.rs` `new`, `prism_inside` and `band_reach` (a
cell corner), `chart_region.rs` `interior_witness` (a place read at
`T`), `pcurves_rings.rs` `Ring::side` (a chart window's half-width).
Each reader still answers for the place condition: the decision's
sign must not depend on which place was chosen.

**2026-12-24 (`scalar/a-place-enters-as-a-place`).** Done in `topo`:

- `pcurves_rings.rs`: the ring reader (`Outer`, its pieces, the arms and
  the reference point) reads at `T::Value` over the lift's images, and
  whole periods leave it. The window's half height is a place
  (`window_half`).
- `chart_region.rs` `interior_witness` is bounded as its one caller is
  (`CertifiedBounds`, which no dual meets), and stage 2's points are
  places (`witness_place`).

`sweep`'s `blend/reach.rs` (3) followed in PR 10894. What is left is
`pair_section/ruling.rs` `Cell::new` (2), in the two rows named above.

**2026-12-25 (`scalar/the-ruling-sweep-runs-on-the-value-channel`).** `Cell::new` enters its ends by `from_place` at one step (`cell_end`), on the value channel. `Cell::chosen`, which entered a chosen witness's angle at `T`, went with PR 11127: a witness is a place at `T::Value`, and is placed on a face there. No `from_computed` is left in `ruling.rs`, and none of the sites above is left either.
