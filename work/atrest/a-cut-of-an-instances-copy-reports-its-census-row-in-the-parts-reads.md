---
id: a-cut-of-an-instances-copy-reports-its-census-row-in-the-parts-reads
kind: issue
title: A cut of an instance's copy reports the part's seat twice, once as a row between copies spelled in the part's reads
status: open
opened: 2026-12-09
priority: P2
cost: M
refs: [run-checks-panics-on-a-cut-of-an-instances-copy]
---


Found while fixing `run-checks-panics-on-a-cut-of-an-instances-copy`;
witnessed by `a_cut_of_an_instances_copy_runs_its_checks.rs` (both
documents: a part whose product is `bolt ⊔ plate`, instanced in a host
whose product is a cut of a copy, or of a pick, of that instance, the
tool nicking the plate's corner clear of the bolt).

A cut over a body that holds pieces censuses them at its own door
(`product::Census`, `census_of`). For an instance's copy those pieces
are the part's (`eval::Piece::through` names the instance they entered
through), each keyed by the read it entered the part's `⊔` through, so
the cut's census row between bolt and plate is an
`unproven-coincidence` finding with `FindingSubject::Copies` over two
of the part's vars. Its `CopyRef`s carry the cut as their `node` and
the instance as their `through`, and the door leaves the row unwalked
(`Unwalked::InAPart`) and `Unreplayed::ThroughAPart` with no quieting
(`checks.rs`, `door_rows`, `left_in_a_part`). The host still cannot
speak the cells (`Speaker::read` falls back to the bare id), and no
assertion of the host's can quiet the row.

The same meeting is also reported as the part's carried row
(`CheckEvidence::CarriedCoincidence`, the part's own door), so a seat
the cut did not touch is reported twice: once where D10 says a meeting
inside a source is decided, and once more at the cut. Whether a cut
that changes one of a part's pieces re-decides that piece's meetings
(and so owes the row in names the host can write), or carries the
part's decision through, is the question this row has to settle.

The interference half of the same census is read by var too: an
`InterferenceFinding` between a part's pieces under a cut computes its
`quieting` and `FaceSite`s off the part's reads in the host
(`checks/at_rest.rs`), which, where the host's ids collide with the
part's (ids are not document-scoped), read the host's own bodies.
Not witnessed by a row yet.

## Done when

The cut of an instance's copy reports the part's seat once, under a
subject the host can speak and an assertion it can write, or the
design names why the second report is owed.
