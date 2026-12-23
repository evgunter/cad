---
id: a-horn-of-two-arcs-on-a-plane-is-read-from-neither-arc
kind: issue
title: A plane face's horn between two arcs is read from neither arc, so the at-rest gate refuses a filleted line contact between pieces of unequal length
status: closed
opened: 2026-12-23
priority: P1
cost: E
closed: 2026-12-23
---


## Finding

Eight tests of `crates/sweep/tests/a_line_contact_between_pieces_of_unequal_length_builds.rs`
pass on main and are refused by the gate, `EmbeddingUncertified {
Uncertified { arm: Departure } }`, across a circle a cylinder wall and a
plane cap share. Traced at the default ε on `85793e605a`, `f64`, with the
landing census's refusal trace.

**The place.** Where one piece runs on past the other, the band's end is a
plane cap whose region runs out into the crescent between the fillet's arc
and the running wall's circle. The two arcs are tangent at the foot `T`
and leave it along one ray: a horn, its face between them. Where the other
side is a plate, the horn is a line and an arc, and it certifies: all eight
of the short rod's bodies on the long plate build before any fix. Each
body whose horn is two arcs is refused.

| body | `T` in the cap's chart | relative curvature at `T` |
|---|---|---|
| unit rod on a shorter plate, `r = 0.2` | `(0.74536, 0.33333)` | `1/0.2 + 1` |
| unit tubes, `r = 0.05` | `(0.95238, ±0.30491)` | `1/0.05 + 1` |
| rod of radius ½ in a unit bore, `r = 0.05` | `(0.89474, ±0.44659)` | `1/0.05 − 1` at the bore |

**The exit.** The cap's cell holding `T` and both arcs is
`Structural(Vertex T)` at every depth. The wall's cell is presented. The
chain is `present_corner` → `graph_read`:
- `leaves_curve` reads the other arc's height over the shared one. Its rate
  is zero at `T`, and the reading one order up asks that the arc leave
  along the shared one's continuation (`straight_angle`). A horn's leaves
  the other way.
- `curve_onward` then asks the two for one graph through `T`. The other arc
  runs back over the same columns, which it types `Structural`.

`horn_graph` reads a plane's horn from its curve where the other edge is a
line. Nothing reads one whose other edge is a curve.

**The bodies are valid there.** The cap is square to the wall, which it
meets in the shared arc alone. The horn's two arcs lie on circles tangent
at `T` with different curvatures, so they meet nowhere else, and the face
is between them. Tier 3 keeps the tie at `T`.

## The fix

`leaves_curve` reads a horn's piece at the vertex by the bend and the depth
it already reads a straight angle by (`bends_onto_face`), where tier 3's
tie puts the other arc past the read one toward the face (`horn_beside`).
The read arc is then presented alone, as `horn_graph` presents one beside a
line. Plane charts only.

**What it could wrongly certify, and what stops it.** Presenting the shared
arc alone claims the face lies on one side of it. That would be false if the
other arc crossed to the far side within the cell.
- The arc's height over the shared one is `η(s) ≥ η(0) + r·s + b·s²/2`, with
  `b` the least of `η″` over the whole piece and over every column of the
  cell. `b` is decided positive off its enclosure.
- The most it can dip is `r²/(2b)`, decided within ε. `η(0)` is the vertex's
  own gap, decided at the band. Both are concessions
  `[topology.tiers]` already makes at order two.
- Every later piece in the cell is signed at first order, and a piece that
  comes back into the cell is refused (`walk_from_vertex`).
- The tie alone certifies nothing: a tie stored on the wrong side meets a
  bend of the wrong sign. No tie, no reading.

Rows:
- `a_plane_horn_of_two_arcs_is_read_from_its_tie_and_its_bend` and
  `a_plane_horn_whose_arcs_cross_again_is_read_only_within_eps`, the reading alone.
- `a_horn_whose_arcs_cross_again_beside_its_vertex_refuses`, a body, and a
  control rather than this reading's guard: its lean of 1e-2 is decided at
  first order, so it refuses with the reading off too. No body found can be the
  guard. A tie whose dip passes ε needs a lean inside the band and curvatures
  within about 5e-8 of each other. In the cusp prism the walls meet along the
  kiss edge at that same lean, and tier 3 refuses the edge's description
  (`DescriptionUncertified`, tried at 9.9e-9 with curvatures 2.2e-8 and 3e-8
  apart). With no lean the same prisms pass tier 3 and run out of cuts between
  their walls. A body whose walls tilt apart at the horn was not tried.
- `a_horn_whose_arcs_curve_alike_within_the_band_refuses_typed` was there
  already: tier 3 refuses the body, so no tie reaches this reading.
- `a_cap_closing_in_a_horn_of_two_arcs_finishes_at_interval`: the module's
  three shapes (rod past plate, tube past tube, bore past rod) at
  `Interval`. The module's own tests are `f64` alone.

A cusp prism (`tier3_tests::cusp_prism`) has this horn at both caps and
certified before: its walls stay on one side of the cap's plane, which parts
the pair. A wall that runs on past the cap crosses that plane at the foot, so
the cap itself must be read.

## Measured

The eight tests, `f64`, one build with the reading switched off and on:

| ε | off | on |
|---|---|---|
| 1e-9 | 8 refused, every one with the exit above | 7 pass |
| 1e-6 | 8 refused | 8 pass |
| 1e-12 | 8 refused | 7 pass |

The one left is `a_seam_in_a_running_walls_strip_…`, at another exit, filed
as `a-short-shared-arc-between-a-tangent-arc-and-its-own-conic-is-read-by-no-corner`.

All of topo's lib tests at 1e-9, slow ones included, on `embedgate/merge-main`
at `eb80d42a81`: 12 fail, and the same 12 fail with the reading off. All 12 are
in the landing census.
