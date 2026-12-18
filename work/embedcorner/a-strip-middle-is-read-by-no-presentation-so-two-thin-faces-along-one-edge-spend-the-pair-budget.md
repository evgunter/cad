---
id: a-strip-middle-is-read-by-no-presentation-so-two-thin-faces-along-one-edge-spend-the-pair-budget
kind: issue
title: A thin plane face Kε wide is read by no presentation (its strip's cap reads its rise in the band), so the tight rim's faces still spend the pair budget
status: review
opened: 2026-12-10
priority: P1
cost: M
branch: embedcorner/thin-face-cap
refs: [9056]
pr: 9513
---


## Finding

From EMBEDWALK's residue trace of `embedwalk/budget-refusals-on-valid-bodies-at-the-merged-gate`
(2026-12-10). The harness is the gate's ask carried onto main `e4ad0b1383` as a
log-and-pass hook, with a per-pair trace and `split_ground`'s split reasons
(`embedwalk/residue-trace-probe`, MEASUREMENT ONLY).

`present_plane` (`crates/topo/src/injective.rs`) answers `Unpresented::Local`
for a cell holding two line edges of its face that have no common end
(the `[e1, e2]` arm, `meet(e1, e2)` `None`). A thin face's cell holds both
long sides until it is cut narrower than the face. `split_by` cuts the
metrically longest side, which on a strip is its length, so the walk
halves the strip along its length until the pair budget runs out.

The closed row `embed/a-plane-cell-holding-both-sides-of-a-thin-face-is-read-only-below-its-width`
built a strip arm for this case and removed it, because no measured test
needed it then. It names what would bring the arm back:

> a body with two thin plane faces along one edge, neither with a
> single-edge end within reach of the cells along that edge, which
> refuses with the strip arm off.

The pin of the arm's absence is `injective`'s `a_strip_middle_is_not_read`.
These bodies are what that sentence asks for.

## Witnesses (traced)

- `topo` `a_corner_reads_only_its_own_sectors::generic_corner_six_runs` and
  `topo` `boolean::refusal_routes::offer_rows::tool_on_a_block_corner_tilted_at_its_arm`
  build the same body; their traces match pair for pair. Run 48538232207
  traced every pair, and run 48542494378 sampled the refused pair's
  geometry.
  - Face `5v1` is a strip: window `u ∈ [−5.025, 5.025]`, `v ∈ ±5.02e-4`.
    It shares an edge with `11v3` (window `u ∈ [−10, 1e-7]`, `v ∈ [9, 10]`),
    and they meet at 84.9°.
  - The refusing ask is `Budget(Pairs)` at depth 35. 65,458 of its 65,498
    splits are departure splits with both faces at that `Local` exit
    (`unpresented:plane:Local` at the `[e1, e2]` arm). Every cut halves
    along the strip's length; the strip's cell ends at 1.2e-3 by its whole
    width.
  - The test's other two refusing asks (`7v7`/`12v1` and `2v1`/`5v1`,
    both `Budget(Pairs)`) spend 64,189 and 64,209 splits at the same exit
    on both faces.
- `sweep` `review_fillet_h6_r1_probes::worst_admitted_obliquity_on_a_tight_rim_is_the_faces_corner`:
  `Budget(Pairs)`, plane `1v1` against plane `3v1` at 90°. Run 48540071534
  traced it in the lite trace, and run 48535357489 traced every pair. The
  refused pair's cells are `9.8e-4` by `1.0e-8`: the strip is 1e-8 wide.
  Both faces are at the same `Local` exit, which the test's whole trace
  reaches 390,488 times.

## Assigned by family (not run here; `#[ignore]`d print rows)

- `sweep` `fillet_h6_cap_rim::print_the_arm_at_a_small_k` (Pairs Plane/Plane)
- `sweep` `review_blend_k_rk_probes::print_rk_probe` (Pairs Plane/Plane)

## What a fix needs

The closed row's sketch: a planar presentation of the strip, the cell
clipped to the face between two line edges across it from each other.
Rebuild it with these bodies as its pins, and retire
`a_strip_middle_is_not_read`.

## Measured: a plane strip tangent to a cylinder at a closed conic's tip (2026-12-11, EMBEDWALK)

From the second residue trace of
`embedwalk/budget-refusals-on-valid-bodies-at-the-merged-gate` (`embedwalk/umbrella-trace-2-probe`, MEASUREMENT ONLY: the gate's ask logged and passed on main `7a8a776386`, each refused pair traced, each departure split's presentation states named; hosted `probe.yml` runs 48704418242 and 48707744177, slow set, default ε).
Four `sweep` tests in `a_closed_conic_in_the_partners_face` refuse
`Budget(Pairs)` at the same exit, on a plane strip against a cylinder:
- `a_boss_inside_a_hole_sharing_a_vertex_beside_the_tip`,
  `short_arcs_at_a_crescents_tip` and
  `short_arcs_at_a_turned_tip_at_the_finest_band`: Plane `3v1` /
  Cylinder `4v1`, and Cylinder `7v1` / Plane `8v1`, 20 or 21 refusing
  asks each (the three time out at 360 s with asks still to come);
