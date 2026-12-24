---
id: a-cuts-census-row-names-its-cells-in-a-table-the-door-cannot-walk
kind: issue
title: A cut of a ⊔'s pieces names its census row's cells by the piece's read and the cut's own table, so the coincidence door cannot walk them
status: open
opened: 2026-12-06
priority: P2
cost: M
---



Found in PR 8490's review (reviewer A, NOTE 1, demonstrated); not
introduced by it. At a cut or a meet of a `⊔`'s pieces
(`crates/editor-core/src/eval/wire/distribute.rs`, `assembled`), each
census row's cell is named `NamedCell::Entity { input: <the piece's
read>, name }`, the name taken from the cut's own table
(`names::name_assemble`) with the read's key removed
(`checks::at_rest::arrival_cell`). That name is the piece's *Boolean
result's* name. `ev.table(<the piece's read>)` is the table of the
operand piece the cut read, before the cut. So the coincidence door
looks the cell up in a table that does not hold it
(`coincide/replay.rs` `face_of`, `carrier_verdict`), and such a row is
proven `OtherDecisions`, or `Through(node)` where the cut stands on a
part, never `CarrierVerdict`. The gather named these rows the same way
before PR 8490 (`product::census_of`, a piece's `table` keyed by its
read), so the behaviour is pre-existing. The door has no address for
a cell of a piece's result: a `(piece read, cut-table name)` pair is
not one it can walk.

Owed: an address for a cell of a cut's piece the door can resolve
(the cut's own output, or the piece result's table by node), or a
typed `Unreplayed` saying why it cannot.
