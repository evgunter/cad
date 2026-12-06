---
id: two-spellings-of-one-real-cancel-only-when-they-freeze-at-one-node
kind: issue
title: Two spellings of one real cancel only where they freeze at one DAG node: the link's scaffold arm lost four theorems when SubRange's station formed its share at T
status: open
opened: 2026-12-06
priority: P3
cost: M
refs: [registrations-sealed-inside-frozen-compounds, the-pads-frozen-set-moves-with-the-documents-id-mint]
---

## What was measured (PR 8169, 2026-12-06)

The replay is `sym11_the_exact_channel_never_contradicts_past_the_ceiling`'s
(`crates/editor-core/tests/sym11_exact_channel_rows.rs`), on `r2_link` past
its ceiling, ε = 1e-9, with the cost profile and the shape report
installed (a scratch row on hosted probes; the branches are deleted).
Every tree below carries the constant-denominator fold
(`crates/geom-core/src/sym/form.rs`, `Form::quotient`).

| tree | symbolic | numeric | frozen |
| --- | --- | --- | --- |
| every station's share a literal where an `f64` holds it | 857 | 984 | 670 |
| `Real::station` alone forms `integer(i) / integer(n)` | 857 | 984 | 670 |
| `geom_brep::SubRange::station` alone forms it | 853 | 988 | 670 |
| every station forms it | 853 | 988 | 670 |

The four decisions are the scaffold arm's
`carrier_matches_mapped_source` (`crates/geom-brep/src/certify.rs`, the
`Resolved::Scaffold` arm: `|carrier(Real::station(…)) −
source(SubRange::station(…))|`), the 84th, 109th, 183rd and 209th
decisions of the replay. Each goes from `Symbolic` to `NumericZero`. The
residual's early form at the 84th is

    2^-60·abs(-c − 2^61·p + 2^61·p·v + c·v)   (c = 3458764513820541, p the parameter)

that is `2^-60·|(c + 2^61·p)(v − 1)|`, with `v` an indeterminate that is
neither a parameter nor an atom (`?#1bebaed3` in the rendering) and never
appears in the literal tree's report. The two shares are the same rational
and their forms are equal under the fold; their DAG nodes are not
(`Lit(3/8)` against `Mul(Lit 3, Inv(Lit 8))`). The reading this row
records: `v` is a node frozen on one side of the residual (all of the
link's freezes are the ring's coefficient bound), whose twin on the other
side did not freeze and is the form one; in the literal tree both sides
reach the same node, freeze to the same indeterminate, and cancel. That
reading is not proved here: the session's frozen set is not exposed by
node, and the shape report's explanation ends above `v`.

## The question

Whether a theorem that rests on two sides freezing at one node is one the
tier should count on, and whether a freeze should be keyed by something
two equal spellings share. The instrument row's floor (805) is far under
both trees' 857 and 853, so nothing reds; the move is a theorem lost,
which is what that floor exists to see once it is narrowed.
