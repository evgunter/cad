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
are the part's, each keyed by the read it entered the part's `⊔`
through (`census_of`: `doc.read_operation(piece.read).unwrap_or(node)`),
so the cut's census row between bolt and plate is an
`unproven-coincidence` finding with `FindingSubject::Copies` over two
of the part's vars. The host cannot speak them (`Speaker::read` falls
back to the bare id), its `quieting` is `None`, and the door leaves it
`Unreplayed::ThroughAPart` (`coincide/replay.rs`, `in_a_part`).

The same meeting is also reported as the part's carried row
(`CheckEvidence::CarriedCoincidence`, the part's own door), so a seat
the cut did not touch is reported twice: once where D10 says a meeting
inside a source is decided, and once more at the cut. Whether a cut
that changes one of a part's pieces re-decides that piece's meetings
(and so owes the row in names the host can write), or carries the
part's decision through, is the question this row has to settle.

## Done when

The cut of an instance's copy reports the part's seat once, under a
subject the host can speak and an assertion it can write, or the
design names why the second report is owed.
