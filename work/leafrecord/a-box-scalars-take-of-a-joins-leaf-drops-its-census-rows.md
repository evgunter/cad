---
id: a-box-scalars-take-of-a-joins-leaf-drops-its-census-rows
kind: issue
title: A box scalar's take of a join's leaf keeps the body and drops the census's rows and findings its minted records cite
status: closed
opened: 2026-11-22
closed: 2027-01-02
priority: P2
cost: E
---


Found in review of PR 7124 (`embed/records`, 2026-11-22). At a box
scalar a `⊔`'s leaf is a replay holding its arrivals
(`Replay::of_assembled`), and its census runs where a taker finishes
it: `AtRestPolicy::take` in `crates/topo/src/props.rs` calls
`finish_assembled` and keeps `censused.body` alone. The census's rows
and findings are dropped there, so the records it minted on that body
cite `Decided(k)` rows no value holds, and what it found between the
arrivals reaches no check. The `⊔`'s own value was built from
`leaf_assembled`, whose `CensusedLeaf` is empty at a box scalar
because no census had run (`crates/topo/src/finish.rs`), and a reader
cannot tell that from a census that found nothing.

This is not the hole PR 7124's review found at the taker (a leaf's
records reaching its taker's gate, pinned by
`the_gate_confirms_every_record::a_box_scalars_taker_reads_the_records_its_leaf_holds`):
the records arrive. What is lost is the census's report. It retires
with the box-scalar leaf switch
(`work/boxfinish/delete-the-box-scalar-sweep-leaf-switch.md`) or
needs the taker to hand the report back to the value that owns it.

## 2026-12-06 — traced from HELDRECORDS (`heldrecords/census-rows`)

A value's `coincidences` now holds a `⊔`'s census rows, and a record's
`Decided(k)` is row `k` of the rows its gate returns, numbered from 0
(`Assembled::numbering_from` and the replay's held `first_row` are
gone). At a box scalar the `⊔`'s value still lists none: its leaf runs
no census, and `take` (`AtRestPolicy::take`, the box impls in
`crates/topo/src/props.rs`) drops `Censused::rows`. The minted records
reach the taker's body through `editor_core::eval::Held::finished`, and
a Boolean taking that body re-cites them as `Backing::Carried` into its
operand, so at the box scalars a carried citation can name a record
the `⊔`'s value (whose replay holds only its arrivals' records) does
not list. Neither of the new checks sees it: the value door checks
`Decided` citations only, and the box `⊔` value holds none. The rows
would land on the taker's list where the taker is a door with one; at
the product's gather they already do (a leaf with no finish runs the
gather's own census, `Decided::censused` answering `None`).

## Closed (2027-01-02): with the switch

A `⊔` runs its gate, its census in it, at its own door at every scalar, and its value holds the rows
(`work/boxfinish/delete-the-box-scalar-sweep-leaf-switch.md`). `a_gathers_record_is_its_doors_at_every_lane_and_no_reader_repeats_it`
and `a_gather_of_a_gather_confirms_the_inner_ones_records_at_every_lane` hold it.
