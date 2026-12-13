---
id: no-gather-decision-is-measured-to-need-a-registration
kind: issue
title: No gather decision is measured to need a registration: with the gather reading its sources' records, no decision of any measured gather turns, and no document witnesses one
status: open
opened: 2026-12-13
priority: P3
cost: M
---


Found by the gather-records unit
(`a-documents-registrations-do-not-reach-its-products-gather`), whose
brief asked for a document where a gather's decision at the symbolic
scalar is decided only because a source's registration reached it.

**The measurement.** A probe beside `product::gather_sources`
(`crates/editor-core/src/product.rs`) logged each gather run inside a
symbolic session: its door, whether its sources' records registered,
and its record's counts (`symbolic`, `numeric`, `retried`,
`registrations_refused`), once with the gather reading its sources'
records (`geom_core::sym::reads`) and once without.

- editor-core, every row (fast and slow) of the 96 test files that
  open a session or drive (818 rows): 177 gathers ran in a session,
  every one at the plain read; 7 of them read registrations (51 each,
  a cylinder's extrude). Counts identical with and without: 0
  decisions turn.
- The unit's own documents
  (`the_gather_reads_the_records_of_what_it_gathers`): a plain read,
  a door's census of two cylinders, a pick of one piece of a copy of
  that `⊔`, an instance read plainly and two instances under a `⊔`,
  and two cylinders tangent under a `⊔` (the census's gather deciding
  17,774 symbolic zeros of its own): 9 gathers, every one reading
  51 or 102 registrations, counts identical with and without.
- Not taken: the tour's symbolic drives (`demos/tour`'s `tolerance`
  and `chaintol`), and the editor-core rows' gathers outside a
  session, which read no record by construction.

**Why no witness was built.** What registers today are a
construction's own facts (an arc's computed landing and radial equal
to the vertex it was asked for, `geom_core::arc`; a sweep's,
`sweep::swept`). The gather's own decisions are the images' graft into
its frame, the finish of its graft where no door finished it, and the
flush pairs between arrivals (`flush_at_rest`); a door's census is
decided at the door, in the door node's scope, which reads its
members' records already. A gather decision that needs a registration
needs a margin built from one source's computed landing against the
vertex that landing was registered equal to, and no measured document
has one. Whether one can be built (an arc's landing resting flush on
another copy's face) is this row's question: answered with a document,
it is a row that goes red when the gather stops reading; answered no,
ERROR-DESIGN E12's reading for the gather is a rule no decision
exercises yet, and the unit's rows pin the reads by count alone.