- `review3_a_meeting_off_the_carrier_says_so`: Plane `3v1` / Cylinder
  `4v1`, 2 asks.

The plane face is a strip: window `u ∈ ±3e-6`, `v ∈ ±0.5` (or
`±0.25`). It shares both its long line edges and four vertices with
the cylinder (radius `0.3`), and it lies on the cylinder's tangent
plane along the ruling between them: the normals are 0.0006° apart
(`3v1` / `4v1`) or 179.998° apart (`7v1` / `8v1`), and the carriers
sampled over the refused cells meet to `1e-16`. Of the refusing ask's
splits on each pair, 65,311 to 65,452 are departure splits with the
plane `Local` at `present_plane`'s `[e1, e2]` arm (two line edges, no
common end) and the cylinder presented by a side (`P-side`). The
plane's cell is the one `refine` names on both pairs. At the budget the plane cell is the strip's whole width
by `2.4e-4` to `1.2e-4` along it, at depth 34 or 35.

Not determined: the strip bounds, with the cylinder, a sliver at most
`(3e-6)² / (2 · 0.3) ≈ 1.5e-11` thick. So a strip presentation alone may
not part the pair. The departure separator between a plane and the
cylinder it is tangent to is
`embedsmooth/no-first-order-separator-parts-a-tangent-seam-ruling-at-any-depth`'s
shape.

## Built and measured (2026-12-12, `embedcorner/strip-middle`)

