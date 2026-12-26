---
id: a-vertex-on-edge-record-alone-is-never-read-as-a-touch
kind: issue
title: A cross-solid vertex-on-edge record is read only when another meeting at its point is, so a pair whose one meeting is such a record can clear at the gate unread
status: closed
opened: 2026-10-19
closed: 2026-12-26
priority: P1
cost: M
refs: [declared-only-meetings-clear-at-the-census-gate-unread]
branch: splitdoor/edge-records-are-read
pr: 11593
---

Filed by RESTREAD's link-reading lane (branch `restread/link-touch-reading`).

`census::sweep_cross_solid_backstop`'s `recorded` maps v-on-f and v-v
contact records to touch sites (`Recorded::Site`), not v-on-e records
(`declared.ve`). Since the link reading, a v-on-e record ties its edge
into its solid's link (`census::Ties`, `Link::at_point`), so it is read
whenever another finding, record or shared key at the point is. Alone,
it is not a site: `declared_only` does not count it, and a pair whose
only meeting is a recorded vertex on an edge is gated as if it met
nowhere.

Adding it to `recorded` was tried in the unit and reverted: a STALE
v-on-e record (its vertex off the edge,
`vertex_on_edge_records::a_vertex_on_edge_record_without_its_event_is_stale`)
then ties an edge that is not at the point, and the link built from it
reads `MixedTouch` beside the stale finding. The record has to be
confirmed (`confirm_vertex_on_edge`) before it ties anything, for v-on-f
records too, which `recorded` reads today on their word.

Owed: read a confirmed v-on-e record as a site, and tie only confirmed
records into a link.

Placed on CONTACTHOLD (RESTREAD orchestrator's fix pass on PR 5331): the
question is how a record is read when nothing else names its point, which is
the D10 hold's ground (`declared-only-meetings-clear-at-the-census-gate-unread`),
not the census's touch reading.

Moved from `work/contacthold/` to `work/atrest/` on 2026-11-25, when CONTACTHOLD closed (`docs/doc-ledger/contacthold-leaves-the-tracker.md`); id unchanged. The cleanup re-read the row against main at `6003877ad` and found it live. A special case of `declared-only-meetings-clear-at-the-census-gate-unread`; filed beside it.

## Taken by SPLITDOOR, P1 (2026-12-26)

Moved from `work/atrest/`, id unchanged. The step that `main-red-near-tangent-pierce-poses-w60-a4-census-undecidable-at-1e-6` waits for rests on the sides being read at a touch, and here they are not, so that row is parked on this one and this one has its band.

**Bodies show the hole on main's reading.** A frustum sunk up to 0.7 m into a prism, its edges through the prism's corners or across its sides, and its three touches on record as vertex–edge or edge–edge: tier 3′ answers `Ok(())` where the corners stand exactly on the edges (846 of 969 drawn). The records are supplied by hand; no operation is known to build such a body. They are in `crates/topo/src/census/pierce_beside_touch.rs` on `splitdoor/pierce-beside-a-touch`.

**The scope is every kind of record that names an edge**: vertex–edge, edge–edge and edge–face, by one rule. A record licenses a coincidence and never a side (C2; Ev, PR 3422, decision 1), so the sides at each are read. The rest of `declared-only-meetings-clear-at-the-census-gate-unread` stays with ATREST.

## Closed (2026-12-26): every confirmed record but a face pair's is read

The confirm pass runs before any touch is read, and answers the touch of each
record that it confirms (`Declared::touches`): a vertex on a vertex, an edge or
a face, two edges that cross or that overlap along a run, an edge in a face.
Those are what ties cells to a point (`Ties`) and what the gate reads for sides
(`recorded`), by one rule. A stale or undecided record is its own finding, ties
nothing and is read nowhere.

The rows are `crates/topo/src/census/edge_records.rs`: four pairs of bars, one
sunk through the other with no vertex inside, and four resting with the same
kinds of record.

**What still passes** is a pair whose every recorded touch reads undecided. At
ε = 1e-6, 4 of 267 pairs drawn with half-widths from 100ε up do, each with a
bar 108ε to 188ε in half-width; of 733 drawn from 1,000ε up, none. That is the word that
`declared-only-meetings-clear-at-the-census-gate-unread` keeps.
