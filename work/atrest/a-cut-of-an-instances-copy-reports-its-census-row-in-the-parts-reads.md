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

An overlap between a part's pieces under a cut is reported the same
way: an `InterferenceFinding` whose copies carry `through`, loud and
offering no `quieting` (`checks/at_rest.rs`, `localize`), so the host
again has no assertion that can quiet it.

Two more surfaces read the same gap:

- N1's recourse words (`Recourse::Assert`, said by the finding) tell the
  user to assert the coincidence or the gap, which the host cannot write
  over a part's cells.
- pncad-py projects neither `CopyRef::node` nor `CopyRef::through`
  (`crates/pncad-py/src/py/checks.rs`, `copies`; `py/assembly.rs`), so a
  Python reader cannot tell a part's row from the host's, nor where it
  was found.

## Done when

All of these hold, each pinned by a row:

- the part's seat under a cut of an instance's copy is reported once,
  or the design names why the second report is owed;
- a row or an overlap between a part's pieces is said under a subject
  the host can speak, and either an assertion the host can write quiets
  it or the finding says where it can be quieted (the part);
- its recourse words name an act the host can take;
- pncad-py projects `CopyRef::node` and `CopyRef::through`.

## 2026-12-24: an overlap is now reported twice too

An overlap between the part's pieces under a cut was reported once, by the
cut. The host now reads the part's findings off every value
(`checks::at_rest::carried_findings`), so the part's own finding is
reported beside the cut's, as the coincidence above is. The same happens
in one document for a cut over a `⊔`, whose own census is checked whether
or not the product reads it.

**A union does it too**, with a pair inside the sliver band: a union of an
instance's copy with a far block reports the could-not-look finding under
its own read, beside the part's. (An overlap does not get that far: the
union refuses, `a-union-of-a-part-that-overlaps-itself-calls-it-a-kernel-defect`.)
Both are pinned as they are by
`a_parts_finding_is_reported_once_whichever_nodes_read_its_instance`
(`crates/editor-core/tests/a_space_other_than_the_world_is_checked.rs`),
so the fix here changes that row.

**No one assertion quiets both lines** (measured in PR 10795's review, for
an overlap under a cut). The part's own gap quiets the line that is the
part's, and the cut's stays loud: it offers no quieting, in a host and in
one document alike. So an author who has said that the overlap is meant
still reads it once.
