---
id: the-ssi-searchs-limb-1-reads-the-linearized-residual-not-the-within-band-readers-measured-miss
kind: issue
title: certify_branch's limb 1 (ssi_on_locus) decides the linearized implicit residual at the schedule, a second instrument beside the within-band reader's measured miss, which C2 names limb 1
status: closed
opened: 2026-11-30
closed: 2026-12-11
pr: 8940
priority: P1
cost: M
---

Filed by SPLICE's `the-curve-face-poses-lies-and-c2-limb-2-certify-one-claim-twice` from the second pass of its sweep for "a carrier read within the band of an analytic surface" (2026-11-30). Not measured: no fixture was run against it.

## Finding

C2 (`crates/geom-brep/README.md`) now reads an analytic carrier's limbs 1 and 2 through one within-band reader (`crates/geom-brep/src/within_band.rs`, `within_band::read`), whose measured-miss stage is limb 1: a carrier point's distance from the surface in metres, read from below as limb 2's enclosure converts it (`pcurve_cache::projected::distance_floor`) and decided past `Kε`. The search's certificate (`crates/geom-brep/src/ssi/certify.rs`, `certify_branch`'s "limb 1: the fixed schedule") decides `implicit::implicit_residual` at `CERT_SAMPLES` held stations (`ssi_on_locus`) instead. The linearized residual is not a lower bound on the distance outside a sphere, a wall or a torus (`(|p − c|² − R²)/2R = d·(|p − c| + R)/2R`, the factor past one there), so a sample can read the residual past the band where the point is within it, and the two lanes can disagree on one carrier.

## What would close it

The search's limb 1 reads the reader's measured miss (or the reader whole, its limb 3 kept), or the residual is argued a lower bound wherever the search reads it and the argument is written where it reads it.
