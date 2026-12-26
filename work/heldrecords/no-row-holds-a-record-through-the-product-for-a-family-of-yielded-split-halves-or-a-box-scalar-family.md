---
id: no-row-holds-a-record-through-the-product-for-a-family-of-yielded-split-halves-or-a-box-scalar-family
kind: issue
title: No row asserts a record carried through the product for a family of yielded split halves, or for a family at a box scalar (Interval, Sym), where a member is a Replay leaf
status: open
opened: 2026-11-30
priority: P3
cost: M
---


Found at the merge of PR 7124 (`embed/records`) with main `d0a7b6fa063`
on 30 November, by the records lane answering whether a family member's
records still reach the product's gather.

A member's body carries its door's records and the gather reads them
off the body (`editor-core/src/product.rs`, `sources_of`:
`carry.member(i).contacts(body.holding().records())`; the graft carries
`body.records()` through its key bridge, `eval/framed.rs`
`graft_into`). Main's row
`editor-core intent_placement_carries_at_rest::a_patterned_seat_carries_its_record_to_each_member`
pins that at `f64` for a pattern of a seated pair, and it is green on
the merged head.

Two cases have no row that asserts a record:

- **A family of yielded split halves** holding a record through the
  product: the case main's `yielded` filter and table in `product.rs`
  serve (D10, repetition). Main's rows for yielded halves pass; none
  was found that asserts the records there.
- **A family at a box scalar** (`Interval`, `Sym`), where a member is a
  `Replay` leaf and the census runs at the taker.

Each wants one row of the shape of the patterned seat's: the record on
each member counted at the product, and the family's `⊔` deciding no
contact a second time. (EMBED orchestrator)

Re-banded P2 → P3 (2026-12-24, tracker clean-up): the carry is built and only its pin is missing.
