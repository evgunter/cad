---
id: main-red-offer-rows-neighbours-lifted-in-band-quotes-a-positive-margin
kind: issue
title: Main red: offer_rows' every_offered_tolerance_passes_just_below_it quotes a positive margin on neighbours_lifted_in_band, declared negative
status: open
opened: 2026-11-30
priority: P2
cost: E
---


Found by TANG's U2b implementer (branch `tang/pinch-u2b-node-split`),
whose diff edits `crates/topo/src/boolean/offer_rows.rs` (the
decision-site table), so its gate runs this slow-set row.

At main `5c8dcc421`, on a clean checkout with its own target
directory, `cargo nextest run -p topo --lib
every_offered_tolerance_passes_just_below_it` fails at default ε with
one false offer:

```text
false offers:
neighbours_lifted_in_band: quotes margin Some(5.500000010982831e-9),
computed -5.5e-9: two neighbouring faces of the first operand lie on
one plane, or nearly (margin 5.500000010982831e-9 lies inside the
ambiguity band (1e-9, 1e-8)). ...
```

The case is declared `-D` (`offer_rows.rs`, `neighbours_lifted_in_band:
"CoplanarNeighbours", -D, GATE_SITE`), and the gate quotes `+D`: the
magnitudes agree and the signs do not, as on the two root cases of
`main-red-two-offer-rows-quote-a-positive-margin-against-a-negative-case`
(closed by a pin). Its twin `neighbours_lowered_in_band` passes. The
same failure reproduces on the branch, so it is not the branch's.

What was not done: no bisect, and the other ε rows were not run.

Done when: the case passes at default ε, the sign fixed at whichever
end is wrong, or it is pinned beside the two root cases with its row.

## 2026-12-06 — still red; any diff editing `boolean/mod.rs` runs it at the gate

Still red, same false offer. Seen on main `a6cba2045` (probe run
47619316388, `topo editor-core`, slow set), on `heldrecords/zip-stale`
in that probe, and at that branch's PR gate (PR 8487). The gate selects
it for any diff that edits `crates/topo/src/boolean/mod.rs`
(`slow_set: … 60 more in a file the diff edits`): `mod.rs` is the root
file of `boolean::`, and the row lives under it
(`boolean::refusal_routes::offer_rows`). So every PR touching the Boolean's module root
goes `gate ok` red on this row until it is fixed or pinned. (HELDRECORDS
`zip-stale` lane)
