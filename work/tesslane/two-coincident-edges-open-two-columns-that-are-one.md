---
id: two-coincident-edges-open-two-columns-that-are-one
kind: issue
title: mesh: two coincident edges open two columns that are one, and the face meshes as a hole
status: closed
opened: 2026-09-22
priority: P3
cost: M
closed: 2026-12-10
---


Found by TESS-5's reviewer, who constructed the body TESS-5's sweep had
named as the blind spot of its guard and argued (without proof) was not
a valid body. It is reachable through the Euler doors, so the argument
was wrong and the residue is real. P1, cost D.

**The body.** A sphere slit bounded by two COINCIDENT edges: `mvfs` at
the north pole, `mev` along a great-circle arc to the south pole, then
`mef` (`MefSite::Chords`, `he_plus`/`he_minus` of that edge) with the
SAME `arc_of_circle` again — V2 / E2 / F2, two distinct edge keys on one
carrier between one pair of vertices. Tier 3 refuses it
(`ScaffoldAtRest ×2`), and `tessellate` does not re-validate.

**Measured on TESS-5's head** (`05063dc76`, default ε, δ = 0.05):

- both doors `curved::require_iso_rectangle_face` cites admit it;
- `walk::require_two_columns` ADMITS it: both poles are junctions, so
  both traversals open, and the two openings carry two distinct EDGE
  keys — the guard's premise, satisfied;
- the two edges state the same column (one carrier ⟹ one
  `chart_iso::mid_azimuth`), so the walked domain has zero width;
- debug assertions on: panic at the cross-face census, `chord segment
  (0, 2)` an edge of 0 face triangles. Off: `Ok`, `patches [0, 0]`,
  `check_mesh` = `Err(NoTriangles)` (TESS-4's arm; `tessellate` runs
  `check_mesh` in no build).

Rowed where it is reached, so the state is recorded rather than only
described: `crates/mesh/tests/loops_with_no_rim.rs`,
`two_coincident_edges_still_walk_to_zero_width_and_this_is_what_answers`
(both profiles pinned).

**Which structural rung is missing.** TESS-5's guard refuses a rim-free
loop whose iso-side openings are carried by ONE edge, on the reading
that one edge states one column. That is sound and it is not enough: two
DISTINCT edges can state one column too, when they share a carrier. The
rung above edge identity is CARRIER identity — two openings whose edges
resolve to the same curve geometry are one column, and the body-level
statement of that is "two coincident edges", which tier 3 already
refuses under another name (`ScaffoldAtRest`). So there are two honest
routes and they are different decisions:

1. **Tier-2/3's**: a body with two coincident edges is invalid, and tier
   3 says so today for this body. If the mesh lane is allowed to assume
   what tier 3 refuses, this row is a contract question (does
   `tessellate` require a tier-3-valid body?) and not a guard. D9 and
   `tessellate`'s contract say it does NOT re-validate, which is why
   TESS-1 and TESS-5 refused their own members rather than lean on a
   door in front of them — so this route needs the contract changed, not
   just a citation.
2. **The walk's**: compare the openings' carriers, or their `u_raw`
   values. The reviewer's note, recorded because it is the tempting
   shape and it is wrong for this guard: comparing the openings' `u_raw`
   **bitwise** would separate these two bodies and would need no ε at
   all (one carrier gives one `mid_azimuth`, bitwise). But it is a
   coordinate comparison, not the loop's incidence, and a zero-width
   refusal decided on two floats being equal is the shape D2 row 1 and
   TESS-1's precedent both steer away from. Carrier identity
   (`Edge::curve` keys, or the certified geometry behind them) is the
   incidence-shaped version of the same test and is where a unit taking
   this row should start.

**Reach.** The Euler doors, and any caller that meshes without
validating. Not import: an exporter stating one arc twice between one
vertex pair is what the normalization row
(`work/importgate/import-normalizes-the-rim-only-cap.md`) is about for the
other member, and nothing has measured this one through the STEP door.
Not the cylinder or torus twin: with no pole, both junctions of a
coincident-edge slit are continuations, the loop opens one iso side, and
TESS-5's guard refuses it (measured by the reviewer). **The residue is
the sphere's and the cone's.**

## Measured (PR 4074, `join/pinch-one-vertex-per-cone`)

The curved lane now refuses `TessellateError::PinchWedge`, typed and
in every profile, where a CDT handle receives a second distinct mesh id
(`curved.rs`'s insert closure). The two coincident edges' chord points
land on one handle, so this body refuses there. It no longer panics at
the census (debug assertions on), nor meshes two empty patches with
assertions off. `loops_with_no_rim::two_coincident_edges_still_walk_to_zero_width_and_this_is_what_answers`
is re-pinned to the refusal and passes in both profiles. The guard this
row asks for, telling two coincident edges from two distinct columns at
`walk::require_two_columns`, is still not built: the refusal lands at
the CDT, after the walk.

## Moved to TESSWALK (what the walk and the lanes decide: structural premises, and readings taken off undecided numbers) (2026-10-28)

Cut out of TESS by its semantic-seam split (`work/README.md`, Track size) when TESS measured 146 budget points against 30. Moved by `git mv`; the id and body are unchanged.

Moved from TESSWALK to TESSLIE on 2026-11-20, by `git mv`, when TESSWALK merged into TESSLIE: TESSWALK held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one TESSLIE carries.

## The walk no longer reaches the zero-width state (TESSLIE lift-turns, PR 7303, 2026-11-21)

A rimless band's columns are read off the loop's stored lift now, through
the face's domain read (`mesh::walk::band_columns` over
`trimmed::face_domain`). The body above, built through the Euler doors,
stores none, so `tessellate` refuses it `DomainUnread` (a lift gap) in
every profile before the walk opens a column. Nor can it be given one:
`topo::mint_pcurves` refuses it `SingularTurn { miss: EdgesCoincide }`,
since two edges leaving a pole along one direction give the turn there no
decided width. Both are pinned by
`loops_with_no_rim::two_coincident_edges_have_no_lift_for_the_walk_to_read`.
So the zero-width walk this row describes is unreached on any body the
mesh lane reads, minted or not; the carrier-identity rung it names is
still absent from the walk, but its one witness no longer reaches it.

## Closed (2026-12-10)

PR 8613 removed the site: `walk::require_two_columns` and the curved lane's column-opening walk were retired, and no mesh lane opens columns from a loop's openings any more. Every curved face meshes on the chart lane, over its stored lift (`trimmed::face_domain`, `Body::face_lift`). As the section above records, that lift does not exist for this body:
- Built through the Euler doors, it refuses `DomainUnread { Gap }`.
- `topo::mint_pcurves` refuses to mint it (`SingularMiss::EdgesCoincide`).
- Both are pinned by `loops_with_no_rim::two_coincident_edges_have_no_lift_for_the_walk_to_read`.

So nothing in the tree can produce the zero-width domain, and the carrier-identity rung has no mesh reader left to live in. Two coincident edges are refused where the lift is minted. The test file's docs still cite this row's path as the history of that pin. That is prose, not a pin: `scripts/gates/pin-cites-an-open-row.sh` passes with this row closed.

- 2026-12-26 — moved from TESSLIE to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.
