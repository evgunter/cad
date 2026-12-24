---
id: no-gather-decision-is-measured-to-need-a-registration
kind: issue
title: No gather decision is measured to need a registration: with the gather reading its sources' records, no decision of any measured gather turns, and no document witnesses one
status: closed
opened: 2026-12-13
closed: 2026-12-24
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

**How the probe is built and run, to re-take it.** It is not in the
tree. Beside `product::gather_sources`:

- a thread-local `&'static str` door label, set to `"census"` around
  `census_of`'s call, `"pick"` around `gather_pick`'s, and left
  `"plain"` otherwise;
- an env switch `GR_PROBE=off` that skips `geom_core::sym::reads([read])`
  inside the `apart` closure;
- after the closure, where `geom_core::sym::session_installed()` and
  `GR_PROBE_DIR` is set, one line appended to `$GR_PROBE_DIR/<pid>.log`:
  the thread's name (libtest names it after the test), the door,
  `read.registrations() + read.read()`, `record.read()`, whether the
  gather refused, and `record.counts()`.

Run once with `GR_PROBE=on` over every row (fast and slow, no
`--profile ci`) of the editor-core test files that open a session or
drive (`grep -lE "with_session|Sym<|drive::|certify|Drive"
crates/editor-core/tests/*.rs`, as a `test(/^(mod|…)::/)` filter), then
with `GR_PROBE=off` over the tests that logged a gather; rows that
assert a read count need that assertion bypassed under `off`. Compare
each test's multiset of (door, sources, refused, counts): a differing
`counts` is a decision that turned. The final head of the unit
(`boxfinish/gather-records` 397930e29c): 193 gathers (181 plain, 10
census, 2 pick; 26 reading registrations), counts identical.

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
has one. **What would have to exist.** A gather decision whose margin's form
is zero only modulo a registered identity, decided after the numeric
channel left it open:

- **the decision**: one of the gather's own, so not a census row a
  `⊔` door decided in its scope: a flush pair between two arrivals
  (`topo::AtRestPolicy::flush_at_rest`, two planar faces of different
  arrivals coplanar and overlapping), or the finish of a graft no door
  finished (the plain read of a split's two halves, or of a family's
  members, read as arrivals);
- **the registration**: an arc's landing (`geom_core::arc`: the
  landing's x and y computed from centre, radius and turn, registered
  equal to the vertex the arc was asked to end at), or a sweep's
  (`sweep::swept`);
- **the meeting**: an entity of one arrival built from the computed
  landing (a planar face through an arc's end, or a vertex at it)
  against an entity of another arrival built from the given vertex,
  so that the margin is `landing − vertex` up to the arrivals'
  motions.

A document with all three is a row that goes red when the gather
stops reading; an argument that no construction builds an entity from
a computed landing where a given vertex exists (each entity carries
the given vertex's expression) closes the row with no document, and
then E12's reading for the gather is a rule no decision exercises
yet, pinned by the unit's rows by count alone.

## Closed (2026-12-24, tracker clean-up): not wanted

This asks for a document that exercises a rule which already holds. Two measurements (177 and 193 gathers) found no gather decision that turns on a registration, and `the_gather_reads_the_records_of_what_it_gathers` pins that the records are read. Finding a witness would change no behaviour.
