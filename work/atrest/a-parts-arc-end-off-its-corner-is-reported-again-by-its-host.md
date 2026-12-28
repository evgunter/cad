---
id: a-parts-arc-end-off-its-corner-is-reported-again-by-its-host
kind: issue
title: A part's arc end that the census reads off its corner is reported by the part and again by its host, as a malformed body
status: open
opened: 2026-12-25
priority: P3
cost: C
---


A host that gathers a part re-finds the part's own findings inside its copy
and discards them by the group that `topo::census_finding_solids` places
each in (`crates/editor-core/src/product.rs`, the `census.retain` under "A
meeting inside one arrival a door already decided"). `ArcEndOffCorner` is
placed by no solid (`crates/topo/src/census/finding_solids.rs`), so the
discard keeps it: the part's finding crosses the seam as the part's, and the
host's own copy of it is reported beside it as `AtRestEvidence::Malformed`,
"the body it puts together does not pass validation".

It names the one face whose arc end parted from its corner, which has a
solid, so it can be placed. What to decide is whether that is enough. The
census reads the end while it reads some point against the face, and the
point can be of another arrival: a finding the part's door never made. The
discard is right only if the part's own census would have read the same end,
which is a claim about the end (two readings of one arc, no other cell in
them) and not about the pair.

P3: the finding is a kernel defect, which no body is known to reach, and it
is loud either way, only twice.

Read from the code; no body was built. Found while building
`work/censusread/an-escalated-census-finding-names-no-pair.md`, whose PR
(11042) ends the same double report for an escalation.
