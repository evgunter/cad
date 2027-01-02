---
id: a-km-sphere-zones-pcurve-envelope-escalates-its-radius-term-at-1e-12
kind: issue
title: a 1 km sphere zone's pcurve envelope escalates its Radius term at ε 1e-12 (pcurve_envelope, 3.4e-12) once its rim certifies
status: closed
opened: 2026-11-30
closed: 2027-01-02
priority: P3
cost: M
---

Filed by SPLICE's `the-curve-face-poses-lies-and-c2-limb-2-certify-one-claim-twice` (2026-11-30, measured on hosted CI at that unit's head).

## Measured

`crates/topo/src/boxes.rs` `a_zone_axis_near_a_box_row_keeps_its_radial_share` builds a zone of a sphere of radius 1e3 (`strut_cap`, then `crate::pcurves::mint_pcurves(...).unwrap()`). At ε 1e-12 its rim used to refuse limb 2 as the kernel limit (the row was pinned there, `work/shell/eps-min-leaves-no-certification-headroom-at-the-box-edge.md`). The within-band reader's first-harmonic closed form now certifies the rim, and the mint stops one stage later:

`Certify { half_edge: HalfEdgeKey(5v1), error: Escalated { check: EnvelopeTerm(Radius), sample: 0, cause: Indeterminate { margin: MarginDiag(Value(3.3803608838118816e-12, None, ZeroWord(0))), band: Band { zero: 1e-12, escalate: 1e-11 }, predicate: Some("pcurve_envelope") } } }`

The row is pinned to that stop at 1e-12 (`test_utils::pinned_red::row`). It builds at the default ε and at 1e-6. The cause is unmeasured: a radius term in the envelope at a kilometre's scale may be the same headroom question as the SHELL row, or the envelope's own conditioning.

## Closed

2027-01-02, by the re-posing of a parallel's image on a sphere (ONEROUND's
`site-rounding-charges-owed-a-re-posing`, U7). The term was mostly a charge of
rounding, `rounding_charge(R + |h|)`, about 2.5e-12 m on a ball of 800 m; with
the charge off the row passed. The image itself was ill-conditioned too, beside
a pole: its latitude was `asin(h/R)`, and is now the direction of the circle's
own point. The charge is gone and the row is no longer pinned.
