Unit: `work/embed/beside-a-tangent-contact-the-certificate-reads-a-sign-and-a-depth.md` (decisions 2, 4 and 5 of PR 8533). Base `embed/no-run-gate` (PR 8537) at `72682e4ba2`, which has not moved; head `1b22872a13`. This is the fix pass on the frozen `39f4dd1b99` (`briefs/fix-contact-depth.md`), then the last pass on `1a793f283f` from both delta reviews (`briefs/fix-contact-depth-2.md`, letters A–H). Main is not merged; the stack takes it through its base.

## Beside a tangent contact the certificate reads a sign and a depth

**What it proves.** Where two faces leave what they share along one tangent ray, the first order (the rate at which one face leaves the other's carrier) is zero at the contact to the band, so nothing at first order parts them. Ev's ruling on PR 8533 (`docs/DESIGN.md` `[topology.tiers]`) reads the parting one order up, through two readings over each cell:
- **the sign**: the relative curvature across the contact, decided one strict sign over the cell against no band (`one_sign`, read by `curves_off`);
- **the depth**: rate² ÷ (2 × the least relative curvature over the cell), in metres, decided within ε by `crate::order_two::depth_within`. It is held within ε on its own and never summed with the shared edge's certified error (decision 4).

By Taylor's theorem each line across the contact stands at least r·s + κ·s²/2 past the separator, where s is the distance from the contact. Its least over s ≥ 0 is −r²/(2κ). So no point lies deeper on the wrong side than the depth, and that depth is a crossing the proof concedes. No length of the faces enters either reading.

**The depth is blind to the rate's sign**, as the ruled clause is. A face leaving at +α toward the side it curves to never dips under the separator, yet it refuses as its twin at −α does, which crosses by R·sin²α/(2 cos α). That narrows only. The rows that pin it say so, and each holds its crossing twin (below). A sign-aware depth would revise `[topology.tiers]`, so it is filed, not built: `work/embed/the-contact-depth-is-blind-to-the-rates-sign.md` (P3).

**The contact's point first** (decision 5), at the end, at the corner and at the tie. Both readings are taken at a point of the contact before any cell is read:
- for an edge's end, the middle point of the zero side;
- for a corner, the corner point;
- for a tie, the bends at the vertex.

A reading that fails at a point fails on every cell holding it, so a failure there is never split to the depth floor. It is refused at once as `EngineRefusal::TangentContact { a, b, shared, radius, failed }`. `radius` is the recourse: the relative curvature's reciprocal at that point, from the least magnitude of its enclosure, infinite where no sign was read. `failed` (`TangentReading`, C) says which reading failed:
- `Unread`: the curvature has no certified enclosure;
- `NotOneSign`: its enclosure holds zero;
- `AgainstTheParting`: one sign, decided against the way the faces part (a tie's bend);
- `Deep`: one sign the faces part by, and the depth is past ε.

`say()` and the shell's cavity sentence read `failed`, each case in its own words; only `Deep` names ε. Otherwise a cell where either reading does not resolve is split.

A point read that reads nothing is no failure. A speed enclosure that is not positive is read as nothing, and splits.

**The tie's refusal is returned at once** (F, replacing item 5's held refusal). A tie is read only where the pair shares one vertex and no edge near (`tied_apart` reads it under `vertex_alone`). Every arm after the pieces needs a shared edge near: the one-shared-vertex planes, the cusp, the notch and the seam. So no cell holds both a deep tie and another arm that could part it. Item 5's held refusal was plumbing for a case that cannot occur, and both delta reviews read it so.
- `first_order` returns the tie's `TangentContact` from `pairs_read` at once. The invariant is stated at the site and held by a `debug_assert!` that the vertex is alone.
- `notch_apart` is a `bool` again: a notch shares one edge, so no tie is read on its path.
- **At the end**, `second_order_edge` already tries each face as the separator: one face's `Within` parts the pair after the other's refusal, and `EndRead::Deep` maps to `EndExit::Tangent` in the one match, so the unreachable arm is gone.

**The rate is enclosed along the contact**, never over the cell's box, on every chart kind (item 1). On each piece of the zero side, `sine_along` reads a mean-value form anchored at the piece's middle point:
- the form is g(t_m) + g′(T)·(T − t_m), with g = ∇ψ·Φ_w read at that point;
- the offset T − t_m is enclosed over the piece as `[t₀, t₁] − [t_m, t_m]`, rounded outward (`contact_depth`'s doc now says so, D);
- its slope along the side, Hψ[Φ_t, Φ_w] + ∇ψ·Φ_wt, is enclosed over the piece.

On a spline chart `rect_jet` reads no flat box. So `Presented::jet_on` reads a point or a side over the box widened on each flat axis by `few_ulps` of its magnitude into the rectangle (`hair`). That box holds the point, and its enclosure narrows with the point or piece. `few_ulps`' doc now separates the two uses (E): a slack is an ε concession, while `hair`'s widening holds the point and concedes nothing. Before, a flat box on a `Surface::Nurbs` chart read the whole rectangle's jet, so the point read and the slope both read the cell's box: R1's trough refused at h = 2e-2, 2e-3 and 2e-4 where its true rate is 0.

A piece not yet within is halved, up to `CONTACT_PIECES` (4096) over one cell. It can only narrow, never certify: running out reads "split". Set to 1, three rows move, each a `Within` control turned `Split` (D, both delta reviews, the same three on `39f4dd1b99`):
- `a_posed_torus_on_its_top_circle_is_read_along_the_contact`;
- `tied_rows::a_plane_leaving_a_seam_ruling_is_parted_by_the_cylinders_carrier`;
- `tied_rows::a_side_along_a_seam_and_a_crease_is_not_read_at_second_order`.

The constant's doc names them. The end bodies spend at most 512 pieces, about 98 on average. A spline piece's enclosure now narrows with it, so a spline cell no longer spends them on an anchor that does not narrow.

**Class sweep of `jet_on`** (every reader of a flat box on a chart):
- `sine_along`'s anchor (the piece's middle point) and slope (the piece): both now at the point and the piece.
- `corner_rate` (the corner point): at the point.
- `rates_on`'s centred form (main's): its middle-point anchor at the point. Its sub-box read is unchanged, since a sub-box has extent.
- **`corner_depth`'s point** (A): it was built as a `Presented` with `x: (x, x)`, `y: (y, y)`, so its own jets widened both ways and, at a corner on the knot domain's edge, left the domain. `rect_jet` then read the whole space, and a valid spline corner refused `Refuse(∞)` (P1's bowl at the chart's corners). The point is now presented over `hair((x, x), p.x) × hair((y, y), p.y)`: the point's box widened into the cell, inside the domain, whose corner on `(s, t)` is the contact's own. The cause is fixed; no box is clamped. That was the only degenerate `Presented`: every other one is built from a cell, a piece or a reach, which have extent, so `hair`'s both-ways branch is now reached only by a flat cell.
- `Presented::jet()` (the whole rectangle, cached): unchanged, since the rectangle is what it reads.
- `along_twice_on` (the curvature over a cell) reads `Surface::jet` at intervals, not `rect_jet`. It does not widen to the rectangle, but on a spline it can enclose the whole line: on the twist sheet the one-sign control `[0, 0.4]` splits at every cell, though it no longer refuses at once. That is a completeness gap, filed P3: `work/embed/a-spline-cells-curvature-is-read-by-the-interval-jet-and-splits.md`.
- `shared_normal` reads `Surface::jet` at a point and widens nothing.

