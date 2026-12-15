---
id: the-corner-order-up-branch-moves-the-endpoint-census
kind: issue
title: embed/corner-order-up moves the certified endpoint census: injective.rs reads 373/147 against a pin of 364/141, and order_two.rs (2/2) is on no roster line
status: closed
priority: P2
cost: E
opened: 2026-12-12
closed: 2026-12-14
---


## Finding

Found by EMBEDCORNER's lane `embedcorner/horn-one-end` (2026-12-12),
which stacks on `embed/corner-order-up` (`42d8d1c18d`). Running
`geom-core`'s `certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`
(`crates/geom-core/tests/certified_endpoint_census.rs`, the roster's
`crates/topo/src/injective.rs` line) on that branch fails:

- `crates/topo/src/injective.rs`: 373 reads, 147 asking, against the
  pinned 364 and 141;
- `crates/topo/src/order_two.rs`: 2 reads, 2 asking, a file the roster
  does not list.

The horn lane's own diff moves no count: its one `.lo()`/`.hi()` line is
the same read reflowed. CI runs the census only on a PR that edits its
file, so neither EMBED's branch nor a PR stacked on it goes red there;
the nightly will once the branch lands.

## What a fix needs

Disposition the nine new reads and six new asking sites in
`injective.rs` at their sites (as PRs 8827 and 8843 did), add
`order_two.rs` to the roster, and re-pin, in EMBED's unit
`a-straight-angle-corner-of-one-face-is-read-one-order-up` before it
lands.

## Closed

EMBED's unit landed on main as PR 9110 (`d1d65ecfa3`) with the census
re-pinned: `injective.rs` at 366/142 and `order_two.rs` rostered at 2/2.
On `embedcorner/horn-one-end` with main merged in, the census passes.
