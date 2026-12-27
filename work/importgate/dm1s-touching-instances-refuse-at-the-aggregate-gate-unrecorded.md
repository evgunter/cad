---
id: dm1s-touching-instances-refuse-at-the-aggregate-gate-unrecorded
kind: issue
title: dm1's bolts and nuts touch the l-bracket, and the assembled body's at-rest gate refuses their shared vertices as unrecorded contacts, naming no solid
status: closed
opened: 2026-11-04
closed: 2026-12-27
priority: P3
cost: M
---


Filed by the PCERT main-reds lane (`pcert/main-reds-e2-e5`), whose fix
let dm1's arc rims mint (a row at end weights 1 and 2 holds its rim,
`geom_brep::Pcurve::IsoArc`'s `ends`). That moved
`tests/fixtures/wild/stepcode/dm1-id-214.stp` one door further.

## Measured

The l-bracket component alone now imports
(`r1_dm1_probe::the_l_bracket_alone_adopts_its_reversed_slit`, census
`(1, 1, 10, 21, 14)`). At ε 1e-9 its volume enclosure
`[3.43388e-6, 3.43846e-6]` m³ holds an independent mesh volume of
`3.43577e-6` m³, from a 1e-5 tessellation that admesh reads as
watertight. At every ε the two part by less than δ times the area. Full dm1 (one bracket, three bolts, three nuts, seven placed
instances) refuses at every ambient band (1e-9, 1e-6, 1e-12) in
`step_import::gate3_findings` (`crates/step-import/src/lib.rs`), the
aggregate gate over the assembled body:

    step import: the assembled body is a body the kernel's shared
    at-rest validation gate refuses (266 verdicts): UnrecordedContact {
    contact: VertexVertex { a: VertexKey(2v1), b: VertexKey(41v1) },
    witness: "(0.005055109324576802, 0.010000000000000005,
    0.06500000000000003)", margin: … 5.12e-17 … } — two vertices at one
    position at (…) is an unrecorded contact. Recourse: move the geometry
    so the faces clearly touch or clearly part; …

The 266 verdicts are `UnrecordedContact` (`VertexVertex`, then
`VertexOnEdge`, …, at margins of 1e-18 to 1e-16) and
`CensusUndecidable`. Their witnesses sit where the bolts and nuts seat
on the bracket.

## The questions

1. Instances that touch by design are the normal case for an assembly.
   `gate3`'s doc says the second pass "confirms the records the first
   one's touches minted" (`topo::record_at_rest`), yet these contacts
   reach the findings unrecorded. Either the record pass misses this
   touch class between instances, or the file's placements leave the
   touches inside the band without being Zero. Measure which before
   changing anything.
2. The refusal names no file entity. `TierInvalid { solid: None, … }`
   carries kernel keys and a witness point, and its recourse is to move
   the geometry, which an importer cannot do for a file's own
   placements. `r1_dm1_probe` used to assert that every typed refusal
   names a `MANIFOLD_SOLID_BREP`. It now pins `solid: None` as the
   aggregate gate's shape, citing this row.

Reproduce:

    cargo nextest run -p step-import -E 'test(r1_dm1_probe)'

- 2026-11-20 — **Note (EXCH, whole-patch promotion):** the l-bracket's two walls are exact rational cylinders, which import now promotes whole, so the C⁰-knot split no longer mints vertices along their rims. The unrecorded contacts the aggregate gate reads are now `VertexOnEdge` (a bolt's or nut's vertex on a bracket rim edge), where they were `VertexVertex` against split vertices; `r1_dm1_probe::dm1_no_longer_refuses_at_the_instancing_gate` pins the new kind. The l-bracket alone imports with the file's census, `(1, 1, 5, 6, 4)`. (EXCH lane A)

## Third-party files (2026-12-23)

Found by a sweep of 101 third-party STEP files (2026-12-23, PR 9928's importer, ε 1e-9, optimised build): 47 imported and 54 refused. Six refuse at the assembled body's at-rest gate
over contacts. Five are assemblies like dm1; NIST's `batman.step` is one
solid with 24 undecided contacts, so it may be a different matter.

- `isl-org/OpenBot` @ `75e7f8323c3b`, `body/mtv/cad/MotorAssembly/Motor_Bracket.step` (SIEMENS PLM Software NX 9.0; MIT; sha256 `0db02e864f48`)
- `isl-org/OpenBot` @ `75e7f8323c3b`, `body/mtv/cad/Joints/100deg_Joint.step` (SIEMENS PLM Software NX 9.0; MIT; sha256 `78b5bbbf96c7`)
- `Formlabs/foxtrot` @ `69fb37688892`, `examples/abstract_pca.step` (Open CASCADE 6.8; MIT OR Apache-2.0; sha256 `ce657edd78ef`)
- `FreeCAD/FreeCAD-library` @ `abe9eaf52431`, `Generic objects/pushpins/drawing-pin-with-cover.stp` (FreeCAD; CC-BY-3.0; sha256 `f184facf63a9`)
- `adafruit/Adafruit_CAD_Parts` @ `0be074c1c485`, `4056 USBC-to-microB-cable/4056-USB-C-to-micro-B.step` (Autodesk Translation Framework v11.7.0.108; MIT; sha256 `c6892fba3d39`)
- `usnistgov/engineering-design-models` @ `dc4ed1c352bf`, `models/Parasolid/NIST/Tom_Kramer/batman/batman.step` (EDS - UNIGRAPHICS 10.5; US-Gov PD as asserted by NIST; sha256 `b5e580057b05`)

- 2026-12-25 — **`abstract_pca.step` imports (PR 11219).** Its round seats were left undecided for the curved walls about them, each of which touches the plane it stands on along the seat's rim alone. Arm 1 of the census reads those walls' heights over that plane now, so the seats are recorded and the body passes: 2 solids, 9 faces, 15 edges, 10 vertices (`tier_gate`), a volume that agrees with the oracle's, and the same body after a second trip (`wild`). Whether the other five files move was not measured.

## Closed (2026-12-27): dm1 imports

What lies between two solids of a file is reported and refuses nothing (PR
11653, `[import]` step 5). dm1 comes in as seven solids at every ε, with 48
findings between them. Its volume is the one that the file's own numbers give
by hand, 102.7 + 2.05625π cm³ (`r1_dm1_probe`).

- **Question 1.** The touches are found, and withheld from the record because
  undecided pairs of curved faces lie between the same two solids. That is
  `work/atrest/the-census-cannot-record-a-curved-seat-between-two-solids.md`.
- **Question 2.** No refusal is left for dm1 to be named in.
- **The other files** are in
  `third-party-files-that-refused-at-the-assembled-gate-are-not-read-again`.

The part called the l-bracket above is brep `#503`, which is the bolt
(`r1_dm1_probe::the_bolt_alone_adopts_its_reversed_slit` now): the file's bracket is `#1136`, of 12 faces and 96.9 cm³.