**What goes:**
- the run at second order: `second_order_edge`, `end_parted` and the pencil take no extent;
- the tie's arm, its `level` reading and the sagitta at the arm;
- the cusp's ball reach;
- the opening's length guard (item 6). `opening` multiplied a rate by the rectangle's reach and decided it at the band. It now reads no length: opposite sides open, and same sides open where the excess is one strict sign (`opening(&x, &y, toward) -> bool`, what its one caller reads).
  - The case needs no length because the steeper side bridges it. PR 8191's reviews ran 92k random pairs without the guard and certified no crossing.
  - `a_crossing_bridged_by_the_steeper_side_is_not_read_apart` is the witness. The long-reach row `a_face_leaning_along_the_ray_over_a_long_reach_is_read_by_its_bridge` now asserts both of its faces read.
- the test-only lever readings (item 11): `parts`, `extent_of` and `Psi::lipschitz`, with the rows that read only them. Tier 3's `Facts::edge_runs`/`vertex_runs`, which had no production reader, go with them.
  - With the runs gone, `wedge_reach`'s `self_intersection_spans` machinery (`RimPieces`, `spanned`, `rim_fuzz`) has no input. It is removed, with its roster entry and its audit row.

## Where (`crates/topo/src/injective.rs`)

Every depth is decided by `crate::order_two::depth_within` (`crates/topo/src/order_two.rs`), now main's verbatim: a speed that is not positive reads no depth (item 11), so the stack's merge of main is clean there.

