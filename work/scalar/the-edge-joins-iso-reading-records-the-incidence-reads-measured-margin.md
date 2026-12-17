---
id: the-edge-joins-iso-reading-records-the-incidence-reads-measured-margin
kind: issue
title: The edge join's iso reading records the incidence read's measured margin, which a derivation that holds no read does not have
status: closed
opened: 2026-12-03
priority: P1
parent: from-computed-claims-a-zero-tangent-at-a-dual
cost: E
closed: 2026-12-13
---



From the design fork ruled on `[ev]` PR 8100 (2026-12-03): the second of the two sites the designers found where construction reads what a certificate measured (`crates/geom-core/README.md` DL5.3, "What a certificate measured is read only by certification"). Measured on PR 8089; read again on 2026-12-03.

`crates/geom-brep/src/pcurve_cache.rs` `chart_iso_family` returns `IsoReading { family, zero }`. `zero` is the worst of the Zeros the derivation noted (`note_zero`): the class gates' own (`class_gate`, a decision), and the incidence read's margin (`shown.margin()`, noted in four arms of `derive_class_zero`). Where nothing was noted it is `geom_core::MarginDiag::INVALID`. `crates/topo/src/boolean/edge_join.rs` (`locus_of`) carries it beside the locus into `ClassZero::margin`, which the boolean records as a coincidence.

The incidence read is certification (`the-pcurve-door-is-two-functions-and-a-dual-holds-no-proposal`, point 2), so once the derive doors take the read as a certify half's witness and a dual holds none, a dual's `zero` is the class gates' alone, and `INVALID` where no gate decided Zero; what the join and the coincidence record do with that at a dual was not read.

Asks (both designers): `IsoReading::zero` holds only the Zero the class gates decided, as an `Option`, with no `INVALID` placeholder; the incidence margin is not recorded by the join. Before changing it: who reads `ClassZero::margin` (the coincidence door, and whatever tells it to a person), and what a recorded coincidence says at `f64` where the family stood on the incidence read alone (a meridian or a parallel whose class gates decided nothing in band).

## Closed by PR 9136 (2026-12-13)

The edge join's iso reading (`IsoReading`) holds the Zero that the class gates decided, and no read's measured margin. Every derivation that reads a family passes a gate, the cylinder's cross-section included: its axial terms are now read on `pcurve_cylinder_chart_axial`'s class gate, as the cone's are. A tilt in the band refuses, and a tilt past it is an oblique section on no family. The review was single and FULL, on Opus 5.5 (a local agent: the cloud review session never started). Its fix list, the cylinder's gate among the items, was built at `9a2c67f05` and read by the orchestrator.
