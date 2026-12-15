---
id: a-documents-registrations-do-not-reach-its-products-gather
kind: issue
title: A document's registrations do not reach its product's gather: the gather decides in a scope opened over no record, though the instances it gathers feed it
status: closed
opened: 2026-11-24
priority: P1
cost: M
branch: boxfinish/gather-records
closed: 2026-12-13
pr: 9099
---


Found in the delta review of the session-state unit (PR 7492).

**The fact.** `product::gather_sources`
(`crates/editor-core/src/product.rs`) runs the gather in a scope of its
own opened over no record (`geom_core::sym::apart`). On main before the
session-state unit there was one registry per replay, so the gather's
decisions at a symbolic scalar read every registration the replay had
made. Now they read none. ERROR-DESIGN E12 says a registration is read
by the node that made it and the nodes it feeds; the gather is fed by
the instances and bodies it gathers, so by that rule it reads their
records.

**Why it is not fixed in PR 7492.** Two of the gather's three doors
hold pieces and no node value: a door's census over its pieces
(`census_of`) and a pick (`gather_pick`) build their `Source`s from
`eval::Pieces`, which carries bodies, tables and carries and no
symbolic record. Only the plain read (`product_recorded`'s last arm)
has the `NodeValue`. Handing the gather its sources' records means a
record on each piece (`eval::Pieces`, `Carry` or beside them), which is
the ground the gather-carries unit is working in
(`the-gathers-finish-re-derives-certificates-its-moved-members-carry`).

**What done looks like.** Each `Source` carries the record of the value
it came from; `gather_sources` hands them to its scope in source order
(`geom_core::sym::reads`); a row over a product whose sources register
goes red when the gather reads none (`Product::sym`'s
`NodeRecord::read` is zero today on every document).

**Not measured**: whether any decision of a gather in the suites or the
tour needed a registration. No pin moved when the gather stopped
reading them (PR 7492's differential), so none that is pinned did.

**Also**: where the gather refuses, its record is dropped
(`gather_sources` writes the record on `Ok` alone; `ProductError` has
no place for one). A replay's receipt is then short by what the
refused gather decided.

- 2026-11-28 — what it would take, measured by the gather-carries fix pass (PR 7723), not built because it is not local to the gather's doors. After PR 7723 the gather decides almost nothing of its own where its members are finished (the session box of each moved image, and the census), so the record its scope should read is what its members' verdicts were decided over.
  - **The plain read** (`product_recorded`'s last arm) holds the `NodeValue`: `gather_sources` could open `apart` and call `geom_core::sym::reads([&value.sym])` before `gather_into`. Local.
  - **A `⊔`'s pieces** (`wire_assemble`) are built where each member's `NodeValue` is in hand (`value_of`), so a `Piece` could carry its member's `sym`. But a pattern's pieces (`distribute::assembled`) are this node's own Boolean results, decided in this node's scope, whose record does not exist until the op returns: their record is the door node's own `NodeValue::sym`, known only after the piece is built.
  - **So the door's census** (`Census`, held on the door's `Carry` and run lazily, its verdict cached in a `OnceCell` on first ask) is where the record has to come from, and it is asked from four sites, two of which hold no node value: `Carry::kept` (`eval/carry.rs`) and a nested piece's census inside `census_of` (`Census::records`). The other two (`assemble_gathers`, `product_recorded`'s door arm) hold the door's `NodeValue`.
  - What done would look like: the door's record handed to `Census::verdict` by every caller (so `Carry::kept` and `Census::records` take the holding value's record, which threads through `checks::at_rest` and the bindings' carry readers), or the evaluator writing the node's record onto its `Census` after the op returns (a second write to a value the op built, which `[simple.checks]` and the content key may not allow). The cached verdict then has to be keyed by the record it read, or read over the one record its door can have. (gather-carries lane)
- 2026-12-13 — built on `boxfinish/gather-records`. Every door hands the gather the sources of one value, and the gather reads that value's one record: the read value's at the plain read (a family's whole), the record of the copy a pick walks, and at a door's census the door node's record, which the evaluator writes on the census when the door's scope closes (`Census::door_closed`), since the op that sets the census runs inside that scope. `gather_sources` reads it in its own scope through `geom_core::sym::reads`, the door a node's reads go through (`eval::read_records`). A piece through an instance reaches the gather through the door's `over`: the instance node's record, which holds its part's identities. The "Also" is its own row (`a-refused-gather-drops-its-record`); the measurement the row says was never taken found no decision that turns (`no-gather-decision-is-measured-to-need-a-registration`). (gather-records lane)
- 2026-12-13 — closed by PR 9099. Single FULL review, verdict after the fix pass APPROVE with no MAJOR and no MINOR. What the unit leaves is held by three rows: `a-refused-gather-drops-its-record` (P3), `no-gather-decision-is-measured-to-need-a-registration` (the measurement and its probe), and ATREST's `deciders-over-gathered-data-run-in-a-scope-that-read-no-record` (P3, the class). The record still rides beside the sources as a tuple, so a wrong record compiles at `gather_value`, `gather_family` and `census_of`; two rows go red on it (`a_family_read_whole_reads_every_members_registrations` and the pick row). (BOXFINISH orchestrator)
