# EMBEDCORNER second-order spike: is κ_rel enclosed over the walk's cells tight enough?

MEASUREMENT ONLY, never merged. Base `origin/main` `c082b92ef7`. Brief
`briefs/second-order-spike.md` (`embedcorner/briefs` `4f1c085429`); unit
`the-second-order-parting-encloses-its-curvatures-tightly-enough-to-certify`.

## Harness

- **Census door** (`TMP_GATE`): `AtRestBody::validate` asks `clearance::embedded`
  of every solid it finishes (the door from `converging-walls-measure`).
- **Hook** (`TMP_SPIKE`, `injective::tmp_spike`), on every touching two-face cell
  pair the walk reads. It reads a tie in three shapes:
  - **ES**: an `EdgeClass::End` edge, which the walk refuses at depth 0 today.
  - **VS**: two faces with one tangent plane at a vertex they share alone,
    one edge of each leaving it along one ray.
  - **VC**: two edges of one face leaving a vertex along one ray (a horn or a lens).
- **κ_rel**: on surfaces, `n·(S_uu a²+2S_uv ab+S_vv b²)/|S_u a+S_v b|²` along
  the departure direction, one fixed n, κ_x − κ_y. On curves, `C″·(n×t)/|C′|²`
  of each edge's piece leaving the vertex inside the cell's ball.
- **Forms**: **pc** the natural enclosure over the cell; **mvf** the
  mean-value form about the contact (∂κ by `Dual<Interval>` jets); **vx** the
  point value at the contact (what a tier-3 fact carries).
- **Cells**:
  - `W`: the walk's own cells, the worst cell holding the contact kept per depth.
  - `D`: a descent by the walk's split rule (the wider cell, across its longer
    metric side), keeping the halves that hold the contact, to depth 40. It is
    the only source below depth 0 for End edges.
- **Runs**: tier 3's (`extent_of`, on every contact) and the cell's (ball
  reach). Passes: ½·|κ|.lo·run² > K·ε (`escalate`, 1e-8) in every cell at the
  depth. Ball = √(2Kε/|κ_vx|).
- **Scalars**: `f64` as built; `Interval` native on the one body the suite
  finishes at it (`the_valley_fills_at_interval`); `Interval~` every f64 body
  with each carrier datum widened by 4 ulps (`lift::TmpWiden`), an emulation,
  since these boolean-built fixtures have no Interval twin.
- **Run**: release, `TMP_GATE=1 TMP_SPIKE=1 cargo test -p sweep --test all --
  wedge_end_doors:: split_across_a_revolve_seam::a_plane_touching
  tang_circle_cylinder::parallel_cylinders_that_pierce a_knife_edge_fillet_builds
  a_swept_cusp_is_legal_at_rest two_wedge_ends_on_one_line blend_recourse_followability
  --test-threads=1`. 71 tests; 317 contacts at f64, of which 301 are on the 32
  tests whose bodies are valid (item 5 below has the other 16).
- **Data** in `measure/second-order-spike/` (`contacts.csv`, `summary.md`,
  `gate-verdicts.txt`, scripts). All 136 524 decided enclosures contain the
  point value; none has the opposite sign.

## Per witness

The rows are f64; `Interval~` reads the same depths on every row. Each cell is
|κ_rel|.lo in the worst cell holding the contact; vx passes at depth 0 everywhere.

**1. Plane tangent to a hole** (`a_plane_tangent_to_a_hole_answers_every_op`).
2v3 × 7v1 at 5v1 (VS), κ_vx = −1, tier-3 run 2.24, ball 1.41e-4, the walk's
own cells to depth 40:

| depth | 0 | 4 | 8 | 10 | 12 | 16 | 20 | 30 | 40 |
|---|---|---|---|---|---|---|---|---|---|
| pc | 0 | 0 | .471 | .471 | .806 | .945 | .986 | .9991 | .99999 |
| mvf | 0 | 0 | 0 | 0 | .351 | .874 | .970 | .9982 | .99997 |
| cell run | 2.29 | 1.25 | .625 | .451 | .313 | .156 | .078 | .014 | 2.4e-3 |

