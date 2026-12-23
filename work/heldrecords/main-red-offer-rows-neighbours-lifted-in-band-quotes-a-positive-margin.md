---
id: main-red-offer-rows-neighbours-lifted-in-band-quotes-a-positive-margin
kind: issue
title: Main red: offer_rows' every_offered_tolerance_passes_just_below_it quotes a positive margin on neighbours_lifted_in_band, declared negative
status: closed
closed: 2026-12-06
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

## 2026-12-06 — the case's sign was stale; re-declared

The gate is right and the case is wrong. Since PR 7710
(`boxfinish/one-plane`, merged 2026-11-29) the plane ladder's offset
rung reads `max(|e₁₂|, |e₂₁|)`, the larger of two mirror offsets'
magnitudes (`geom_brep::plane_eq`'s `PairReading::of`; `plane_ladder`
has `unreachable!` on a negative offset), so `CoplanarNeighbours`
quotes `+|offset|` whichever way the half is moved. The twin
`neighbours_lowered_in_band` passed because it was declared `+D`.

Fixed in `crates/topo/src/boolean/offer_rows.rs`:
`neighbours_lifted_in_band` is declared `D`, and the census's `quoting`
keeps only `CoplanarNeighbours` renderings whose quoted margin is not
negative, beside `JoinUndecided`'s magnitude filter, so the census asks
for no negative arm the rung cannot raise. Unlike the closed sibling
(`main-red-two-offer-rows-…`), no arm is left counted without a case
that executes it, and no pin is added. No tolerance or geometry moved.

Run, at this branch: `offer_rows::` (113 rows, ignored children
included) at default ε and 1e-12, all pass; at 1e-6
`every_offered_tolerance_passes_just_below_it` and the census pass, and
the one red is the ignored child `corner_tilted_in_band_at_its_arm`
run directly outside its parent (its parent runs it and passes), which
this diff does not touch.
