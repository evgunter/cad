---
id: main-red-the-endpoint-census-reads-421-in-injective-against-a-pin-of-417-after-pr-9422
kind: issue
title: main red: the certified-endpoint census reads injective.rs at 421/176 against its pin of 417/176 after PR 9422
status: dispatched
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