- **All four VS contacts** (2v3 × {7v1, 8v1} at {5v1, 11v1}): pc is decided
  at depth 6–8 and passes with the tier-3 run by depth 8; mvf by depth 11.
- **Cell run**: pc passes over [8, 40]. At depth 40 the cell is still 17×
  the ball.
- **Above depth 8, pc is ±∞**: the wall's cell spans an arc wide enough that
  sin² + cos², enclosed apart, reaches 0.
- **The six cap-corner VC contacts**: pc at 10, mvf at 15.

**2. Lens: a plane touching a bore's rim** (both `split_across_a_revolve_seam`
tests, 47 VC contacts). 1v9 × 2v5 at 5v3, κ_vx = −1.09, tier-3 run 0.5,
ball 1.35e-4, 16 walk cells per depth:

| depth | 0–6 | 8 | 10 | 12 | 16 | 20 | 30 | 40 |
|---|---|---|---|---|---|---|---|---|
| pc | 0 | .043 | .080 | .080 | .099 | .0997 | .1001 | .1001 |
| mvf | 0 | 0 | 0 | .029 | .097 | .099 | .1000 | .1001 |
| cell run | 1.15–.57 | .259 | .170 | .122 | .060 | .030 | 5.3e-3 | 9.3e-4 |

- **The lens is narrower than every cell**, so each enclosure spans the whole
  lens and the worst cell stalls at 0.10.
- **All 47 contacts**: pc is decided by depth 10, mvf by 16, and pc passes
  with the tier-3 run where it decides.
- **Cell run at depth 40**: the margin is 4.3e-8, 4× the band.

**3. Horn: the zero-angle corners of the lune and crescent caps** (246 VC
contacts). `a_crescent_whose_arc_is_shorter_than_its_foot_refuses`, 1v1 × 4v1
at 6v1, κ_vx = 1, tier-3 run 0.29:

| depth | 0 | 4 | 8 | 12 | 16 | 24 | 40 |
|---|---|---|---|---|---|---|---|
| pc | .181 | .409 | .663 | .821 | .908 | .977 | .9985 |
| mvf | 0 | 0 | .560 | .930 | .986 | .9992 | 1.0000 |

- **All 246**: pc is decided at depth 0–10 and passes there with the tier-3
  run. mvf is decided at the same depth or up to 13 later.
- **`tang_circle_cylinder::parallel_cylinders_that_pierce_build_at_the_closed_form`
  holds no tie on this tree.** The row names it as a horn, but its corner at
  `9v1` opens about 17° (1 − cos = 0.045), and it refuses Departure at edges.

**4. EMBEDSMOOTH's End edges** (52 ES contacts on 29 tests, all descent below
depth 0). Columns: decided depth, pc / mvf, then the depth at which it passes
with the tier-3 run, pc / mvf.

| test (f64 = `Interval~`) | κ_vx | decided | passes, t3 run |
|---|---|---|---|
| `a_cusp_extrude_is_legal_either_way_it_extrudes`, `a_raw_authored_cusp_is_legal_like_the_door`, `a_hole_cusp_is_a_legal_slit_at_either_sign_and_either_winding`, `a_hole_cusp_extrudes_to_a_legal_slit`, `a_lune_refuses_a_ball_wider_than_its_crescent`, `the_chamfer_refuses_every_knife_at_its_one_arm`, `wedge_end_doors::a_box_over_the_cusp_line_answers_every_op` | 0.5–2 | 11 / 15 | 11 / 15 |
| `two_lune_cavities_kissing_at_their_cusps_refuse_their_wedge_ends`, `a_split_through_the_hole_or_across_a_declared_cusp_still_cuts` | 0.5 | 10 / 15 | 10 / 15 |
| `a_cusp_revolve_is_legal_partial_and_full` | 1 | 8 / 14 | 8 / 14 |
| `a_crescent_whose_arc_is_shorter_than_its_foot_refuses`, `a_cylinder_plane_cusp_loses_its_horn_in_every_pose` | 1 | 3 / 11 | 3 / 11 |
| `the_valley_between_two_touching_tubes_fills` / `…through_the_boolean…` | 2 | 6, 4 / 10 | 6, 5 / 10 |
| `the_valley_fills_at_interval` (**native Interval**) | 2 | 5 / 10 | 5 / 10 |
| `a_cusp_loft_passes_with_its_nurbs_seam_unjudged_by_kind` (NURBS) | 0.5 | 23 / 22 | 23 / 22 |
| `a_revolve_wire_case_cusp_is_legal_on_its_one_rim` (pole) | 1 | 8 / **never** | 8 / **never** |

