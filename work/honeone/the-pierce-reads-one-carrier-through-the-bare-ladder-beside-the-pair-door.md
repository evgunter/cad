---
id: the-pierce-reads-one-carrier-through-the-bare-ladder-beside-the-pair-door
kind: issue
title: vtxfac::one_carrier reads two faces as one carrier through the bare ladder and a datum-by-datum fallback, beside the pair door
status: review
opened: 2026-12-25
priority: P1
cost: E
refs: [carrier-coincidence-is-decided-by-seven-readings]
branch: honeone/pierce-one-carrier
pr: 11016
---


Cut from `carrier-coincidence-is-decided-by-seven-readings` at its re-read on 2026-12-25.

`one_carrier` (`crates/topo/src/boolean/vtxfac.rs`) asks whether two faces of one body lie on one carrier. It calls the bare `geom_brep::carrier_eq`, which decides each datum alone, and where that has no arm it compares raw scalars (`VertexGlueUnraisedRead::HeldCarrierDatum`). The pair door, `carrier_pair::carrier_pair_decided`, reads the same ladder, then the summed displacement over both faces, and two splines by their nets. So two cylinder faces with axes 0.9ε apart and radii 0.9ε apart are one carrier here and undecided at the door.

It reads the door, and the fallback and `HeldCarrierDatum` go. After the ladder's cone arm (2026-10-29) only spindle pairs are thought to reach the fallback. PR 7948 changes what the door answers, so a row here pins that the two agree and not what the door says.
