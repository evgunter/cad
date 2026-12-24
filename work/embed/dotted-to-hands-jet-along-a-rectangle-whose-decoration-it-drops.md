---
id: dotted-to-hands-jet-along-a-rectangle-whose-decoration-it-drops
kind: issue
title: dotted_to hands jet_along the chart rectangle's ends as f64s, so an uncertified rectangle would be read as a certified one
status: closed
opened: 2026-12-22
priority: P3
cost: E
closed: 2026-12-22
---

`Presented::dotted_to` (`crates/topo/src/injective.rs:4474`) maps a cell
to a chart rectangle `(u, v)` and hands `Surface::jet_along` its four
ends as `f64`s (`:4496`). An enclosure that does not certify carries
ordinary ends, so its decoration is lost there and the jet would be read
as certified.

**No case today** (read at each site that builds a `Map::Affine`, main
`cf43dad81f`): a chart's own rectangle is `f64` ends; `quadrant` asks the
cell it reads off its origin and axes; every other affine map is a
plane's (`present_plane`, `chart_line`), whose arm of `jet_along` reads
neither `u` nor `v`. So the safety is a property of the callers, held by
the endpoint census's disposition and by nothing at the function.

**The fix**: ask `u` and `v` before `jet_along`, and read the world jets
where either does not certify. Those take the enclosures whole, so the
decoration reaches the reader. No verdict moves. Then shorten the
disposition in `crates/geom-core/tests/certified_endpoint_census.rs`.

## Closed 2026-12-22

`dotted_to` reads the rectangle's ends through `certified_lo`/`certified_hi`, so a rectangle that does not certify hands `jet_along` `NaN` ends and no jet is read as certified.
