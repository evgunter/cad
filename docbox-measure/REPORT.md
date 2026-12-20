# Document box: lost correlation or real spread? (measurement, scratch)

Branch `embed/document-box-measure` off `origin/main` @ 3c66131e17. Never for main.
Gate profile (opt-level 1, LTO off), default ε. The gate's embedding ask is
logged and passed (`CAD_GATE_LOG`, `AtRestBody::validate`, depth 40, 65,536 pairs).

## Instruments (all scratch)
- `geom-core` `sym::read::scratch_expression`: a `Sym` node's first-order
  enclosure over the leaf (the read door's method 1) and the node re-valued
  at 5 members spread along the moving bracket (`point::evaluate`).
  Both documents have ONE moving parameter, so the 5 include both corners.
- `clearance::boundary_of`: each plane vertex's chart coordinates computed
  in `T` (`(p − origin)·u_ref`, `·v_ref` at `Sym<Interval>`), logged with
  value bracket, expression enclosure and members (`VERTEX`).
- `present_plane`: the `along` span refusal (`ALONG`), the corner's
  `short_of_the_far_end` (`FAREND`), every `Local(None)` return by line.
- Split counts by site and certificate arm per ask.
- `CAD_DOCBOX_DOOR`: `CertifiedNoting::of` meets the value with the
  expression's first-order enclosure (the PR 8421 interim, at the lift).

## Slab (1 of 24 asks refuses, Budget Pairs, 5v1/6v1, Sym<Interval>)
Leaf δ ∈ [−0.1, 0.1], depth 1 + δ. Chart frame origin at mid-depth.
- Shared edge's top end, chart v: value [0.35, 0.65]; expression
  [0.45, 0.55]; members 0.45 … 0.55. Bottom end: [−0.55, −0.45] in all three.
  The top end reads `d − d/2`: a lost correlation.
- 234 distinct `along` refusals in the refusing ask: every one decides at
  every member (least margin 0.325 m against a band of 1e-8), and main's own
  formula decides on all 234 when fed the expression's end enclosures
  (e.g. main [−0.15, 1.05] → [0.218, 0.747]).
- 278 distinct corner far-end refusals: all decide at every member (least
  0.5 m) and with expression ends (e.g. [0.289, 1.344]).
- With `CAD_DOCBOX_DOOR` on, nothing moves (1 of 24): the lift is tight, but
  `present_plane`'s chart closure (`d = p − origin`) subtracts two values
  lifted separately and re-forms the same width.

## Round hole (10 of 20 refuse, Budget Pairs, all Sym<Interval>)
Leaf: one parameter over [0, 0.09375]. The notch vertex 9v1 is at chart
(0.5, v) with v ∈ [−0.125, −0.031]: value = expression = member range. A real
spread, not a lost one (the edge's other end is fixed).
All 10 asks spend their splits on the departure arm of four plane pairs
(1v1, 2v1) × (3v3, 4v1).
- Asks 5, 7: `along` 5,521 distinct refusals, 5,518 decide at every member;
  the cone's far end (injective.rs:8487 here) on 3v3 34k, the frame
  coordinates' certification (8484) on 4v1 11k.
- Asks 8, 10, 14, 16: the corner's convexity `leans_in` (8227) and the cap's
  `base` (8028) on 1v1/2v1, about 4k to 10k each; not member-checked.
- Asks 11, 13, 17, 19: under 1,100 `present_plane` refusals against ~60k
  departure splits: the faces present and no separator certifies. Not traced.
- The `along` cells that straddle: beside the notch vertex, past the edge
  8v1→9v1's end at some members and inside at others (e.g. member margins
  0.0264 … −0.0045), or past it at all members; at every member those cells
  are ≥ ~0.05 clear of the edge and the vertex, so the edge is "local" to
  them only through its enclosure over the family.

## Where Sym<Interval> drops to an enclosure (origin/main @ 3c66131e17)
- `crates/topo/src/clearance.rs:6077` (`boundary_of`, vertices),
  `:6189` (edge carriers), `:5856` (`carrier_lifted`, the plane's frame);
  all through `geom-core/src/lift.rs:113` (`CertifiedNoting::of`,
  `Interval::from_certified`).
- The width re-forms at `crates/topo/src/injective.rs:7950`
  (`present_plane`'s `chart`, `let d = p - origin;`), then `:8083`
  (`inside`) and `:8301` (`short_of_the_far_end`).
