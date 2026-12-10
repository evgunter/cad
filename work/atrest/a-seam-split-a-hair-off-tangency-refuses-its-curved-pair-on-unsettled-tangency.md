---
id: a-seam-split-a-hair-off-tangency-refuses-its-curved-pair-on-unsettled-tangency
kind: issue
title: A seam split a hair off tangency refuses a curved edge pair on Unsettled(Tangency), beside the census's in-band escalations, so its side is not an escalation
status: open
opened: 2026-12-09
priority: P2
cost: M
---


Found by ATREST's curved-count unit (PR 8804), measuring which rows of
`the-census-cannot-settle-a-curved-edge-edge-count-on-a-splits-sliver-sides`
its fix settles. F49 (the anchored roots' side) does not move it.

## What

A unit cylinder split through a seam vertex by a plane a hair off the
wall's tangent plane there
(`crates/sweep/tests/an_aimed_ray_from_far_reads_a_split_side_right.rs`,
`read`): at `z = 0` the plane is tangent to the rim at the vertex, and
the section ellipse has a semi-major axis of `1/sin ψ`. With the split's
finish running the whole census over each side (the scaffold of
`heldrecords/split-3prime-gate-measure` 21401b2af, cherry-picked onto
main 2850691e6 with and without F49, hosted `probe.yml`), a side
refuses `ResultNotAtRest` at the default ε, for example
`φ 0.40434782608695663 ψ 2e-7 L 0 sign 1`, with findings:

- four `CensusEscalated { predicate "curve_carrier_straddle" }`, margin
  enclosures `[1.06e-16, 1.26e-3]` and `[4.29e-17, 1.26e-3]`, band
  `(1e-9, 1e-8)`;
- `CensusUnsupported { Edge(12v1), Meeting(MeetUnread(Unsettled(Tangency))) }`
  and the same on `Edge(15v1)`.

This is at the default ε only. At 1e-12 both seam poses
(`φ 5.5 ψ 1e-5`, `φ −2.83 ψ 2e-7`) fail on
`NotFinished { Pcurve { Certify { ResidualExceeded { MapResidual |
EnvelopeTerm(FidelityV) } } } }`, the same failure plain main shows
(hosted runs 48271242416, 48271113824 and 48275734177, read by the R1
review); `Unsettled(Tangency)` does not appear at 1e-12. That is main's
existing red, not this row. Tests:
`a_seam_split_a_hair_off_tangency_reads_no_side_inside_out` and
`the_seam_split_census_reads_no_side_inside_out`, under the scaffold
only (on main the split's door runs no census).

## Why it is a row

The straddles are escalations, and the ellipse's own rounding at
`a = 5·10⁶ m` is `u·a ≈ 1.1e-9`, past the band's zero, which is the
test's own premise ("refuses one with the ellipse's own rounding
alone"). But `NotFinished::census_escalation` reads a refusal as the
census's escalation only where every finding is an in-band reading
(`work/heldrecords/a-split-side-whose-census-escalates-in-band-refuses-as-not-at-rest.md`),
and `Unsettled(Tangency)` is not one, so the side refuses as the
kernel's.

`Unsettled::Tangency` is raised where a first harmonic's two extremes
both read in the zero band (`geom-brep/src/curve_pair/pose.rs`,
`harmonic_roots`; also through `owed`). Which pair raises it here, and
which arm, is not measured: the two edges' carriers were not read.
The geometry suggests the rim circle and the section ellipse, tangent
at the seam vertex they share, which C5 reads as one meeting at that
end taking its whole stretch. If so the count is decidable and the
pair needs reach; if the pair is in band, it should escalate.

## Where to look

Print the two edges' carriers and spans, and which arm of `meet` reads
them, for the pose above, then decide between the two readings.
