---
id: a-curve-zero-trusts-a-shared-arc-on-both-faces-past-their-carrier-residual
kind: issue
title: A curve zero trusts the shared arc as lying on both faces without reading the carriers' residual: asked at a band tighter than the residual, pairs holding a transversal crossing certify
status: open
opened: 2026-12-21
priority: P2
cost: M
design: true
---


## Finding (review of PR 9676, reviewer B's F1, 2026-12-21)

The fixture is `node_lens(1, π/2, δ)` with `δ = ε/4`
(`crates/topo/src/node_lens.rs`, `moved_top_piece`). `B`'s radius is
moved by `δ`, so the lune's carrier is off `A`'s wall by `δ`, and the
wall `W` and the lune `L` cross transversally about `δ` from the arc
they share. The edges are the equal walls' ellipses, so they lie on
`A` and off `B` by `δ`. The pin it builds on is
`clearance::lens_pencil_rows::a_lens_with_a_carrier_moved_is_read_within_the_band_and_refuses_past_it`
(`crates/topo/src/clearance.rs:14456` at PR 9676's head; the review
cited it at :14541).

Asked at `Band(δ/100, δ/10)` and at `Band(δ, 4δ)`, both tighter than
the carrier residual `δ`:
- **256 and 169** routed cell pairs that hold a point of the crossing
  are `strip = Certified`. This is new in PR 9676: on main these split.
- **230** non-routed pairs are already `Certified` on main, through
  `certify_pair_in` with `Near::of`.

In both cases the curve zero (`Zero::Curve`, `present_curved`) takes
the shared arc as lying on both faces and does not read the carriers'
residual along it, so a separator vanishing on the arc signs across a
crossing that lies within the residual of it.

At body level the walk still refuses `SecondOrder` at the node `1v1`
first, so no body verdict shows it.

**The open question.** Is asking an at-rest body at a band tighter
than its own carrier residual in contract? The at-rest gate holds the
residual within the body's tolerance, and the band asked here is
tighter than that.
- If it is not in contract, this is a precondition to state where
  `embedded` and the certificate take their band.
- If it is, this is an unsoundness class: a certificate that reads a
  shared edge as on both faces past their residual. The next step is a
  body with no node to mask it, for example two unequal cylinders whose
  section edge lies on one carrier and off the other by the residual.

Not fixed here.

2026-12-24, tracker clean-up: `design` set. The first step is a ruling on whether a band tighter than the carrier residual is in contract.

## Read 2026-12-26 (nothing run)

- On the open question, the code's own text does not forbid such a band.
  `clearance::embedded`'s docs, "`band` beside a verdict decided at a
  tolerance", say "Nothing ties the two: `of`'s facts carry no tolerance",
  and that `band` "is the question's own".
- They warn of one consequence only: an edge's class and a singular vertex
  were read at the verdict's tolerance. The carriers' residual along a
  shared edge is not named, so this row's case is neither a stated
  precondition nor a stated limit today.