- **The pole row** (`a_revolve_wire_case…`): the cusp edge runs into a
  singular point of one chart.
  - pc's lower bound stalls at 0.353 (true κ = 1), and its upper bound is 1e31.
  - mvf is ±1e64 at every depth.
  - pc still passes with the tier-3 run (margin 0.10). With the cell run at
    depth 40 the margin is 1.05e-8: the band itself.

## Recommendation: (i), the per-cell enclosure as it is, levered at tier 3's run

- **(i) is enough on every valid witness, at both scalars.**
  - Every contact is decided off zero and passes K·ε with tier 3's run: by
    depth 11 on analytic faces, 23 on the NURBS loft, and 0–10 on horns and
    lenses.
  - Once the sign is decided, |κ|.lo ≥ 0.04 and the run is ≥ 0.2, so
    ½·|κ|.lo·run² clears K·ε by 10⁵–10⁸. The margin costs no depth beyond
    the sign.
  - What limits the walk is deciding each cell's sign, and every form has to
    do that through per-cell enclosures.
- **(ii) The mean-value form is worse here, not tighter.**
  - Of 301 contacts on valid bodies, it decides later on 294 (by 1–13
    depths), at the same depth on 5, and sooner on 1 (the loft, by one).
  - It never decides at the pole.
- **(iii) κ_rel from tier 3's fact passes at depth 0, but buys no depth.**
  - The cells still need their signs.
  - Its use is the at-once in-band refusal at the vertex, which PR 8059
    already gives tier 3.

## What would make the arm refuse valid bodies

1. **Levering at the cell's run instead of tier 3's.** The ball does not
   shrink with the body, so the margin fails once the walk's cells are smaller
   than the ball. At depth 40, the cell holding `a_cusp_revolve_is_legal_partial_and_full`'s
   cap corner is already 0.86× the ball. Elsewhere the cell run holds by only
   1.05× (pole), 4× (lens), and 1.7–21× on the rest. A smaller body, or a
   larger K·ε, fails.
2. **Enclosing the hull of an edge's parameters in the cell.** On the lens,
   the rim circle has both ends in the cell, so that hull is the whole circle,
   `|C′|²` encloses to [0, 2r²], and κ never decides. This was the harness's
   own first reading of all 47 lens contacts. The fix is to enclose the piece
   that leaves the vertex.
3. **Refusing on an unbounded enclosure rather than splitting.** A wide
   cylinder cell encloses sin² + cos² down to 0, so κ is ±∞ above depth 8 on
   the hole. It decides after splitting.
4. **Reading in-band from a cell's lower bound.** At a singular chart point,
   pc's lower bound converges to a fraction of κ (0.35 here). The in-band
   refusal has to come from the vertex fact, and mvf never decides there.
5. **Reading one direction chosen from the edges.** On
   `wedge_end_doors::a_nested_aligned_touch_answers_every_op` the shared ray
   is the tangent ruling, and κ_rel = 0 along it on 6 of 8 contacts. That
   body is invalid: it is TANG's open row `a-nested-internal-kiss-subtracts-as-two-pi-seams-and-a-record-where-its-crescents-are-material`,
   and the door reads it `Crosses` at 8.9e-16 between 3v1 and 7v5. On a valid
   body, a ray along which the faces agree to every order would read in band,
   so the direction should be tier 3's fact.