One spelling each (item 11, E):
- `one_sign(site, x)` is "this enclosure is one strict sign", in this module. It is used by `curves_off`, `least_curvature`, the pencil and the cusp, and now also by `opening`, `lens_parts`' `past·n` test, `departing`, `turn_read`, `graph_slope` and the corner's opposite test. No site spells `definite_as(…, Margin::sign_of(…), Band::enclosure_sign())` in full any more.
- `beside(kappa, rate, band, toward)` replaces `within_beside` and `radius_of`. It decides the sign once (certified, one sign, the parting's side where `toward` names one), then the depth, and returns which failed and the radius (`Refused`). The tie and the lens pass their side and no longer decide it first. `contact_depth` decides the cell's sign once (`least_curvature`) and reads each piece's depth alone.
- `positive(x)` is a certified, strictly positive speed or norm (`sine_along`, `corner_within`, `shared_normal`).

The readings:
- **An edge's end, and a seam**: `departure` → `second_order_edge` → `end_parted` → `contact_depth`.
  1. The point is read first: `sine_along` at the side's middle point. A `None` splits; a point `beside` refuses returns its `Refused`.
  2. The cell's sign is decided once, `least_curvature` over the rectangle. Not one sign splits: a zero that is a curve across the rectangle now always splits (R1 n3).
  3. Then each piece's depth is read against that least curvature.
  - `seam_parted` reads through the same path and certifies on `Within`.
- **A corner point at the end's vertex**: `corner_depth` (item 2).
  1. `corner_rate`: G at the corner point, bounded with no root by |g_a| + |g_b|, read over the point's own hair box.
  2. `cornered` at the point; `corner_within` reads the depth G²/(2L) as a sine against a curvature over the same |∇ψ|·S.
  3. A point not within refuses `TangentContact` at once; a speed not read positive there reads nothing and splits. Otherwise the cell's L and S are read over the rectangle: `Within`, or `Split`.
  - G is fixed at the corner, and L and S over any cell holding the point enclose their values there. So the point's depth is a lower bound for every such cell, and a smaller cell cannot resolve what the point refuses. R2's probe split 45 times to 2 mm·2⁻⁴⁴; it now refuses at the first cell.
- **A tied vertex**: `tied_apart` → `tied_parted`. The opening is read for its sign. The rate is the two tied sides' slopes' difference over the ray at the vertex. The bends' difference goes through `beside` with the parting's side: one sign toward tier 3's parting (`AgainstTheParting` where decided the other way), then the depth. The refusal leaves through `pairs_read` as `Depth::Refuse`, never through an out-parameter.
- **The lens**: `lens_bends` (`beside` with the face's side). The pencil at a lens node reads its relative curvature for its sign alone: its residual holds the crossing within ε, and κ sets only the ball.
- **The cusp**: `cusp` reads each face's normal at the middle point of the side or curve that face presents on the shared edge.
- **The refusal**: `EngineRefusal::TangentContact` (`crates/topo/src/clearance.rs`) with `failed: TangentReading`. `TangentReading::clause` is the one wording, read by `say()` and by the shell op's cavity sentence (`crates/topo/src/shell.rs`):
  - `Unread`: "their relative curvature across it has no certified enclosure, so no sign was read there";
  - `NotOneSign`: "their relative curvature across it is not one sign, so its radius there is unbounded";
  - `AgainstTheParting`: "their relative curvature across it bends against the way they part, its radius there {r} m";
  - `Deep`: "they could cross beside it deeper than ε, their relative curvature's radius there {r} m".

**Metres.** g ÷ (|∇ψ|·|Φ_w|) is a sine and κ ÷ (|∇ψ|·|Φ_w|²) is per metre, so the chart's speed across the contact converts both. `the_depth_is_in_metres_whatever_the_gradient` pins |∇ψ| divided out (`g1`).

**Docs made true** (item 10):
- the module doc's second-order paragraph;
- `curving`'s "What its sign proves" (no first-order term is conceded);
- `lean`'s raw-cosine paragraph (no K·zero/arm);
- the `Implicit` doc (no `lipschitz`);
- `SELF_INTERSECTION_DEPARTURE`'s doc (the value where no side is shared; the sine at `DEPARTURE_SIDE`);
- `opening` and `tied_parted` ("No length gates the case");
- the three "never over the cell's box" sentences, now true on spline charts;
- `docs/predicate-dimension-audit.md`'s opening and second-order rows.

## Rows

**Added** (`injective::contact_depth_rows` unless named):
- `on_a_spline_chart_the_contacts_point_is_read_at_the_point`: R1's trough `(u, v) ↦ (u, v, v²/2)` against z = 0. At six h from 2e-2 to 2e-7 the point's sine holds 0 and is narrower than 1e-12. The cell never refuses. `end_parted` agrees with `contact_depth`, and the cell is `Within` at 2e-6.
- `a_curvature_changing_sign_along_the_contact_is_never_within`: R1's twist `z = (u − ½)·v²`. No cell holding u = ½ is `Within`. The one-sign control `[0, 0.4]` no longer refuses at once; it splits, for the filed reason above.
- `the_sine_along_a_piece_encloses_the_true_rate_over_it`: R1's torus under a plane tilted β. The enclosure holds `∓sin β·cos u` over every piece. A `None` claims nothing, so it is allowed only on pieces wider than 0.1.
- `the_sine_along_a_spline_side_encloses_its_rate_over_each_piece`: a spline side with g″ ≠ 0, `(u − ½)²`. Each piece's enclosure holds the true rate, and its width is at most 2w² + 1e-15.
- `a_corner_leaving_its_separator_at_a_rate_is_read_by_its_depth` (`tied_rows`, restated): at β = 1e-2 it refuses `TangentContact` with a finite radius at the first cell and at every one of 45 halvings. At β = 0 it is `Within`.
- `margin_reach_rows::a_fold_certifies_by_its_side_at_any_opening` and `a_flat_strip_inside_the_band_of_its_plate_is_certified_on_its_side`: ported onto the production reading with the extent asserts gone.
- `an_end_splits_only_where_a_smaller_cell_may_read_it`: now asserts the end's `Deep` exit, stuck and not.
- `a_spline_corner_on_its_charts_own_corner_is_read_inside_the_chart` (A, P1's probe): a bowl `z = (Δu² + Δv²)/2` exactly tangent to `z = 0`, with the contact at the chart's corners (0, 0) and (1, 1) and, as the control, inside at (½, ½). At cells from 0.2 to 2e-4 it never refuses, and it is `Within` at 2e-4.
- `tied_rows::a_corner_leaving_its_separator_at_a_rate_is_read_by_its_depth` gains B's case: at the β whose depth at the point is half the band's zero (2.24e-5 rad at default ε), the unit cell splits, a smaller one reads `Within`, and none refuses. Every failure there now asserts `Deep`.
- `a_contacts_refusal_names_the_reading_that_failed` (C): `beside` over an uncertified curvature, one straddling zero, one against the parting and one too deep, each refused with its own `TangentReading`. The refusal's sentence carries that reading's words and no other's.
- `shell::tests::a_tangent_contacts_cavity_sentence_says_which_reading_failed` (C): the cavity sentence for each reading; only `Deep` names ε.
- The depth rows' refusals now assert `TangentReading::Deep` (`a_contact_leaving_at_an_angle_refuses_at_its_point` and its twin).

**Sign-blind docs and crossing twins** (item 4). Each row now says it pins a depth the sign-blind reading concedes, and holds its twin with the rate's sign flipped, which crosses and refuses the same:
- `a_contact_leaving_at_an_angle_refuses_at_its_point` (−α);
- `tied_rows::a_tie_leaving_at_an_angle_is_read_by_the_depth_it_concedes` (−α);
- `crease_rows::a_creases_curve_is_read_by_its_bend_and_its_depth` (−tilt).

**Restated or renamed**:
- `an_end_is_read_at_second_order_with_no_run` is now `an_end_is_read_by_one_carrier_where_the_other_face_is_unpresented`.
- `a_face_leaning_along_the_ray_over_a_long_reach_is_not_read` is now `..._is_read_by_its_bridge`.
- `a_crossing_on_a_chart_skewed_along_the_ray_is_not_read_apart` now asserts its off-square control reads.
- `a_line_corner_cell_reaching_the_line_from_outside_is_read_on_the_line` loses its "no arm" assert.
- The pole row keeps its pole, two-sides and other-side asserts.
- The dead `_arm` parameters, the "at arm {arm}" loops and `let arm = 1.0` are gone from `crease_rows`, `lens_reading_rows` and `presentation_rows`.

**Removed with what they read** (item 11):
- `the_opening_is_read_for_its_sign_alone`;
- `a_zero_arm_and_an_uncertified_arm_decide_nothing`;
- `a_departure_is_levered_at_its_arm_never_at_its_rectangle`;
- `a_departures_rate_is_read_as_a_sine_whatever_the_charts_speed`;
- the extent's rows: `the_extent_is_the_narrower_faces_run_…`, `the_extent_does_not_count_a_strips_run_along_its_edge`, `an_eared_strip_in_band_reads_its_ears_run`, `a_graphs_sum_is_scaled_by_its_gradients_range`, `the_pairs_sines_are_summed_and_each_side_is_its_enclosures_sign` and `a_curling_sliver_inside_the_band_of_its_plate_refuses`;
- the rim-span rows: `a_face_spans_its_rim_by_an_odd_crossing_of_its_axis_half_plane`, `every_half_plane_on_the_line_counts_one_parity` and `a_crossing_no_enclosure_decides_is_no_count`.

The open rows that cited any of them carry a dated note: the honeone wedge-reach row and the embed levers row.

**Sweep, `a_brick_on_a_tangent_cylinder_holds_a_tie_and_a_horn`** (item 10):
- **Faces found by geometry**: the wall y = 0 above the floor; the cylinder face holding the origin and reaching (1, 1); the planes on z = 0; the origin vertex.
- **What is asked:** in every pose the whole body refuses `Uncertified` `departure` at the origin, on a floor plane against a face that is neither of the tie's. The tie pair asked alone, as built, is `Embedded`. The doc says exactly that.
- **The pinned red cites its open row**: `work/embedcorner/a-horn-on-a-curved-faces-chart-is-read-by-no-corner.md`.
- **Under the tie's bend-sign mutant (`s1`) the row goes red**: as built, the whole body refuses `TangentContact` on (2v3, 5v1) at vertex 12v1, radius 1.0. So the row sees the tie reading.

## Must refuse, on the live path (item 9)

None builds. Filed: `work/embed/the-contact-depth-has-no-must-refuse-body-on-the-live-path.md` (P3), which now carries the tie's bound with its lines.

**The end.** An `End` needs α × reach under the band, so a depth past ε needs κ·reach² < band²/(2ε). Tier 3 classes it a `Crease` first.

**The tie.** What bounds a tie's slope before this reading is tier 3's:
- **The keep.** `tied` (`crates/topo/src/tied_vertex.rs:106-114`, site `tied_vertex_ray`) keeps a tie wherever the sine between the edges, levered at the shorter extent, is not decided past the band.
- **The parting.** `read_tie` (`:350-355`, `tied_vertex_parting`) reads the parting only as a sagitta at that lever, decided positive.
- **So** a kept tie may reach a depth of Kε/4 = 2.5ε, which this reading refuses. That needs an angle of about 1e-8 against a radius of about 5e7 m at a 1 m arm: no fixture body holds it.
- **R1's attempt** (`review_a_tie_whose_rim_is_pushed_through_the_wall`, on `embed/contact-depth-review-a95759`) found that the boolean's own band refuses the pushed tie first.

**The scale of the tie's bound** (G). Kε/4 does not depend on scale, and the case is physical. At a 1 mm arm it is an angle of about 1e-5 against a relative radius of about 50 m, for example two tangent arcs of 10 mm and 10.002 mm meeting at a tied vertex 1e-5 off tangent. The filing now says so. No such body was attempted in this pass: the timebox went to the gates. The filing names the candidate.

**No held refusal** (F). The tie's refusal is returned at once, and the invariant is stated at the site. At the end, the separator swap is the only other arm, pinned by `an_end_is_read_by_one_carrier_where_the_other_face_is_unpresented`.

## Mutants

Each BUILT at opt-level 1, the tree diffed clean after each.

**This pass's mutants**, on `673e1aea57`, each on its own row modules, widening to the five reading modules only where green there. Runner `~/.local/share/cad-work/no-run-gate/mut4/run.sh`, summary in `mut4/summary.txt`. The base is green, narrow and wide.
- **A: the corner's point widened both ways again** (`a1`: `x: (x, x)`, `y: (y, y)`) → `contact_depth_rows::a_spline_corner_on_its_charts_own_corner_is_read_inside_the_chart`.
- **B: the corner's at-once refusal read off the cell, not the point** (`kc`: `cornered` and `corner_within` on `p`) → `tied_rows::a_corner_leaving_its_separator_at_a_rate_is_read_by_its_depth`, at the half-band assertion. The unit cell refuses `NotOneSign` and the next `Deep` (2.6e-5 rad, whose point is within).
- **C: every failure named `Deep`** (`c2`) → `contact_depth_rows::a_contacts_refusal_names_the_reading_that_failed`. The shell's sentence row builds its refusal by hand, so `c2` does not reach it. It pins the wording.

**The first fix pass's mutants**, on `30144eacb6`. Base, m1, j1, k2, e1 and q1 ran with the five reading modules (`mut3/run.sh`), the rest with each mutant's own modules (`mut3/run2.sh`). The first base is green: 754 rows in the default profile.

- **The depth dropped** (`m1`: the sign alone parts) → 14 rows:
  - the end's: `contact_depth_rows::a_contact_leaving_at_an_angle_refuses_at_its_point` and `the_depth_reads_the_least_curvature_over_the_cell`;
  - the crease's: `a_creases_curve_is_read_by_its_bend_and_its_depth`, `a_curve_leaving_off_the_ray_is_not_read_apart` and `same_side_leans_are_read_by_their_order_and_the_curve_by_its_depth`;
  - the lens's: `a_lens_end_is_read_by_its_bend_and_its_depth`, `a_lens_leaving_off_the_face_is_not_parted` and `a_plane_lens_is_read_by_its_bend_and_its_depth`;
  - the tie's and the corner's: `a_corner_leaving_its_separator_at_a_rate_is_read_by_its_depth`, `a_creased_pair_crossing_back_over_the_carrier_is_not_read_at_second_order`, `a_side_leaving_off_the_ray_is_not_read_apart`, `a_side_through_the_vertex_leaving_off_the_ray_is_not_read_apart`, `a_tie_leaving_at_an_angle_is_read_by_the_depth_it_concedes` and `a_tie_through_the_vertex_is_read_by_the_depth_it_concedes`.
- **Item 1: the rectangle's jet restored on spline charts** (`j1`) → `on_a_spline_chart_the_contacts_point_is_read_at_the_point`, `a_curvature_changing_sign_along_the_contact_is_never_within` and `the_sine_along_a_spline_side_encloses_its_rate_over_each_piece`.
- **Item 2: the corner's point read removed** (`k2`) → `tied_rows::a_corner_leaving_its_separator_at_a_rate_is_read_by_its_depth`.
- **Item 5: the early return restored** (`e1`): it survived, equivalent on every cell. F removed what it mutated, and the tie's refusal now returns at once.
- **Item 7: the slope read at the piece's middle** (`q1`) → `the_sine_along_a_piece_encloses_the_true_rate_over_it` (R1's torus) and `the_sine_along_a_spline_side_encloses_its_rate_over_each_piece` (the spline with g″ ≠ 0).
  - R1's trough row, `on_a_spline_chart_the_contacts_point_is_read_at_the_point`, stays green under `q1`: the trough's sine is constant along its side, so a middle-point slope is exact there. The g″ ≠ 0 row is the one that pins it.
- **The rate read over the cell's box** (`m2`) → `a_posed_torus_on_its_top_circle_is_read_along_the_contact`.
- **The curvature's sign read at one point** (`m3`) → `a_curvature_changing_sign_along_the_contact_is_never_within`, `a_curvature_changing_sign_over_the_cell_splits` and `the_depth_reads_the_least_curvature_over_the_cell`.
- **The least curvature replaced by the middle's** (`m4`) → `the_depth_reads_the_least_curvature_over_the_cell`.
- **The contact's point not read first**, end and tie (`m6`) → 8 rows: `a_contact_leaving_at_an_angle_refuses_at_its_point`, `a_creases_curve_is_read_by_its_bend_and_its_depth`, `same_side_leans_are_read_by_their_order_and_the_curve_by_its_depth`, `margin_reach_rows::the_class_decides_which_separators_run`, `presentation_rows::an_end_beside_a_pinched_vertex_refuses_at_its_point`, `a_creased_pair_crossing_back_over_the_carrier_is_not_read_at_second_order` and both tie depth rows. The refusal is asserted at the root cell.
- **The tie's bend read against the parting** (`s1`) → 22 crease and tie rows, among them `a_bend_is_read_by_its_true_sign_at_any_radius`, `the_fold_reads_an_excess_by_its_side_of_the_fold` and both tie depth rows. Against the sweep's brick row it is red as well (Rows).
- **The opening's sign dropped** (`o1`) → 13 rows, among them `a_crossing_bridged_by_the_steeper_side_is_not_read_apart`, `an_oblique_crease_that_crosses_is_not_read_apart` and `two_faces_on_one_side_of_the_plane_are_not_read_apart`.
- **`CONTACT_PIECES` at 1** (`p1`) → `a_posed_torus_on_its_top_circle_is_read_along_the_contact` (`Split` where `Within`), a narrowing, on `contact_depth_rows` alone. Both delta reviews ran it over `tied_rows` too, and two seam rows move there (D); the constant's doc names all three.
- **The cusp never fires** (`c1`) → `a_curved_corner_folded_on_itself_is_a_cusp` and `a_rim_folded_on_itself_is_a_cusp_and_across_it_certifies`.
- **|∇ψ| not divided out** (`g1`) → `the_depth_is_in_metres_whatever_the_gradient`.
- **The pencil's curvature read 1e-12 too low** (`l1`) → `lens_pencil_rows::the_lens_is_read_with_no_length_at_any_angle_and_radius`.

**Survivors, stated:**
- The radius from the enclosure's largest magnitude, not its least (R1 n4, R2 N1): a point's curvature enclosure is a rounding wide, so the two radii agree to rows' precision. Unpinned, not owed.
- The pencil's curvature read 1e12 too high: it shrinks only the routing ball, below tolerance.
- `sine_along`'s and `corner_within`'s speed guards, now one `positive`: a speed enclosure that is not positive reads nothing and splits. No row presents one.

## What moved

**Identity against main.** Four readings change:
- `jet_on` on a spline now reads the point;
- the corner refuses where it split;
- the tie's refusal returns at once (F), as it did before item 5;
- the opening drops a guard that only narrowed.

The first and the last can certify more. The first narrows an enclosure that held the point already; the last drops a gate the steeper side's bridge covers. On the head nothing that certified refuses: the topo crate is green at all three ε, sweep's embedding modules read the same two main reds as before, and the tour is unchanged (Gates).

**The crescent tip: a recorded tie, closed** (H). On `bc146ba005` a records-free re-read of the 24 unions the rows pin `Built` read 16 `Crosses` and 8 `Budget(Pairs)`. I re-banded the row P0 on that. The trace lane (`notes/crescent-tip-trace.md` on `embed/w3-briefs`) showed the premise fails:
- the two edges at the tip are a confirmed `EdgeEdge` contact record, handed on by tier 3, backed in the census and confirmed at the gate's tier (`Tier3Prime`);
- that is the representation `[topology.tiers]` tier 3′ chose for a touch through distinct entities;
- a records-free re-read reads every recorded tie as a meeting, by construction, which is all the `Crosses` were. Main reads the same unions `Budget(Pairs)` at the hole's shallow wedge.

The row is closed as not a defect, with the record, the census and the gate's tier. Its two rows are witnesses for EMBEDGATE's gate (PR 8650).

**The no-depth row** (`the-certificate-proves-no-depth-for-the-conceded-crossing-between-an-ends-stations.md`) is closed. The depth is proved at the end, the corner, the tie and the lens. What remains open of it is the must-refuse body, which has its own row.

**Cost** (item 3; gate profile, alone, `--profile ci`):
- **`the_lens_is_read_with_no_length_at_any_angle_and_radius`**: 1.19 to 1.76 s here, 0.746 s on hosted run 49257114076. The cost is two lens bodies built and their whole bodies asked, which is what the pencil's curvature read too low (`l1`) turns red.
- **`a_brick_on_a_tangent_cylinder_holds_a_tie_and_a_horn::the_tie_pair_is_parted_and_the_body_refuses_at_its_horn`**: 3.43 to 4.24 s here, 2.19 s hosted. The cost is four whole-body walks, each to its refusal at the horn, which is what the row pins. It is over the 1 s ceiling.
- Both go in the slow set in `.config/nextest.toml`, with their cost and reason. The stale name `…the_curvature_is_read_from_below_at_any_angle_and_radius` is replaced by the lens row's.

## Gates

Local, gate env (opt-level 1, `--profile ci`, `CARGO_TARGET_DIR` outside the checkout); logs in `~/.local/share/cad-work/no-run-gate/fz3/`. On `0a2f8583ae` unless named. The head, `1b22872a13`, adds only the census pin (below).
- `cargo fmt --all --check` (and `benches`): green.
- `python3 scripts/work.py lint`: ok.
- `GATE_BASE=72682e4ba2 scripts/run-gates.sh`: green.
- `python3 scripts/payload-rung-sweep.py --check`: red on `StrangerPart` alone, inherited. This pass's new `TangentReading` was a new rung. It is carried where `EngineRefusal` is: `editor_core::clearance`, `pncad::analysis`, and the façade's matchability row `a_clearance_reports_payloads_are_nameable_from_the_facade`.
- `cargo clippy --workspace --exclude viewer --all-targets --all-features -- -D warnings`: green. It was red once, on the bowl row's tuple type, now named.
- Default ε (1e-9), `cargo nextest run --profile ci -p topo -p geom-brep -p sweep -p geom-core`: 12434/12434.
- `CAD_TOLERANCE_EPS=1e-6` and `1e-12`, `cargo nextest run --profile ci -p topo`: 5090/5090 each. No red, so none to run on the base.
- Sweep's embedding modules with the slow set (`--ignore-default-filter`, the `F1` filter of `pop.sh`, both two-cones rows included): 297/299. The same two main reds, `an_hourglass_touches_at_the_apex_alone` and `the_body_two_tipped_cones_share_is_refused_within_a_few_splits`.
- The tour (`demos/tour`, `cargo nextest run --profile ci`): 101/101 at default ε; 100/101 at 1e-12. The one red, `impeller::tests::the_impellers_product_is_the_hand_written_rings_bit_for_bit`, is the bit-for-bit pin PR 9110 records red at 1e-12, as before.
- `check-slow-set-names.py --members … --elsewhere viewer`: no entry matches nothing. Its only errors are the 10 inherited `near_run_bodies` "listed twice" entries.
- Fast-set bars (`check-fast-set-times.py --new-since 72682e4ba2`, then the `default eps` run and its re-time): the script refuses this box, not a test. The speed reference reads 0.116 s against the nominal 0.2 s, a runner factor of 0.58, under its FASTEST of 0.75.
  - Read by hand: the nine rows it re-timed alone are all inherited (near-run's `no_lever` rows, the turned notch, the fin crown, the closed spine).
  - None of this unit's rows reached a bar's screen in the parallel pass, the new rows included. The lens and brick rows are in the slow set.
- Endpoint census (`--profile ci --run-ignored all --ignore-default-filter -p geom-core -E 'test(/certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned/)'`): it moved to injective.rs 370/145. `beside` reads the least magnitude behind its own `is_certified()`; the pin and note are in `1b22872a13`, re-run green there (`fz3/census2.log`).
- The doc gate (`bash scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit`): green.
- The five reading modules: 757 rows by `cargo nextest list -p topo --lib -E 'test(/^(injective|clearance|order_two|shell|near_run_bodies)::/)'` (default profile, which holds nothing back). That is the earlier head's 754 plus this pass's three. The reviewers' 720–721 is a narrower listing; I could not reproduce it.

**Inherited, not this unit's:**
- `payload-rung-sweep --check` red on near-run's `StrangerPart`;
- the `near_run_bodies` "listed twice" slow-set entries, already on the base;
- the near-run, fin-crown, closed-spine and notch timings.

## Filed

- `work/embed/the-contact-depth-is-blind-to-the-rates-sign.md` (P3, new);
- `work/embed/a-spline-cells-curvature-is-read-by-the-interval-jet-and-splits.md` (P3, new);
- `work/embed/a-sound-crescent-tip-body-carries-two-coincident-unshared-edges.md`: re-measured, then closed as not a defect, a recorded tie (H), band back to P3;
- `work/embed/a-spanning-faces-run-is-raised-by-the-question-and-not-kept-by-tier-3.md`: closed as moot, since the question reads no run (G);
- `work/embed/tier-3-computes-face-runs-no-production-code-reads.md` (P4, new, G): tier 3 still computes every face's edge and fan runs for no production reader. `keep_fan_runs`' doc is made true here. The removal touches the public `edge_run`/`vertex_run` and two test meters, so it is filed, not done;
- `work/embed/the-contact-depth-has-no-must-refuse-body-on-the-live-path.md` (P3): the tie's bound, now stated scale-free with its physical case (G), and R1's attempt;
- `work/embed/the-certificate-proves-no-depth-for-the-conceded-crossing-between-an-ends-stations.md`: closed;
- `work/embed/the-contact-depth-reads-no-edge-error-so-decision-4-has-no-sum-to-pin.md`: unchanged;
- dated notes on `work/embedcorner/a-crease-whose-face-leaves-its-tied-side-off-square-to-the-ray-is-read-by-no-bound.md` (the narrowing dropped), `work/honeone/the-wedge-reach-counts-a-faces-run-along-its-edge.md` and `work/embed/the-embedding-question-levers-beside-a-shared-cell-at-how-far-the-narrower-face-runs.md` (rows removed).

## Spec deviations, against the brief

- **The depth is blind to the rate's sign**, as the clause is. Valid bodies leaving toward their curvature refuse like their crossing twins. Filed P3.
- **A zero that is a curve across the rectangle always splits** in `contact_depth`: its curvature is read once over the cell, and anything but one sign splits.
- **The corner's point is read first and refuses**, as the end's does. The earlier deviation ("a smaller cell narrows L and S") is withdrawn: G is fixed at the point, and L and S converge to their point values.
- **The cusp reads two points, not one** (item 8). `shared_normal` reads each face at the middle of the side or curve it presents. No shared parameter maps one edge point into both charts, since a side's middle and a curve's middle are each face's own. So on two curved faces whose cells cover different stretches, the sum is off zero by the normals' turn between the two points, and a true cusp may not fire. It certifies nothing either way. The cusp doc says so ("Two points, not one"), and the earlier sentence that both are read at one point is withdrawn. No curved-curved cusp row is added.
- **The pencil reads no depth at the lens node.**
- **A seam's deep contact splits rather than refusing at once.**
- **Decision 4 read as a sum is not constructible**, filed.
- **No must-refuse body on the live path**, filed.
- **Item 5's held refusal is withdrawn** (F): the tie's refusal returns at once, since no later arm can run where a tie is read.

## Commits (on `39f4dd1b99`)

The first fix pass:
- `f439b9c9db`: the fix pass's code: items 1, 2, 5, 6, 7 and 11, the sign-blind twins and filing, and the removed lever readings and run fields.
- `4dbff68415`: the line-corner row and the speed row restated; the removed rows noted on their filings.
- `bc146ba005`: the lens row's slow-set cost; the spline-curvature filing.
- `43f36ae524`: the brick row's faces by geometry and its slow-set cost; the crescent tip re-measured.
- `b900ec9572`: rustfmt.
- `f9289021b4`: `hair` by `few_ulps`; the sine row's slack listed as a test oracle.
- `b54d253518`: `EndExit::Tangent`.
- `0fca9c62c4`: the endpoint census at 368/143.
- `30144eacb6`: `Facts::of`'s and `run_from_edge`'s docs.
- `1a793f283f`: `CONTACT_PIECES`'s doc (the delta reviews' head).

The last pass (A–H):
- `f4bca5b175`: A, D's docs and F.
- `0422eb21fc`: G and H.
- `673e1aea57`: C, E and B.
- `7e470442ea`: C, `TangentReading` carried by the façade.
- `0a2f8583ae`: A's row type, for clippy.
- `1b22872a13`: the census at 370/145. This is the head.


---
_Generated by [Claude Code](https://claude.ai/code)_
