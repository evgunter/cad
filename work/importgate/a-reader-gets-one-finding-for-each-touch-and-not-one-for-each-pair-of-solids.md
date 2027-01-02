---
id: a-reader-gets-one-finding-for-each-touch-and-not-one-for-each-pair-of-solids
kind: issue
title: An import reports each touch between two solids as its own finding, so dm1 has 48 for 6 meetings
status: open
opened: 2026-12-27
priority: P3
cost: M
design: true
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

## What has to be chosen first

A native assemble does not report as the import does, so one function for both
is a choice of convention, and not only an addition:

- **The key.** An import's findings are between two solids. A document's
  at-rest check (`partition`, `crates/editor-core/src/checks/at_rest.rs`) keys
  by two copies, and a copy may hold several solids.
- **What is grouped.** `partition` gathers what the census found between two
  copies under one finding only where the two are decided to interfere. Any
  other touch or unread pair, which is all of dm1's 48, stays a finding of its
  own.

The options:

1. **Import alone, beside `findings`**: a method on `StepImport::Solid` and a
   getter on `ImportReport`, each pair of solids with its findings in the order
   the census made them. Small, and it leaves a native assemble's readers with
   the 48.
2. **One function in `topo`** over a body and its findings, keyed by a closure
   from a solid to what holds it (itself at an import, its copy in a
   document). `partition` reads its pairs through it. The document's check
   still reports as today.
3. **2, and the document's check reports one finding for each pair of copies**
   whatever the census found between them. It changes what a user of the
   checks counts and quiets, so it needs its own weighing.

2 is the one that repeats nothing. Its open part is the name and the shape of
the group in Python, where `solids` on each finding already says the pair.