`present_plane`'s `[e1, e2]` arm now reads two line edges with no common
end and no vertex in the cell as the strip between them: `along` on the
shared edge (on `e1` where neither is), capped at the other. The cap's
lean (the base on its face side over the reach) and its rise (its height
times the base's length, positive) are decided at
`SELF_INTERSECTION_CORNER` before the cell may read `Vacuous`. Both
edges shared is `Local`. `a_strip_middle_is_not_read` is retired for
rows that present the strip, and a counterexample search over strips'
and slots' middles (`a_presented_strip_middle_holds_the_faces_part_at_random`).
The body pin is `topo` `a_thin_faces_middle_is_read_as_its_strip::the_corners_bodies_read_their_thin_faces_middles_just_under_its_offer`.

**Instrument.** `embedwalk/budget-remeasure-instrument`'s log-and-pass
hook on main `4d3de09f9e` (`embedcorner/strip-middle-measure`, MEASUREMENT
ONLY, local runs, dev profile), with a count of the arm's refusals, each
`Unpresented::Local` exit counted by its line, and the depth floor's
cell pair logged. The topo witnesses are child rows: they were run
through their parents (`the_corners_offer_executes` and
`every_offered_tolerance_passes_just_below_it`), at `ε = 8.9991e-12`.

| witness | before | after |
|---|---|---|
| `generic_corner_six_runs`, `tool_on_a_block_corner_tilted_at_its_arm` (same bodies) | 3 asks `Budget(Pairs)`: `5v1`/`11v3` (9 faces), `7v7`/`12v1` and `2v1`/`5v1` (12 faces), about 130,000 exits at the arm each | the 9-face ask `Embedded` (0.14 s); the two 12-face asks `Budget(Depth)`, `1v1`/`7v7` and `2v1`/`9v5`, no exit at the arm |
| `worst_admitted_obliquity_on_a_tight_rim_is_the_faces_corner` | 3 asks `Budget(Pairs)`, `1v1`/`3v1`, both faces at the arm | unchanged pair and verdict; one face is presented, the other refuses at the cap's rise 65,061 to 65,111 times |
| `print_the_arm_at_a_small_k` (2 asks) | `Budget(Pairs)`, `1v1`/`3v1` | unchanged, at the cap's rise |
| `print_rk_probe` (13 asks) | 9 `Budget(Pairs)` `1v1`/`3v1`, 1 `1v1`/`5v1`, 3 `Crosses` `3v1`/`5v1` | 7 `1v1`/`3v1` at the cap's rise; the two tilted-plane asks moved to `Budget(Pairs)` `1v1`/`2v1`, two faces sharing nothing that the distance walk does not part (below); `1v1`/`5v1` and the 3 `Crosses` unchanged |
| the conic-tip strips (`a_closed_conic_in_the_partners_face`, 4 tests) | `Budget(Pairs)` on `3v1`/`4v1` and `7v1`/`8v1` | unchanged: both long sides are shared, so the arm answers `Local` (filed: `a-strip-sharing-both-long-sides-with-one-partner-is-read-by-no-presentation`) |

No other verdict of the runs moved: the other offer rows' refusals
(`flat_wedge_sunk_at_*`, `wedge_tilted_into_a_block_*`) read as before.

**What is left.**
- **The corner's two 12-face asks** now reach the distance walk's depth
  floor on faces converging on the block's corner: cells `1.9e-5`
  across at chart `(−10, −10)`, the block's top against the tool's top
  `9e-11` above it at `x ≈ 9e-4`, the tool's `1e-7` tilt. That is the
  shape of
  `embedwalk/two-plane-faces-converging-on-the-lying-pyramids-corner-reach-the-depth-floor`,
  where this instance is added.
- **The tight rim's strip is in the band by construction**: `1e-8`
  wide, `Kε` at the witness tolerance, so its cap's rise is not decided
  past the band. That is a width below the presentation's reading, not a
  presentation's absence.
- **The conic-tip strips**: filed, above.

So the row stays open on the tight rim's in-band strip. The corner's and
the conic tip's remainders are on their rows, and the tilted-plane
`print_rk_probe` asks' new pair is on
`embedwalk/a-slabs-two-caps-k-eps-apart-sharing-nothing-spend-the-pair-budget-in-the-distance-walk`
(traced 2026-12-13: the walk reaches two faces sharing nothing a band
apart once the slab's side strips are read).

## The remainder is a design question (2026-12-13, orchestrator)

The tight rim's strip is within the band by construction, so no cap is decided past the band. Whether the embedding question can and should certify such a face, and if not, what answers the body, is a question with several viable answers. It is weighed by designers first (`docs/DESIGN-FORK-PROTOCOL.md`), with brief `briefs/design-strip-in-the-band.md` on `embedcorner/briefs` (`f9d01e6a21`). A lane builds once the question is decided.

## Decided (2026-12-13, designers A and B converged after one round; no `[ev]` PR)

The record is on `analysis/design-fork/a-strip-in-the-band`.

**The premise was wrong.** The tight rim's witness is no thin-face limit. It is a slab whose thickness is exactly K·ε, the same float as the band's threshold. The `f64` door reads it as definite (`≥`), but every certified enclosure of it straddles K·ε, and splitting along the strip never narrows a width that is constant along it.

Designer A probed `rect(2, g·Kε)` extruded by `(ε, 0, h·Kε)`, at default budgets:
- `h = 1.01` with `g = 10`: `Embedded` in 6 ms;
- `h = 1.0` at any `g`: `Budget(Pairs)`.

So the strip arm already reads any width the band can decide.

**What is decided** (ratified text, applied):
1. **The strip middle's rise is read as a sign.** No width is decided in any presentation. This is EMBED's filed row `a-strips-middle-decides-its-caps-height-times-the-bases-length-at-the-band` (with PR 9120, ruled by PR 8533).
2. **The least distance of a pair of faces that share nothing is one bracket per pair, refined against the band.** In band, or holding the band's edge and no longer narrowing, it refuses typed as the band's finding, carrying the bracket. It lives in the distance walk (`clearance.rs`), not in `Interval::sign_within`.
   - `[topology.tiers]`: "These are facts of the two faces … Each is refined until it resolves against the band ([tolerance.measure])" (`[ev]` PR 8452).
   - `[tolerance.measure]`: "until refinement stops paying (a floor no round removes)" (`[ev]` PR 5574).
   - `[tolerance.recourse]` (i): exactly-on and in-band tell one story.

   This is EMBEDWALK's slab row, which this row is parked on.
3. **Witnesses built exactly on K·ε move off the edge or assert the typed refusal.** This is test-only, after (2).

**Filed beside it:**
- `a-slab-whose-cap-and-thickness-are-both-near-k-eps-spends-the-pair-budget-at-its-end-specks` (P2): designer A's measured finding, still `Budget(Pairs)` when both extents are near K·ε.
- `the-bands-edge-reads-more-than-k-eps-in-one-clause-and-at-least-in-another` (P3, design): the one text question, which is optional and Ev's.

## The slab's caps no longer stand first (2026-12-15, `embedwalk/slab-caps`)

The row this one waited on is closed. Two faces that share nothing are
now read by one bracket of their own, and do not spend the pair budget.
On `embedgate/gate` `9cc11090d2` with that bracket carried onto it
(`embedwalk/slab-caps-probe-gate2`, MEASUREMENT ONLY, runs 49662947567
and 49665968745), two tests still refuse `Budget(Pairs)` on `1v1`/`6v1`:
`review_fillet_h6_r1_probes::worst_admitted_obliquity_on_a_tight_rim_is_the_faces_corner`
(f = 1.002, K = 10) and
`fillet_h6_cap_rim::the_cap_rim_arm_is_unreachable_on_both_sides_of_the_crossover`
(K = 3). A per-root trace of the first finds that `1v1`/`6v1` shares an
edge. The body's only pair that shares nothing is `1v1`/`2v1`. So it is
a cap and a thin face along one edge: this row's shape.

