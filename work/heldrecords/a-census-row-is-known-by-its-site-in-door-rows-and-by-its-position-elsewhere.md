---
id: a-census-row-is-known-by-its-site-in-door-rows-and-by-its-position-elsewhere
kind: issue
title: A census row is told from a node's own rows by its site in door_rows and by its position elsewhere, so one reaching a node list outside a gather is dropped silently
status: open
opened: 2026-12-06
priority: P2
cost: E
---



Found in PR 8490's review (reviewer B). A door's census rows are told
apart from a node's own rows in two ways:
- by **position**: the cut renumbers them after the pieces' rows
  (`wire/distribute.rs`), and `product::Decided` holds them as the
  value's tail;
- by **site**: `checks::door_rows` leaves a node's
  `DecisionSite::CensusAtRest` rows out of the node lists, because the
  gather reports them against their two copies.

The two agree only while every `CensusAtRest` row on a node list is
also reported by a gather. Where it is not, the row is dropped
silently from the `unproven-coincidence` check. One shape today: a
`⊔` whose census verdict refuses (`assemble_gathers` answers
`NotGathered`). Its value still lists the rows, the gather reports
none, and only the could-not-look finding stands. The next producer of
a `CensusAtRest` row outside a gathered door would go the same way.

Owed: one identification. Either a value says which of its rows are a
door's census rows (by the census it holds), and `door_rows` skips
exactly those, or the check reads them from the value and the gather
does not report them again.

**Related, unchecked:** `T::finish` takes hand-built records
(`Built::recording`) with no rows beside them, and nothing checks a
`Decided(k)` there. The range checks sit only where rows are returned
beside records: the Boolean's gate (`ops::gate`), the `⊔` gate
(`validate_assembled`), the value door (`OpOut::assert_cites_listed`)
and the cut's census re-cite. About 40 topo, sweep and editor-core
test files finish `Cites::decided(0)` records with no rows, which is
why `T::finish` does not yet take them.
