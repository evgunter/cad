# What the tier-3′ census refuses of the boolean's results

Measured on `87e0a5610` with `scripts/door-tier3-meter.py` (topo's
`door-tier3-meter` feature): every result the boolean's gate read is read
again by `census::census_and_certify` against its own contact records.
`scripts/door-census-classes.py` classes the refused bodies.

**Kernel-stated:** the counts, finding kinds, texts, margins, records, point
keys and surface kinds. **Numeric readings of the dumped bodies, not
verdicts:** touch / apart, the touch's shape, its seat, whether a record
covers it, and overlap depth. Two faces "touch" where they come within 1e-8.

## Totals

| corpus | ε | door calls | results read | refused | passed |
|---|---|---|---|---|---|
| topo, `ci` | 1e-9 | 1435 | 1101 | 1 | 1100 |
| sweep, `ci` | 1e-9 | 3105 | 2418 | 105 | 2313 |
| editor-core, `ci` | 1e-9 | 1866 | 1630 | 18 | 1612 |
| sweep, `ci` | 1e-6 | 3091 | 2415 | 115 | 2300 |
| sweep, `ci` | 1e-12 | 3093 | 2428 | 108 | 2320 |
| topo slow set, 508 of 509 tests | 1e-9 | 31564 | 26964 | 1175 | 25789 |
| sweep slow set, 272 of 1591 tests | 1e-9 | 8328 | 6331 | 560 | 5771 |

The `ci` profile leaves the slow set out. The sweep slow set was cut by the
build slot's two-hour budget: 272 tests is the priority tests and then
alphabetical order as far as `a_l…`, not a sample. In the topo slow set
`every_poked_crowns_crossing_faces_are_never_read_embedded` was stopped
unfinished; the test killed for memory was run again, passed, and made no
door call.

## By finding kind (results)

| kinds in one result | sweep `ci` | editor-core `ci` | topo `ci` | topo slow | sweep slow (part) |
|---|---|---|---|---|---|
| CensusUndecidable | 91 | 18 | | 39 | 511 |
| CensusUndecidable + UnrecordedContact | 1 | | | 54 | 32 |
| CensusUndecidable + CensusEscalated | | | | | 8 |
| UnrecordedContact | 5 | | | 1072 | |
| CensusUnsupported | 5 | | | | |
| BoundaryCrossesItselfUndecided | 2 | | 1 | | 6 |
| BoundaryCrossesItselfUndecided + CensusEscalated | | | | 10 | |
| CensusEscalated | 1 | | | | 3 |

## The cross-solid class (CensusUndecidable), curved

Two solids per result. topo's 93 are planar and are not in this table.

| the two solids | `ci`, sweep + editor-core | sweep slow (part) |
|---|---|---|
| touch along a line, through both faces' interiors, face–face record | 40 + 18 | 327 |
| touch along a line, an edge of each on it, recorded | 22 | 14 |
| touch along a line, an edge on the other's face, recorded | 7 | 18 |
| touch along a line whose length no record covers (ends only) | 11 | 10 |
| touch along curves, a face–face record among the records | 0 | 5 |
| touch at points, recorded | 7 | 92 |
| touch at a shared point key, no record | 0 | 5 |
| touch along a circle, recorded | 0 | 1 |
| touch along a circle, no record of the circle | 1 | 32 |
| ball and torus with a face–face record on a circle (`unread` by the script) | 0 | 22 |
| two cones through one apex, whose touch the script reads unreliably | 0 | 10 |
| apart, not proved | 4 | 14 |
| within the band of a touch | 0 | 1 |
| **all** | **110** | **551** |

No overlap was read in the `ci` set. In the slow part the script reads one in
two of the cone results; their tests assert the closed-form volume and the
region lattice, so that is taken as the script's error on cones.

One `apart` row in each column is a sphere pair the script calls a touch; the
coordinates show the cap and the sliver 0.35 apart, as the test says.

## Undecidable face pairs

| pair (planar face + arc = has a curved edge) | `ci` touch | `ci` apart | slow touch | slow apart |
|---|---|---|---|---|
| Cylinder, Cylinder | 64 | 0 | 240 | 41 |
| Cylinder, Plane | 126 | 8 | 450 | 2 |
| Cylinder, Plane + arc | 118 | 0 | 1398 | 142 |
| Plane, Plane + arc | 231 | 1 | 553 | 41 |
| Plane + arc, Plane + arc | 25 | 0 | 515 | 102 |
| Plane + arc, Sphere | 0 | 2 | 0 | 24 |
| Cone with Cone, Plane or Plane + arc | | | 148 | 1 |
| Cylinder, Sphere | | | 0 | 8 |
| Sphere, Sphere | | | 1 | 0 |
| Sphere, Torus and spline pairs (`unread`) | | | 32 in all | |

A pair of a touching result mostly meets at an end point of the touch, not
along it: of the `ci` 575, 467 meet at points, 97 along a line or circle, 11
are apart. A tangency with a face–face record is not itself undecidable; its
faces' neighbours are.

## Files

- `fast-1e-9/`: the classed tables for the `ci` set.
- `slow-1e-9/`: the same for the slow sets, compressed.
- `fast-*.tar.xz`, `slow-1e-9-sweep-partial.tar.xz`: each run's meter table
  and refused bodies. The topo slow set's bodies are not kept (4 MB).
