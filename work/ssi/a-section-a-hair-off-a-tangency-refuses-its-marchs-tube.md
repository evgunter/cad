---
id: a-section-a-hair-off-a-tangency-refuses-its-marchs-tube
kind: issue
title: A cone and a rod a nanometre or less off a tangency refuse on their march's tube at the least ε
status: open
opened: 2027-01-02
priority: P2
cost: M
---

Found by LATHE while it mended the sweep's cells
(`work/lathe/a-cones-sweep-runs-out-of-cells-beside-a-tangency.md`), which had
stopped these poses before any march.

The pose is that row's: a cone whose generators fall one in two, and a round rod
of radius 0.05 beside one generator, turned 0.6 rad out of square to it in the
tangent plane, over a region of radius 1.5. At ε 1.37e-12 the section is two loops
at every gap below. The carry (`PairSection::carry`, in a release build):

| gap | carry |
|---|---|
| 3e-8, 1e-8, 3e-9 | carries, in 9 to 11 s |
| 1e-9 | refuses in 32 s, over [-2.9e-4, 6.0e-6] |
| 3e-10 | refuses in 10 s, over [-2.0e-4, 2.2e-5] |
| 4.1e-11 (30 ε) | refuses in 22 s, over [-1.3e-4, 7.5e-5] |

Each refusal is `CertificateEscalated { limb: Tube }` on
`SectionLimbRead::TubeTransversalityStraddle`.

Not traced. The two loops pass each other at a distance that goes as `√gap`, a few
microns here, and the surfaces cross there at an angle that goes the same way. The
enclosures run over zero by some 1e-4, so the boxes look too long for that angle
(read, not measured). Where the ladder stops making them shorter is the first place
to look.

`sweep`'s `a_thin_rod_beside_the_tangency_builds`
(`crates/sweep/tests/a_rod_crossing_a_cones_side_at_a_tangency.rs`) is pinned on it
at the least ε.

## Done when

The pose carries at 30 ε at the least ε, or the row says what of it the march
can't tell. Then the pin comes off, and the gap in
`pair_section::wiring::a_thin_rod_beside_a_cones_tangency_carries`
(`crates/geom-brep/src/pair_section.rs`) goes to 30 ε at every ε.
