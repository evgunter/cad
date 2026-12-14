---
id: the-n-ary-pre-fold-re-charts-members-whose-descriptions-already-agree
kind: issue
title: The n-ary fold's pre-fold class reading re-charts and re-finishes a member even where its records already carry the kept description
status: open
opened: 2026-12-10
priority: P3
cost: E
refs: [one-operation-compounds-its-acts-class-reads]
---

Filed from PR 8925 (TOPO op-lineage lane), disclosed gap 3.

`nary.rs` `one_description_per_class` reads each class across the members, then moves every member whose faces the class moves onto the kept description (`one_record::Across::act_on`). It adds a copy of the description as a record, re-charts the faces, and finishes the member again (`T::finish`). It does this whenever the class wears more than one record. That includes members whose records already describe the kept surface exactly, such as two slabs built from one plane. `geom::Surface` has no `PartialEq`, so the act cannot tell an identical description from a near one.

The result is correct. The cost is a clone, a re-chart and a full finish (tier-3 validation) per moved member, even where nothing moves geometrically.

What would settle it: a key-free description equality (an exact comparison of the surface's defining numbers) that lets `act_on` skip a record whose description is the kept one bit for bit. Measure first: time a fold of identical members with and without the pre-fold step.
