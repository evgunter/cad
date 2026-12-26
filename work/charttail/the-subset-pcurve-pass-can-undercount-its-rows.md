---
id: the-subset-pcurve-pass-can-undercount-its-rows
kind: issue
title: mint_pcurves_of returns too few rows where it overwrites a dead half-edge's row in a recycled slot
status: open
opened: 2026-12-26
priority: P4
cost: E
---

`mint_pcurves_of` (`crates/topo/src/pcurves/mint.rs:2284-2288`,
test-support only) returns `body.pcurves.len()` after its writes less the
same before them, and its docs say that this is the number of rows the
named faces carry.

It comes out short where a named face's half-edge sits in a slot whose
last tenant was killed and left its row behind. `Body::drop_rows` removes
by the live key, which does not match the dead row's version, so the dead
row is still counted in `before`. The write then replaces it, and
`SecondaryMap::insert` adds to its length only for a vacant slot
(slotmap 1.1.1, `secondary.rs:317-326`). Read in the code, not
reproduced. The rows written are right; only the count is off.

What would close it: count the named faces' half-edges that carry a row
after the writes, and a row that kills an edge, mints one into its slot
and compares the two counts.
