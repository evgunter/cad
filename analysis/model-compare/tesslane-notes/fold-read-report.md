fold-read REPORT. Frozen head: c8d0b607be4a5de4c0c12caea1771a5bab7cd2a6 (tesslane/fold-read, PR 8617). `gate ok`: success. `closure` was still running when I sent this. Nothing more gets pushed until you answer.

MEASURED BEFORE THE CHANGE: the item's statement held to the triangle. extreme_torus face 4v1 on the chart lane: FoldedTriangle at δ 3 and 1.4; 642, 1092 and 492 triangles at 0.7, 0.35 and 0.18; face 3v1 at the curved lane's counts. On main the route hands both faces to the curved lane, and join::held never ran on them (no split at any δ from 3 to 0.09; the curved lane reads no fold of its own).

BUILT: the corner read, as you ruled (detail in the PR text below). Two premises of the item were false, and the item now says so: the ruled walk's apex carries the far end ruling's u, and the chart centroid is not a point of the triangle.

MOVED: quarter-turn funnel [544, 420] → [554, 420] (578 with the exemption out). an_over_delta_first_guess…'s own-budget check moves from 2× to 1.25× steps. The join fold fixture is re-witnessed. chart_table's outward_points_off_the_axis_exactly_when_sense_is_set is retired and replaced by the validate rows. No goldens, budget rows or frames move ([render] not needed: the meshes that change are test fixtures and the funnel).

RUN: release, the whole mesh suite with its slow set (606) and sweep's 66 meshing modules (658), with a per-triangle log of main vs centre vs corners; CI gate on the head; clippy, fmt, the doc gate's flags and work.py lint locally. The sweep reds there are the three known GREEN main-reds.

FILED: nothing. The sweep below found no hit outside mesh.

