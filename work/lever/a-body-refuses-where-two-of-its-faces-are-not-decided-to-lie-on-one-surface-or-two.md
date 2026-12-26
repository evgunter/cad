---
id: a-body-refuses-where-two-of-its-faces-are-not-decided-to-lie-on-one-surface-or-two
kind: issue
title: A finished body refuses where the kernel cannot decide whether two neighbouring faces lie on one surface or on two, so an ordinary cone of flat facets refuses
status: open
opened: 2026-12-24
priority: P1
cost: H
design: true
---

**What happens.** Tier 3's check 12 (`mergeable_at_rest_errors`,
`crates/topo/src/validate.rs`) asks of every two faces that share an edge
whether a merge would make them one. Where the face-pair door
(`topo::boolean::carrier_pair`) decides neither one surface nor two, the
body refuses `MergeUndecidedAtRest`. The merge that ends a STEP import
refuses the same pair (`Merge { Escalated { NeighbourCoincidence } }`).

Neighbouring flat facets of a round shape reach it. Found by the review of
PR 10807, through the public STEP import at ε = 1e-6; `far corner` is how
far a facet's farthest corner stands off its neighbour's plane:

| body, all faces planar | far corner | main (`06416d11d6`) | PR 7948's branch with main merged |
|---|---|---|---|
| cone, radius 2 mm, height 5 mm, 100 facets | 7.3ε | imports | refuses |
| cone, radius 10 mm, height 30 mm, 240 facets | 6.5ε | imports | refuses |
| cone, radius 1 mm, height 5 mm, 64 facets | 9.4ε | imports | refuses |
| countersink, radius 3 to 2 mm over 1 mm, 100 facets | 8.4ε | imports | refuses |
| countersink, radius 4 to 2.6 mm over 1 mm, 100 facets | 9.2ε | imports | refuses |

At ε = 1e-9 these sizes import on both where the file states 1e-9; the same
shapes scaled to ε refuse. **Import reads at the coarser of ε and the
uncertainty that the file states**, so a file that states 1e-5 m has its
100-facet cone refused on main too, at the default ε (`Unheld`, measured by
a designer's scratch importer on main).
The far corner is about `r · (2π/n)² · cos(slope)`, and the gap is wherever
that lies between ε and Kε.

**Why the branch differs.** Main parts two carriers by the tilt between
them times the farthest distance in the faces, which is no distance of any
point (PR 7948). The branch asks for a known point of one face that stands
past the band off the other's surface. No point of these facets does.

**Also met by** a tetrahedron needle 2.6ε wide
(`a_hair_is_not_held_within_a_multiple_of_its_area`, `topo/props.rs`).

**It holds PR 7948 back from main**: Ev's standing word is that a class of
valid bodies which newly refuses comes to Ev where someone is likely to
write one (PR 8299).

Probes: `lever/main-merge-review` (`574820fcf5`),
`crates/step-import/tests/a_faceted_cone_imports.rs`.

**Measured further** (`lever/main-merge-review` @ `8e4635af4e`,
`review/PR-10807/`), at ε = 1e-6:

- Cones, countersinks and cylinders a few mm across: both trees import them
  down to 80 facets, main alone from 100 to 240, and neither from 300 up,
  where main refuses too (`Interpretation { Unheld { OneRecord } }`: the
  neighbours chain into one set and no record holds all of it). What the
  branch loses is a chord height of about 0.13 to 1.25 µm.
- Spheres of radius 5 mm: main alone from 26 by 13 to 30 by 15. Finer ones
  both refuse, most of them for other reasons.
- **A native body**: a bar 10 mm wide and 20 mm long with a crown of 3.5 µm,
  made by one `intersect` of a shallow roof with a narrow bar whose walls
  stand square to each top. Main builds it, with the right volume, and the
  branch refuses `Merge(BooleanMerge(Escalated { NeighbourCoincidence }))`.
  `a_shallow_roof_on_a_narrow_bar_is_built`.
- PR 7948's branch refused all of these before the merge too, the imports
  with another word.

**Operations refuse too** (a designer's probe at ε = 1e-6): a cone of 240
facets and radius 20 mm imports on both trees. Cut square to its axis, the
tip kept, main cuts it at a tip radius of 10, 2 and 1.4 mm. The branch
refuses all three, the first two in band and the last as `ClassUnheld`. On
main the export of the 1.4 mm tip does not import again (`Unheld`), against
`[tolerance.boundary]`. So the refusal has no lower end: below ε the
neighbours chain into one set and no record holds it.

**What the build owes** beside the rule itself, found by the designers
(`analysis/design-fork/lever-1224`, `undecided-faces/`):

- **The import's own pass** (`step_import`'s `one_record`) reads the same
  runs as the merge. Cured alone, the merge leaves finer cones refusing.
- **The edge's certificate.** `one_plane_along` (`restfront/open-edge`)
  refuses two planes decided one as far as the faces reach. An edge kept
  inside a run that stays whole can be exactly that, and it stands where
  the two planes still fix a line.
- **The needle** of `a_hair_is_not_held_within_a_multiple_of_its_area` stays
  refused, by the thickness of its blades (DESIGN [topology.tiers]) or by
  its loop's turn as on main, before the refusal here goes.
- **Which faces an operation changed**: nobody has checked that every
  operation can name them. One that cannot treats all as changed, and is
  listed here.
- **Not tried**: curved neighbours, and the `Interval` scalar.
- The reading of values at rest is kept as a test oracle over the edges
  that an operation changed, so that a door that forgets to ask is found.
- **Undecided spline pairs** refuse on main since 2026-12-24
  (`work/sectarms/two-faces-on-one-spline-surface-are-not-read-as-one.md`),
  at rest and in the merge. They are neighbours like any other, and stay
  two.
