---
id: main-red-the-endpoint-census-reads-421-in-injective-against-a-pin-of-417-after-pr-9422
kind: issue
title: main red: the certified-endpoint census reads injective.rs at 421/176 against its pin of 417/176 after PR 9422
status: closed
closed: 2026-12-16
pr: 9458
branch: embedchart/census-pin-injective
opened: 2026-12-15
priority: P0
cost: E
---


## Finding

On main (probe 49657666264, `geom-core`
`certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`,
`slow=true`), the census reads `crates/topo/src/injective.rs` at
(421, 176) against its roster pin of (417, 176)
(`crates/geom-core/tests/certified_endpoint_census.rs`, the
`"crates/topo/src/injective.rs"` row). Every other file matches.

PR 9422 (`embedchart/spiric-exit`, merged 2026-12-15T21:22Z) is the only
change to `injective.rs` between `7f2e65dce2` (where the census was green,
probe 49646641242 on a branch carrying that main) and main. It adds
endpoint reads in the spiric cap's closed form: `(radii[0] - radii[1]).lo()`,
`radii[1].lo()`, `ha.lo()` and `ha.hi()`. The roster pin was not moved.
The four are uncounted, not unasked: whether each asks `is_certified()`
by name or is argued safe at its site is the fix's to say.

Every PR's slow set that touches the gate now shows this red. PR 9355
(EMBEDWALK) merged over it as main's (gate 49653772891).

## Fix

Disposition the four reads in `injective.rs`'s roster note and re-pin
the row at what they make it.

## Closed (2026-12-16, lane `embedchart/census-pin-injective`)

Measured on main `e758923fa5`: the census read `injective.rs` at
(429, 176), not 421. Twelve reads asked nothing, and a per-site probe at
each first-parent merge since `7f2e65dce2` placed them in three PRs:

- **PR 9422** (spiric exit), 4, safe at their sites:
  - `CapImage::of`'s gate (2) admits a form and decides nothing. Every
    value `psi` forms names all three radii, and is decided through
    `over` (asks) or `is_zero`'s `decide` (refuses).
  - `CapImage::psi`'s σ (2) chooses the height's sign. `e2` names `ha`,
    so `over(spine, small)` refuses a height that does not certify.
- **PR 9443** (fat bar), 2, safe: `next_image`'s span is a parameter read
  of the edge's lifted span, admitted by `boundary_of` only where it
  certifies (class 2).
- **PR 9408** (straight-rounding), 6, NOT safe as written:
  `on_both_carriers` decided a vertex on a carrier from the implicit's
  value's ends with no `is_certified()` ask, and that decision lets
  `parted_at_its_vertex` certify. It now asks; the six count as asking.
  This is the interim ask: `on_both_carriers` is retired by the keel
  design Ev agreed in PR 9439, carried by
  `work/embedchart/a-straight-corner-of-two-stored-lines-one-only-to-a-rounding-is-read-as-two-pieces.md`
  (lane `embedchart/keel-e`). Pinned by a fourth
  leg of `a_shared_vertex_is_decided_on_a_carrier_only_as_a_rounding`
  (a vertex on the plane whose height is `trv(0.0)`, red with the ask
  dropped).

Roster row re-pinned at (429, 182), its note naming all twelve.