UNSURE: the constructed pole sliver (outward at its corners, the patch's image turned past square to it) is not seen laid on any lane. The tie row pins a count (1656) that depends on the correction's schedule.

=== PR DESCRIPTION (paste) ===
## The fold read is at a triangle's stored corners

**What.** `validate::folded` is the one read of a triangle's winding against its face: folded where the normal does not face the way the face does at one of its corners, at the corner's stored position (`geom_brep::implicit_outward_normal`; the corner lies on the carrier, so the foot is the corner itself). A zero dot, or a NaN at a corner read, is a fold. A cone's apex and a spindle sheet's apexes have no normal and are not read, by the lane's own singular flag; a sphere's pole is read. A triangle with no corner read is folded. The emit pass and the ruled walk call it through `AnalyticRow::folded`, and `join::held` through its `folded` closure, each passing positions and singular flags. `AnalyticRow::outward` and `validate::centroid` are gone. The read is a condition at the vertices and bounds nothing between them; its doc names a constructed sliver beside a sphere's pole that passes while the image of its chart patch turns past square to it.

**Why.** Every reader handed the carrier the triangle's flat centroid, a point off the surface. On a torus whose tube is thinner than a chord's sag (`review_m2_pr6_errors`'s `extreme_torus`, radii 10 and 0.05) that point lies past the core circle, its foot is on the far side of the tube, and every sound triangle of a half-tube face read folded: FoldedTriangle at δ 3 and 1.4, and 642, 1092, 492 triangles at 0.7, 0.35, 0.18 where the face takes 104, 144, 200. On the chart lane both faces now mesh at 64, 72, 104, 144, 200, 280 (δ 3 to 0.09).

**Why not the chart centroid.** It was tried first and dropped. It needs the right copy of every corner, and the ruled walk labels its apex with the far end ruling's u (20° cone: apex u 2.842 beside corners at −π and −2.394; reds in `split_rulings`). It also misreads both ways: a pole's fan triangle wider than π faces away at every corner while the sector's middle reads it outward (θ = π + 10⁻³: −0.003 at the corners, +0.256 at the centre), and laid slivers beside a pole are outward at all three corners (+0.010) and read folded at the centre (−0.004 to −0.011).

**Evidence** (release; the mesh suite with its slow set and sweep's 66 meshing modules; per triangle, main's flat-foot read vs the chart centre vs the corners):
- 484 thin-tube triangles main folded and the corners do not.
- 410 cone triangles beside an apex that main passed and the corners fold: a corner faces away plainly (−0.019 to −0.154); the fold cure rebuilds them.
- 336 evaluations the chart centre flags and the corners do not, all in the two `spheres_crossing_off_every_edge` rows (both mesh) and 0 elsewhere; 6 there that the centre misses and the corners catch (−0.0004 at all three).
- Ties: a pole and two corners exactly π apart (the lattice's ±π/2 columns) span a meridian plane, so the dot is exactly 0 at every corner. Zero is a fold, now by rule. Main read them by the flat point's rounding: +2.2e-16 in `an_over_delta_first_guess…` (passed) and 0 in `a_face_takes_both_cures…` (folded).

**What moved.**
- `reach_probes::a_quarter_turn_needle_funnel_keeps_its_ungraded_lattice`: [544, 420] → [554, 420]. Its triangles beside the apex face away at a corner (−0.1540, −0.1510, −0.1419, −0.1142, −0.0191), and the fold cure adds 10. With the quarter-turn exemption taken out it reads 578, so the row still tells the exemption apart.
- `trimmed::tests::an_over_delta_first_guess_is_corrected_and_refuses_typed_without_the_correction`: its own-budget check (fold budget 0) runs at 1.25× steps, not 2×. At 2× the lattice lays the tie, a fold a zero budget cannot cure; main's green there rested on 2.2e-16.
- `trimmed::tests::a_face_takes_both_cures_fold_first_on_two_counts` keeps its counts. They now rest on the tie read as a fold by rule, not by rounding.
- `join::tests::a_split_piece_that_folds_refuses_its_face`: re-witnessed by search with triangles sound at every corner, whose split piece folds. The old fixture spanned more than half the tube and faced away at a corner.
- `chart_table::tests::outward_points_off_the_axis_exactly_when_sense_is_set`: retired. Its subject (the sense bit through the carrier) is held by the validate rows.

**Rows added.**
- `validate`: each corner on every analytic chart under either sense (seam; poles and apexes, with far copies reading alike; the thin tube); the pole fan past square (π ∓ 10⁻³, 3.5, with the three corner dots equal on the sphere); a cone's apex fan wider than π (folded at its rim, the apex unread); a triangle with no corner read.
- `trimmed`: `a_tube_thinner_than_its_sag_meshes_on_the_chart_lane` (the thin torus at five δ, through `Routes::with_trimmed`, test-only; red on main's read); `a_pole_triangle_through_the_axis_is_a_fold_the_cure_meshes` (exact zero dots; FoldedTriangle with no fold rebuild; 1656 triangles at the shipped budgets).

**The join's open end.** On `extreme_torus` main's curved meshes pass with every triangle of face 4v1 reading inward because `held` never ran: no side is split there at any δ, and the curved lane reads no fold of its own.

**Sweep.** Shape: an off-surface point handed to a carrier's normal (`implicit_outward_normal`, `implicit_gradient`, `topo::face_normal::face_outward_normal_at`, `sweep` battery's `outward`) to decide a triangle's or facet's side. Hits outside `mesh` (geom-brep `dihedral_side`, `polygon_orientation`; topo `splitting::join`, `boolean::reduce`, `boolean::overlap`, `boolean::vtxfac`, `census`, `validate`, `side_reader`, `ruled_region`; sweep `blend::battery`) all read at a vertex, an edge sample, a contact point or a query foot, a point read as on the face: not this unit, no defect. The rest are test code. Second pass at the gap (a centroid or a three-point mean): planar, test or render only. Blind spot: callers traced one level past each wrapper, not every caller of every caller.

**Not done here.** `[mesh.winding]` in the README is unchanged.

Item: `work/tesslane/the-fold-census-reads-its-normal-off-the-triangles-patch-on-a-thin-tube.md` (closed, both false premises corrected).

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01BJC3B5FXkR1SS9rUpu8ktV
=== END ===
