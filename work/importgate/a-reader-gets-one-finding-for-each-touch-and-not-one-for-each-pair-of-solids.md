---
id: a-reader-gets-one-finding-for-each-touch-and-not-one-for-each-pair-of-solids
kind: issue
title: An import reports each touch between two solids as its own finding, so dm1 has 48 for 6 meetings
status: open
opened: 2026-12-27
priority: P3
cost: E
---

What the census finds between two solids of an imported file is reported one
touch at a time (`StepImport::Solid::findings`, `ImportReport.findings`). For a
reader the fact is that two parts meet and that it is not on record. dm1
(`crates/step-import/tests/fixtures/wild/stepcode/dm1-id-214.stp`) has six such
meetings and 48 findings: 6 for each of three bolts in the bracket, and 10 for
each of three nuts on its bolt. A native assemble of the same body gives the
same 48.

Each finding says its two solids (`topo::census_finding_solids`, and
`ValidationFinding.solids` in Python), so a caller can group them, and every
caller has to.

## Repair shape

Hand them back grouped by pair of solids, each pair with its findings, and say
the pair first where they are printed. A native assemble's findings
(`topo::Censused::findings`) are the same list, so group both by one function.

Found in the review of PR 11836.
