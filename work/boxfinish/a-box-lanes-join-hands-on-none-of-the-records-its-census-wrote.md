---
id: a-box-lanes-join-hands-on-none-of-the-records-its-census-wrote
kind: issue
title: An assembly inside an assembly: at a box scalar the outer one never sees the contacts the inner one recorded
status: closed
opened: 2026-12-24
closed: 2026-12-25
priority: P2
cost: M
---

A `⊔`'s census records each touch between two of its arrivals on the
finished body. At `f64` the `⊔`'s leaf is that body, so whatever takes the
leaf as an arrival or an operand reads the records. At a box scalar the
leaf is a replay made before its gate runs, holding only what the arrivals
carried in (`crates/topo/src/finish.rs`, `Replay::of_assembled`,
`records: carried`); the records its gate writes stay on the gate's own
finished body (`LeafCensus::body`).

`Assembled::graft_leaf` reads `arrival.records()`. So an outer `⊔` of an
inner one whose members touch is handed the record at `f64` and not at
`Interval` or `Sym`. There its census meets the inner touch as one inside
an arrival that no record backs, a finding, and the two lanes' logs part:
the drive would refuse such a leaf.

Seen on PR 10591's branch while giving
`crates/editor-core/tests/a_gather_records_its_gate_once_at_every_taker.rs`
a member that holds a record: `[a ⊔ b]` touching, copied twice and
assembled, logs the record's confirmation at `f64` alone; so does the same
under a union of the one member, which hands the leaf on. A subtract that
cuts one piece finishes its result at every lane, and there they agree.
The two lines above are main's, and that PR does not change them; it was
not run on main, and no drive was tried.

## Closed by the leaf switch's deletion (2026-12-25)

A `⊔` finishes at its own node at every scalar, so its body holds the records its census wrote. Held by `editor-core::all`
`a_gather_records_its_gate_at_its_door::a_gather_of_a_gather_confirms_the_inner_ones_records_at_every_lane`, at `f64`,
`Interval` and `Sym<Interval>`; red where a box scalar's `⊔` drops the records its own census wrote.
