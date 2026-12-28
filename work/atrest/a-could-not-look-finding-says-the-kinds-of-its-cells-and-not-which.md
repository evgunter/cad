---
id: a-could-not-look-finding-says-the-kinds-of-its-cells-and-not-which
kind: issue
title: An at-rest finding the census left undecided says what kinds of cell it is about, and the reader is not shown which two
status: open
opened: 2026-12-25
priority: P2
cost: M
---


A census finding about a pair names its two cells by key
(`topo::ValidationError::CensusEscalated`, `CensusUndecidable`,
`CensusSubject::FacePair` and `CellOfPair`). The at-rest check keeps the
finding whole in `AtRestEvidence::NoLane` and speaks it with the kernel's
own sentence (`crates/editor-core/src/checks/at_rest.rs`, `AtRestEvidence`'s
`say`), which says each cell by its kind alone: "how a vertex and a face of
the body lie against each other is undecided". The keys are of the gathered body,
which the author has no handle on, so on a product of several copies the
reader learns the kinds of the two cells and neither which copies they are
of nor which cells of them. An interference between the same two copies says
both (`InterferenceFinding`'s `a` and `b`).

The gather holds a name for every cell of a copy (`Product::names`), and
`topo::census_finding_solids` places the pair, so the evidence can carry the
two copies, and the two cells' names, beside the finding.

Read from the code; no document was run. Found while building
`work/censusread/an-escalated-census-finding-names-no-pair.md`.
