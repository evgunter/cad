# The cut: re-posing units, in order

Each unit is one reader family: one mechanism, one re-posing, and the
sites that share it. A unit's rows are the `sites.tsv` rows whose `unit`
column names it; counts are site occurrences (`sites` column) on rows
not of disposition `-`. Effort follows `work/README.md` (`E` / `M` / `H`).
"Newly refuses" lists every class of valid body that could refuse under
the unit, as far as reading shows. Ev's standing condition (PR 7140) is
that each such class is reported before the unit lands. "Moves" names
the decisions a unit changes, by reading only; nothing was measured.

Every unit follows the same rule on its gates.

- `scripts/gates/bare-rounding-sites.tsv` falls by the unit's counted
  sites, in the same change, and a row whose file empties is dropped.
- Sites the gate cannot see (`method.md`) fall too, and the unit says so
  in its PR body.
- A `running` door goes in the unit that removes its last production
  caller.

## Order, in one line each

| # | unit | sites | effort | gated on |
|---|---|---|---|---|
| U0 | gates, dead code, docs | 12 | E | nothing |
| U1 | pads that delete | 60 | M | nothing |
| U2 | spline control drift (`Tracked`) | 49 | M | nothing |
| U9 | span projection noise (census, validate, `one_line`) | 17 | M | PR 8333 lands |
| U4 | line × quadric and rays: the foot as datum | 27 | M | nothing |
| U3a | harmonic noise, product and distance forms | 80 | H | Q5 for its ellipse rows, Q6 for `frame_error` |
| U5 | vanishing sines: a pose decided first | 25 | M | nothing |
| U6 | pair-section gap and ruled cone: distance forms | 45 | H | nothing |
| U11 | poses read at rounding, decided at the band | 13 | M | Q2, Q4 for two rows |
| U12 | mesh certificate rounding | 4 | M | nothing |
| U13 | injective chart slack | 25 | M | nothing |
| U14 | pcurve incidence placement | 20 | M | Q8 for `carrier_net` |
| U16 | mass properties | 10 | M | Q11 for one row |
| U10 | profile arcs | 7 | M | Q3 for one row |
| U3b | torus walk | 35 | H | Q5 |
| U8 | conic running point and carrier resolution | 26 | H | Q10 |
| U7 | apex gap on a needle cone | 9 | M | Q1 |
| U15 | SSI settle noise and frame | 17 | M | Q9, Q12 |
| U17 | rigid motion's rounding | 9 | M | Q7 |
| — | not a unit: `e` rows, probes, and the admission rule | 20 | — | — |

The order puts the units that remove the most charges for the least risk
first:

- **U0–U2 move no verdict past the band's edge.** U0 deletes code that
  nothing in production reads. U1 and U2 delete pads whose formulas are
  already well conditioned; both only raise floors or narrow widenings,
  so no valid body newly refuses.
- **U9 comes before U4** because it retires precision refusals outright.
  U9 waits on PR 8333 only because that PR edits `census.rs`.
- **Then the large families, U3a, U5 and U6**, whose re-posings are
  named and need no ruling.
- **Then the smaller crates' units, U11–U10.**
- **The units gated on a design question come last, U3b–U17.**

## U0. Gates, dead code and docs (E)

Sites (12):
- `running::euclidean` (no caller outside `geom-core`).
- `Rounded::abs` (no production caller found).
- `geom::curves::conic::Height::running_at` (test caller only).
- In `geom_brep::implicit`: `conic_residual_extremes`,
  `circle_residual_extremes`, `conic_arc_residual_range`,
  `harmonic_curvature_bound` and `sample_rounding`. Their only callers
  are `lib.rs`'s re-export and tests:
  `geom-brep/tests/{review_m6_surgery_rider,curved_torus_arc_residual}.rs`
  and `sweep/tests/germ_torus_doors.rs`. Confirm that list before
  deleting.

Re-posing: none, these are deletions.
- Delete the public readers no production code calls, with the tests
  that pin only them.
- Delete `scripts/gates/rounded-bound-reads.{sh,counts}` and the
  bare-rounding gate's reason `door`. A charge behind a door is a charge:
  its rows become `re-pose`.
- Bring `running`'s module docs in line with PR 8299 ("for the meters
  that charge…" goes).
- Close `work/oneround/the-charge-gate-finds-charging-methods-by-their-name-prefix.md`
  (P3, E) as moot once the doors go, or keep it until U2 and U3a land.

Depends on: nothing.

Moves: no production verdict.

Newly refuses: nothing.

## U1. Pads that delete (M)

Sites (60), all disposition `d` or `d|x`, in four groups:

- **`pair_section`:**
  - `ruling`: `RuledCone::discriminant` and `discriminant_slope`, the
    same two for `RuledCylinders`, and `Cell::new`'s `TURN_HAIR`;
  - `cones::against_sphere`;
  - `torus::{SphereTorusPose::decide, sphere_gap}`;
  - `cone_torus::apex_on_torus`;
  - `pair_section::farthest`;
  - in `gap`, the far-centre reading: `Reading::apart`, `gap::nearest`,
    `Reading::swing`, and `gap::read`'s Line branch.
- **`curve_pair` and roots:**
  - `pose::up` and its use `up::<33>` in `level_on`;
  - `window::Window::along_b`, `bent` and `height_fourth`;
  - `circle_roots::harmonic_roots_as`'s angle charge;
  - `implicit::CEILING_PAD` and `circle_sphere_harmonic`'s `lo`/`hi`
    chain;
  - `circle_torus::meridian`.
- **Other `geom-brep` and `geom`:**
  - `props::quad::rotational::end_slack`;
  - `pcurve_cache::patch::Patch::over`;
  - `spline_implicit::{bracket, Bracketed::at}`, and its `cells::near`;
  - `geom::carrier_speed`'s `DEFECT_ROUNDING`.
- **`topo` and `profile`:**
  - `census::Stretch::closest`'s `less`;
  - `solid_contain`'s torus root slack and `reach_margin`;
  - `profile::seg::{end_clear_of_circle, segment_clear_of_circle}`.

Re-posing: none needed. Each formula is already well conditioned (a
product form, a convex blend, a shortcut that falls back to the full
reading), so the charge is a pad and goes.

Hazard: `spline_implicit::bracket` seeds its doubling search with
`φ.max(least)/g`, where `least` is the `f64::EPSILON·|q|` floor.

- Deleting that floor leaves the step at zero wherever `φ = 0` and the
  framed point is at the origin, and no bracket is found.
- Replace the floor with a geometric seed (the tube window's width), not
  with nothing.

Depends on: nothing.
- Owners of the paths: `coneslope` (`cones`), `secttorus` (`torus`),
  `cpair`, `onecopy` and `planar` (`curve_pair`), `germ` (`implicit`),
  `profile`, and `inside` (`solid_contain`).
- Their open rows on these functions are not about these pads.

Moves:
- discriminant and slope signs within rounding of zero;
- `PadShort` (the factor only widened the pad);
- the census's closest-stretch reading at the band's edge.

Newly refuses:
- a cone or cylinder ruling pair whose discriminant is within rounding
  of zero now reads a definite sign, so a tangency may be read as two
  crossings or as none, within rounding of the band;
- `circle_sphere_harmonic`'s extremes at the band's edge (Escalated in
  place of definite);
- no other class seen.

## U2. Spline control drift: retire `Tracked` (M)

Sites (49):
- `topo::spline_trim`: `bezier_cells`, `blend`, `inserted`, `refined`,
  `refined_by_plans`, `Control`, `Patch::{split, quartered, restricted,
  floor}`, `Piece::{bbox, halves, shifted}`, `Node`, `image_pieces` and
  `bezier_pieces`.
- `geom_brep::pcurve_cache::spline_incidence`: `Carry` for `Tracked`,
  the `Cell`/`Cut` defaults, `box_key`, `Cell::{split_at, restricted}`,
  `Fraction::At`, `Net::floor`, `cut_rounding`, `Net::foot` and `inside`.

Re-posing:
- The cuts are convex blends of exact control data with weights shown
  positive, so they are well conditioned and the control drift is a pad.
- `Cut`/`Cell` default to plain `T`; `Carry` already has an impl for it.
- `Patch::floor` and `Net::floor` read `Margin::of(gap)`.
- `Piece::bbox` carries its nodes as the enclosure they are and takes the
  box as their hull. This replaces `Tracked::at_middle`'s bracket
  half-width, which is not rounding: it is an enclosure's width, and it
  must not be deleted with the charges.
- `Piece::halves` re-spells the `f64` de Casteljau step that
  `Rounded::step` holds today. It must match
  `SpanLocate::homogeneous_step`, so that pieces sharing an end stay
  bit-identical.

Deletes (`running`, PR 7652's and PR 8247's doors):
- `Tracked`, all of it;
- `Tracked::net_drift`, `dehomogenized`, `box_drift` and `euclidean`
  (if U0 has not already);
- `Rounded::{outward_ends, ratio, step}`;
- `with_charge` loses its spline callers.

Depends on: nothing in flight.
- `splice`'s `the-spline-chart-cell-walk-is-written-twice` and
  `the-spline-face-floors-read-charge-is-wider-than-its-read` touch the
  same walk. The second is subsumed: the charge goes.
- `charttail`'s `the-spline-chart-arms-read-an-uncharged-f64-cut` asks
  for the opposite, a charge; see "Rows on other slates" below.

Moves:
- `spline_region::read` (`SPLINE_REGION_CARRIER`) and `solid_contain`'s
  trim cells: a cell excluded or in band;
- spline-point incidence (`pcurve_spline_point_incident`): a cell
  excluded or walked.

Newly refuses: none. Floors only rise.
- The one risk is a cell whose exact distance lies within `u·reach`
  above the band's zero on a far chart. It now reads excluded where it
  read in band. That is a verdict inside rounding of the band's edge,
  not a refusal.

## U9. Span projection noise (M)

Sites (17):
- `topo::census::{span_charge, charged_cmp, span_cmp,
  projected_overlap, pierce_span, residual_charge, span_reach}`;
- `topo::validate::{lines_meet, gaps_apart}`;
- `geom_core::one_line`'s `noise` (`on_one_line!`,
  `OnOneLine::{overlap, gap, apart}`).

Re-posing:
- The projection onto the span's line is read from the span's own start,
  parameterised by arc length from there (`c`). That removes
  `span_reach`'s world-origin term `|p₀| + len·|t|`.
- The pierce parameter `r0 / (r0 − r1)` is read only on the definite arm
  of the straddle pose (`a`).
- `one_line`'s overlap then decides plain values (`b|d`).
- `span_charge` reads `rounding_charge(1)` as a per-metre rate, a held
  rounding bound. It goes, and with it the precision refusals
  `SPAN_ORDER_CHARGED`, `EE_OVERLAP_CHARGED` and `SPAN_ROUNDING`.

Depends on: PR 8333 (`oneround/link-departure`), which edits `census.rs`
and `cover.rs`.
- Other owners of `census.rs`: `censusread`, `atrest`, `heldrecords`,
  `onedoor`.
- `censusread`'s
  `the-census-pierce-refuses-a-grazing-edge-within-its-placement-span-of-the-boundary`
  is this unit's pierce row; fold it in.

Moves:
- `pm_census_ef_pierce_lever(_straddle)`;
- the span order and overlap verdicts of `census`;
- `validate`'s lines-meet.

Newly refuses: nothing.
- The precision refusals retire: km spans at ε 1e-12 now read.
- A grazing edge whose lever is within the charge of `Kε` now places a
  crossing instead of refusing.

## U4. Line × quadric and rays: the foot as datum (M)

Sites (27):
- `geom_brep::curve_face::line_quadric`: `Centred::{charged,
  disc_error, disc_bound, roots, slack_at}`, `over_root_slope`,
  `cone_roots_read` and `line_method`;
- `curve_face::pose`: `discriminant`, and the cone depth and graze of
  `line_cone`;
- `curve_pair::pose::{route, line_line, line_conic}`;
- `topo::solid_contain`: `RayHit::pair_as` and the `PlaneCross` slack of
  `ray_crossings`.

Re-posing (`c`):
- The line is read from its foot on the quadric's axis, or from its
  nearest point to the centre. That point is the datum, with the
  direction as the second vector.
- The quadratic's coefficients then carry no `|p₀|` term, and the shift
  charge goes.
- Root slack reads plain roots on the definite arm of the graze pose
  (`a`).
- `curve_pair`'s line router reads from the span start (the two
  world-origin mints `work/onecopy/the-line-router-charges-its-margins-with-world-origin-noise.md`
  schedules).

Deletes:
- `over_root_slope`;
- `Rounded::toward_zero` loses `pose::discriminant`.

Depends on: nothing in flight.
- Owners: `splice` (`line_quadric`, `pose`), `cpair`, `onecopy` and
  `planar` (`curve_pair`), `inside` (`solid_contain`).
- `germ`'s `the-line-wall-arm-reads-its-offset-about-a-wall-origin-far-along-the-axis`
  and `the-line-cone-depth-charge-leaves-the-lead-and-cos2-rounding-uncharged`
  are this unit's re-posing. The second asks for more charge; it is
  re-framed here.
- `inside`'s `line-torus-coefficients-lose-a-shallow-crossing-to-their-formation`
  and `a-rays-root-rounding-reaches-its-order-but-not-its-trim-test-or-the-blocking-arms`
  likewise.

Moves:
- `line_quadric_cone_root_slack`;
- `curve_face_pose_disc`, `_cone_depth` and `_cone_graze`;
- the ordering of a ray's crossings.

Newly refuses:
- A far line whose discriminant is within the old charge of zero, read
  plain, can now land in band (`Discriminant` refusal) where the charged
  reading was definite only by moving toward zero. It may equally read
  definite where it refused. Which one depends on the line's distance
  from the axis.
- A shallow ray whose two crossings now order by bare `t` no longer ties.
  The `Graze` that sent it to another ray goes. Parity has to be checked
  on that class.

## U3a. Harmonic noise: product and distance forms (H)

Sites (80).
- `geom_brep::implicit`: `conic_residual_harmonics`,
  `quadric_harmonics`, `conic_cone_harmonics`, `conic_form_sup`,
  `conic_quadric_residual`, `conic_cone_residual`,
  `conic_axis_distance_floor`, and `circle_sphere_harmonic`'s phase and
  frame.
- `curve_face`:
  - `pose`: `first_harmonic`, `sphere_first`, `harmonic_constant_as`,
    `lane_first_as`, `lane_noise`, `conic_quadric_noise`, `arc`, and the
    `Graze` constructions;
  - `circle_roots`: `FirstHarmonic::{most, noise}` and
    `harmonic_roots_as`;
  - `conic_quadric`: `cone_noise`, `deflated_roots`, `quadric_ladder`,
    `cone_root_slack`, `conic_quadric_method` and `side_past_rounding`.
- Elsewhere in `geom_brep`:
  - `roots::rounded_readings`;
  - `piece::Taylor::over`;
  - `half_angle::{subdivision, noise_reading, TrigPoly::fourth_bound,
    taylor_at}`;
  - `within_band::closed_form_lies`;
  - `pcurve_cache::projected::projected_envelope`.
- `topo::boolean::slit::off_by_a_point`.

Re-posing:
- The residual whose harmonics are read is posed in its distance or
  product form, about a point near the conic, so its coefficients do not
  cancel. Then `rounding_charge(h.terms)/h.per` and its descendants go.
  - On a sphere: `(D − r)(D + r)/2r`, the factored form
    `circle_sphere_harmonic` already reads.
  - On a cylinder: `|⊥d| − r`, about the axis point nearest the conic.
  - On a cone: `max(|⊥d| − σmax, σmin − |⊥d|, 0)` for the axis distance,
    with `σmin = ab|â·n̂|/σmax`.
- The descendants are the noise rung, the extremes' widest bound, the
  root slack's weighted bound, `Taylor::over`'s `room` and `magnitude`,
  and `slit`'s `|residual| − noise`.
- Root slack then divides a plain residual by a slope on the definite
  arm of the graze pose.
- `phase_error`'s division by `|(e_u, e_v)|` is a pose decided first:
  the sphere's centre on the circle's axis, which `curve_face::pose`
  decides.
- `Taylor::over` takes plain jets; its remainder is geometric and stays.

Ellipse rows: an ellipse against a sphere or cylinder has no product form
known (Q5). Those rows wait; the circle and cone rows do not.

Deletes:
- `roots::rounded_readings`;
- `pose::conic_quadric_noise`;
- `running::{widest_bound, weighted_bound, summed_bound}`, once
  `pcurve_cache`'s `summed_bound` call goes in U14;
- `lower_end` and `upper_end`, with U9;
- `with_charge`, with U2 and U5, and only after Q6: `frame_error`
  enters through it.

PR 7145's `half_angle` rewrite and PR 7221's `piece.rs` both go here.

Depends on Q6 for `frame_error`; nothing in flight on this track.
- Owners: `germ` (`implicit`, `circle_roots`, `conic_quadric`), `splice`
  (`pose`, `circle_roots`), `ovoid`, and `pcert` (`projected`).
- Their open rows that this unit settles or re-frames:
  - `germ`: `circle-cylinder-square-arm-root-slack-charges-the-whole-term-bound`,
    `conic-doors-walk-their-taylor-terms-through-the-harmonics-noise`,
    `conic-quadric-first-harmonic-arm-refuses-crossings-the-ladder-places`,
    `circle-root-walks-decide-sides-on-the-bare-residual`;
  - `splice`: `a-coaxial-harmonics-constant-reading-widens-by-the-extremes-bound-by-hand`;
  - `cpair`: `curve-pair-harmonic-with-both-extremes-in-band-refuses-tangency`.
- `oneround/a-graze-carries-its-form-and-noise-as-two-fields` (P2, E)
  goes with it.

Moves:
- `curve_face_pose_noise`, `_extreme`, `_coaxial` and `_cone_graze`;
- `conic_quadric_first_root_slack`;
- the `Unsettled::Meter` refusals of the `circle_torus`, `ellipse_torus`
  and `conic_quadric` subdivisions;
- `RIDER_ON_CURVED`;
- `pcurve_projected_lever`.

Newly refuses: the readers' reading, confirmed by mine, is that the noise
only refuses. Three classes refuse today and would read after the
re-posing:
- a circle stored far on a sphere or cylinder (`Meter{Noise}`);
- a near-apex section ellipse that reads floor 0;
- a far-centred conic pcurve.

Against that:
- An extreme within the old noise of the band's edge, read plain, may now
  land in band: an `Escalated` where it read definite. That is the class
  to report, conics grazing a quadric at `K·ε` plus the former noise.
- `off_by_a_point` loses its proof of "off", so a rider that read off by
  a point may now refuse `RIDER_ON_CURVED`. Its noise also carried `A₂`,
  which is geometric and must be kept on cones and walls.

## U5. Vanishing sines: a pose decided first (M)

Sites (25):
- `topo::vertex_section::{read_sections, section_sine, Offset, skew}`;
- `topo::validate::resolved_as`;
- `topo::census::{gap_from_ends, reach_from_end}`;
- `topo::boolean::fan::conditioned`;
- `geom::frame::plane_offset_rounded`;
- `geom_brep::pair_section::ruling`: `RuledCylinders::{charge, tilt,
  meeting, velocity}`;
- `pair_section::torus_arms::{square_pose, square_folds}`.

Re-posing (`a`):
- The tangent, parallel or crossing pose is decided at the band on the
  sine itself, levered at the consumed extent, before any division.
- The quotient divides only on the definite arm, where it is well
  conditioned and exact.
- `vertex_section`'s offset reads `plane_offset` plain. `skew` is a
  geometric term (`c`): the door's normal against the table's normal.
  It is not rounding and stays as such.
- `fan::conditioned` decides `s` at the band in place of
  `direction_rounding(arm)/s`.
- `square_folds` decides the fold's crossing angle at the band first.
- Ev's PR 4812 rule is met by construction: no division happens before
  the pose.

Deletes:
- `Rounded::{divisor, quotient, select_le_zero}`;
- `Divisor`;
- `direction_rounding`, if `fan` is its last caller (check `curve_face`);
- `plane_offset_rounded`;
- `validate::resolved_as`, once U8's `chord_join` reader goes too.

Depends on: nothing in flight. `two-doors-decide-a-vertexs-plane-side-on-the-plain-offset-and-charge-its-rounding`
(P2, M) is this unit's `vertex_section` row; fold it in.
- Owners: `honeone`, `splitdoor`, `tang`, `onedoor` and others (`fan`);
  `secttorus`, and nobody else (`torus_arms`).
- `honeone`'s `a-crossing-germ-re-decides-the-faces-parallelism-the-fan-decided`
  touches `fan`'s same decision.

Moves:
- `a_vertex_on_a_grazing_plane` (its rows `…offers_no_lever` and
  `an_unresolved_section_reading_keeps_the_offsets_verdict`);
- `VertexPairAtConeApex`;
- `section_torus_square_wall_fold_drift`;
- `classify_vertices_margined`.

Newly refuses:
- A vertex section whose sine is within the band at its lever now reads
  as the tangent pose. Where no tangent arm exists for the pair, that is
  a refusal where today the charged quotient may have read a definite
  side.
- A near-coaxial fan crossing, if `cone_cone_apex_meeting` has no form
  free of `s` (unsure).
- A shallow, definite torus fold no longer reads a drift past the band
  (`Pinch`), so that refusal goes, not comes.

## U6. Pair-section gap and ruled cone: distance forms (H)

Sites (45):
- `geom_brep::pair_section::gap`: `radial`, `read`'s Circle and Cone
  branches and its kink field, `Reading::turning`, `Sweep::turn` and
  `Sweep::cell`;
- `pair_section::ruling::RuledCone`: `charges`, `quadratic`,
  `axis_distance`, `centre_distance`, `form_ceiling`, and `Form::slack`
  with `with_slack` (`cones::against_wall`);
- `ruling::RuledCylinders::root`;
- `intersect::pair_bound`'s served lines.

Re-posing:
- `gap`: decide the smooth-or-kink pose first. `Sweep::third` already
  reads `ρ − reach`. `radial` divides only past it, and `Radial` loses
  its `e_*` fields.
- `Reading::turning`: decide the least-distance pose at the band, then
  read `D′` from the unit offset.
- `RuledCone`:
  - its clearance is a distance form;
  - the ruling's quadratic is read in a frame at its foot, which is the
    cone sweep's re-posing, as topo's `sectcone` did;
  - `Form::slack` and `with_slack` lose their only use.
- `RuledCylinders::root` reads a product form.
- `pair_bound` reads the served lines' half-angle by `atan2` in place of
  `acos` of a clamped quotient.

Deletes: `Rounded::{room, toward_zero}` lose their `gap` callers.

Depends on: nothing in flight.
- Owner: `coneslope` (`cones`, `intersect`). `gap.rs` and `ruling.rs`
  are unowned.
- `sectarms`'s `the-ruling-sweep-carries-a-third-interval-vocabulary`
  sits on the same code. Coordinate with it; `ruling::Iv::widen` also
  charges at `Interval`, where the enclosure already holds the bound.
- `sectcone`'s `a-cone-pairs-witness-claims-no-pad-for-its-meeting-box`
  reads the sweep's charges.

Moves:
- `gap`'s clear and floor refusals;
- the turn sign;
- the ruled-cone clearance ceiling and its section arms.

Newly refuses:
- A ruled pair whose clearance is within the old charge of the ceiling.
- A circle or cone gap within the charge of the kink, now posed at the
  band: kinks read as smooth or as kink by the band, not by rounding.
  Unsure which way it moves.

## U11. Poses read at rounding, decided at the band (M)

Sites (13):
- `geom_core::Band::rounding` and its four callers:
  `curve_pair::on_surface::{parallel, great_circle}`,
  `carrier_eq::displacement_over` and `geom::curves`'s `conic_frame`;
- `mesh::chart_table::SingularPoint::passed_by`;
- `editor-core::mate::value::{chain_turns, past_rounding_reach}`;
- `props::curved::require_turn_read`;
- `geom_core::UnitVec3::{measured, stated}`;
- `viewer::pickindex::ray_segment_closest`.

Re-posing (`a`): each is a pose (parallel, at a pole, a frame's
reference axis, a cusp) read against a band whose zero is
`rounding_charge(1)`. It is decided at the run's band, levered at its
arm, instead. `Band::rounding()` goes.

Waits:
- `past_rounding_reach` waits on Q2;
- `require_turn_read` on Q4;
- `chain_turns` takes a band from its callers.

Depends on: nothing in flight.
- Owners: `msolve` (`mate::value`). Its open row
  `a-mate-just-outside-the-pole-band-moves-its-copy-by-a-sliver-of-tilt`
  is the same pole.
- `tesslane` (`chart_table`), `nearpoint` and `spiricarm`
  (`props::curved`).

Moves:
- `FamilyRefusal::NoFrame`;
- `EllipseInvalid::Frame`;
- `one_record::worst_cell` (F51);
- a gesture's pole reading;
- a chart past a pole.

Newly refuses:
- Near-pole frames between `√u` and the band's cosine now read at the
  pole (`γ = 0`) instead of splitting `α` and `γ`.
- An ellipse frame within the band of degenerate refuses `Frame`.
- A cone pair near perpendicular, if it must refuse (unsure).

## U12. Mesh certificate rounding (M)

Sites (4):
- `mesh::cert::{rounding_allowance, verdict}`;
- `mesh::validate::{normal_rounding, resolved_normal, normal_bound,
  folded}`;
- `mesh::join`'s stray-vertex test.

Re-posing (`b`):
- The certificate's deviation is read about the triangle's own corner.
- The normal's cross product is read from edge differences, which round
  at `|b − a|` and not at `|corner|`. That also fixes an over-charge far
  from the origin, which can mark a valid small triangle degenerate.
- `Verdict::Unresolved` and `TessellateError::RoundingUnresolved`
  retire.

Depends on: owners `chord` and `tesslane`.

Moves: `Exceeded`, `Within` and `Unresolved`, and validate's folded or
degenerate reading.

Newly refuses: nothing; a typed refusal goes.
- A far body at a fine δ may read `Exceeded` and be refined where it
  refused. That is a cost, not a refusal.

## U13. Injective chart slack (M)

Sites (25):
- `topo::injective`: `few_ulps`, `whole_turn`, `continues`,
  `chart_slack` and its readers;
- the touch grants: `corner_cut`, `inward`, `vacuous`, `line_on_side`,
  `present_chart_in`, and `posed_extent`'s shift;
- `injective::on_sphere`;
- `topo::clearance`'s meet closure;
- `topo::separation::image`.

Re-posing:
- Chart turns are read off the stored ends plus `k·τ`, as data, not off
  evaluations (`c`). The ulp slack then goes (`d`).
- `on_sphere` reads `|p − c| − r` (`b`).
- `separation::image` is hand-rolled interval arithmetic on a broad-phase
  box, which goes to `Interval` (`b`).

Depends on: owners `embed`, `embedchart`, `embedcone`, `embedcorner` and
`embedsmooth`.
- `embedchart`'s `a-cell-opposite-a-reflex-corner-whose-line-lies-a-rounding-inside-it-names-no-corner`
  is the class this unit touches.
- `embedcone`'s `a-small-cone-tips-apex-end-may-round-past-the-nappe-slack`
  is likewise.

Moves: the injectivity touch grants.

Newly refuses (unsure, per row):
- A chart edge whose end lies within ulps of a whole turn, if its extent
  comes from evaluation rather than stored ends;
- a corner touch a rounding inside a cell's line.

## U14. Pcurve incidence placement (M)

Sites (20):
- `geom_brep::pcurve_cache::{incidence_at, incidence::anchored}`,
  including `anchored`'s `summed_bound`;
- the sphere-parallel radius term;
- `projected::segment_form_sup`;
- the limb-2 `NetSize.rounding` (`e`);
- `geom_brep::carrier_net::{span_bernstein, factored_bernstein,
  widest_control, CarrierNet::rounding}` (Q8).

Re-posing:
- Anchor every sample at the carrier's stored point (`c`), and then
  delete `slack + rounding_charge(2·reach)` (`d`).
- The sphere parallel reads `ρ² = (r − h)(r + h)` (`b`).
- `segment_form_sup` reads a distance form, and at `Interval` stops
  charging on top of its enclosure (`b`).
- `NetSize.rounding` is renamed to what it holds, an enclosure width (`e`).
- `carrier_net` waits on Q8.

Depends on: `pcert` owns `pcurve_cache.rs`. Its `D305` and `S83` rows
are not about this.

Moves: `Incidence::{On, Off}` through `line_incidence`,
`cone_conic_incidence` and `chart_incidence`.

Newly refuses:
- A valid edge whose carrier lies on the chart, on a placement whose own
  ulp passes the band's zero, reads Off and refuses `OffChart`, unless
  the anchor re-posing lands first.
- So the deletion must not precede the anchoring. A far spline or chart
  not anchored at its carrier is the class to report.

## U16. Mass properties (M)

Sites (10):
- `topo::props::{rounding_bound, certify_role}` (Q11);
- `geom_brep::props::curved::{sphere_pole_left, plane_side}`;
- `geom_brep::chart_singularity::{sum_walk, area_clears}`;
- `props::quad::{projected_edge::turns_name, rotational::torus_edge_terms}`.

Re-posing:
- The area sum of `chart_singularity` is read at `Interval` (`b`).
- The pole height is decided at the band (`b|a`, unsure).
- The deck turns are read from the stored deck (`c`).
- `lane_free` waits on Q11.

Depends on: owners `boxfinish`, `measuredoor`, `tally` (`props`),
`ovoid` (`chart_singularity`), `nearpoint` and `spiricarm`.
- `nearpoint`'s `a-cone-wall-far-from-its-apex-measures-its-rounding` is
  this family.

Moves: `chart_singularity_loop_side` and the sphere pole side.

Newly refuses:
- A lens of tiny area that refuses `Straddle` today would read.
- A pole height within the band of the plane now reads in band.

## U10. Profile arcs (M)

Sites (7):
- `profile::seg::{arc_clear_of_circle, read_back, read_back_arc,
  resolution_headroom, resolves, check_carrier}`;
- `profile::sugar::ArcCarrier::offset_circles` (Q3).

Re-posing:
- `Arc2` is a separate 2D centre-and-radius form, not reached by the
  closed far-centre row; the seed row misfiles it there.
- It reads its points about the arc's own endpoint (`c`) and its
  clearance as a distance (`b`).
- `READ_BACK_RIM_ULPS`, `ON_CARRIER_ULPS` and `LANDING_ULPS` go.
- `offset_circles` waits on Q3.

Depends on: owners `profile` and `planar`.

Moves:
- which refusal is reported: `Inconsistent` or `BelowSceneResolution`,
  and `ArcMissesAuthoredPoint` or `ArcMissBelowSceneResolution`;
- no input is newly accepted.

Newly refuses: none.
- A miss now reports as a kernel defect where it read as resolution.
  That changes the refusal's kind and may need Ev's eye.

## U3b. Torus walk (H, after Q5)

Sites (35):
- `geom_brep::implicit::{conic_torus_jet, conic_torus_residual,
  conic_torus_implicit, conic_torus_split}`;
- `curve_face::circle_torus::{circle_walk, parallel_roots}`;
- `curve_face::ellipse_torus::torus_walk_metered`.

Re-posing: per Q5's answer.
- Either the residual's distance-form jet, with a new remainder,
- or `F` posed about a tube-core point `k` (`TorusPose`, PR 8520), so its
  terms are `R²r²`, with what rounding remains evaluated at `Interval`.
- `parallel_roots` reads the cosine law's argument in product form
  (`b`, independent of Q5; it can go first).

Depends on: Q5; `germ` owns `implicit`; `splice`.
- `germ`'s `closed-form-roots-near-a-graze-read-acos-of-a-cancelled-quotient`
  is `parallel_roots`.

Moves: `circle_torus_root_slack` and the torus walk's meters.

Newly refuses: today a large circle (ρ above about 500) and a small
circle far from the torus centre refuse; both would read.
- A crossing near a graze on a torus now posed at the band, if no torus
  graze arm exists for it.

## U8. Conic running point and carrier resolution (H, after Q10)

Sites (26):
- `geom::curves::conic::{Conic::running_point, running_frame,
  exact_point, RunningFrame, transcendental, running_sin_cos,
  running_offsets}`, and `Rounded::doubled`'s one caller;
- `geom_brep::implicit::{running_offset, conic_torus_split}`;
- `curve_face::conic_quadric::apex_spread`;
- `curve_pair::pose::one_curve_gap`;
- `pair_section::ruling::RuledCone::point`;
- `geom_brep::carrier_resolution::resolution`;
- `topo::ring_path::{resolution, path_resolution}`;
- `topo::ring_path::spline_wall::SplineWall::{paths, parity}`;
- `topo::chord_join::section_pin_refusal`;
- `topo::cover::holds_points`.

Re-posing:
- Delete the `f64` running twin. A reader that must account for a point's
  rounding evaluates `point_at` at `Interval` about the stored point; an
  arc-held conic is stored point plus vectors since PR 7203.
- Readers that need no account read `point_at` plain (`c`).
- `carrier_resolution` is rewritten per placement: arc-held carriers lose
  the construction share. Centre-held ones are Q10's neighbour.
- `cover::holds_points` reads the cover in a frame at the face, its
  balls' centres relative to a point of it (`c`, sure). Then
  `distance_toward_zero` goes.

Deletes:
- `running::distance_toward_zero` and `Rounded::doubled`;
- `conic.rs`'s gate row;
- `implicit::conic_torus_jet`'s second spelling of `transcendental`,
  with U3b.

Depends on: Q10. Owners `conic` and `onecopy` (`conic.rs`).
- `conic`'s `a-construction-whose-centre-runs-off-still-stores-a-centre`
  (the four parked constructions) decides how much of
  `carrier_resolution` goes.
- `cover.rs` is edited by PR 8333.
- `conic`'s
  `a-chord-of-one-far-centred-conic-is-decided-on-two-points-each-summed-from-the-centre`
  and `a-centre-held-far-conics-touch-is-dropped-by-a-carrier-walk-on-points-evaluated-about-its-centre`
  sit beside it.

Moves:
- the `Meter` refusals of `cone_ladder`, `deflated_roots`,
  `torus_walk_metered`, `circle_walk` and `conic_quadric_method`;
- `SectionUnresolved` or `SectionEndEscalated` (kind only);
- `ring_path`'s resolution;
- whether a cover holds its vertices.

Newly refuses:
- At `Interval`, a centre-held far conic's enclosure is as wide as its
  charge, so the same near-gap poses refuse, typed as today.
- `cover::holds_points` decided plain on an unframed cover would read a
  brick 1e6 from the origin at ε 1e-12 as missing a vertex, the PR 7262
  panic. So the frame re-posing must land with the deletion, never after.

## U7. Apex gap on a needle cone (M, after Q1)

Sites (9): `geom_brep::intersect::{plane_cone_section, apex_start,
pair_bound}`'s starts and `c`'s `Rounded`; `geom_brep::extent::Reach::turn_lever`.

Re-posing: per Q1.
- `pair_bound`'s starts and `c`'s `Rounded` are `a`, a pose first, and
  can go before Q1.
- `turn_lever` decides the axis-normal pose at the band first, and
  measures what is left.

Depends on: Q1. Owners `coneslope`, `germ`, `sect`, `tang`.
- `sect`'s `apex-reaches-read-a-lever-as-a-window-along-the-axis` is on
  the same function.
- `extent.rs` is edited by PR 8333.

Moves: `pn_apex_tangent_generator` and `pn_apex_pair_over_a_span`'s two
pinned rows.

Newly refuses: per Q1. A grazing plane stated far from a needle cone's
apex reads to its gap's rounding today; under Q1 it reads exact, or
refuses at `Interval`.

## U15. SSI settle noise and frame (M, after Q9)

Sites (17):
- `geom_brep::ssi::march` (`Readout::*`, `MarchTol::mint`,
  `SSI_*_NOISE_ULPS`, and the closing seed's dedupe);
- `ssi::quadric_readout`;
- `ssi::pair::Charted::of_charted`;
- `ssi::residual::{readout, march_readout}`;
- `ssi::certify::frame_direction` (`FRAME_ROUNDING`);
- `ssi::compensated` (Q12).

Re-posing:
- The residual is evaluated about a local anchor: the seed state, or the
  partner's stored point (`c`). `about_partner` already is one.
- `frame_direction` reads the partner form through the frame's enclosure,
  not its midpoint (`b`).
- The closing dedupe decides at the band.

Depends on: Q9, Q12. Owners `ssiarith` and `ssiedge`.

Moves: `SettlingUnresolvable`, and the frame family refusal of
`chart_partner_form`.

Newly refuses: where no local anchor exists, a far spline wall at
ε 1e-12 refuses `SettlingUnresolvable` today, and per Q9 may keep
refusing.

## U17. Rigid motion's rounding (M, after Q7)

Sites (9): `geom_core::linalg::rigid_motion::{charged_margins,
within_rounding, check_rigid, measured_frame, rounding,
exact_sum_of_products, square_to_rounding}`.

Re-posing: per Q7.

Depends on: Q7.

Newly refuses: every honest composed rotation (`NotRigid`) if the charge
is deleted without Q7's answer. So it is not deleted first.

## Not a unit (20 sites)

These rows are `e`, or are held for a probe.

- **`e`, nothing to do:**
  - `geom_core::tolerance`'s `ADMISSION_FLOOR`, `COORDINATE_FLOOR` and
    `rounding_reach`: the one statement about rounding, kept;
  - `Margin::{less, less_floored}`: no rounding caller outside `sites.tsv`;
  - `solved::decide_reaching`;
  - `min_norm`'s and `clearance::coincidence`'s heuristic thresholds;
  - `projection_policy`'s Newton stops;
  - `profile::lift::value_equal`, a dev-tool oracle;
  - `cover::PeriodicChartWindow::pole_floor`;
  - `RigidMotion::least_turn`.
- **`recourse::kernel_limit_end`:** it picks a message only (`c|e`). The
  seed row calls it `kernel_limit_ending`.
- **The window's level jet**
  (`curve_pair::pose::coplanar_ellipses` with `Level::jet_at`, and
  `window::local_taylor`): no charge. Owed the probe that
  `work/conic/the-windows-level-jet-is-read-exact-where-its-rounding-grows-with-the-aspect.md`
  calls for. A re-posing follows only if that probe finds a wrong
  verdict.

## The doors PRs 7145, 7221, 7652 and 8247 added

**Deletable outright**: these hold no formula but the rounding
arithmetic, and their callers re-spell to what stood before.

- PR 7652:
  - `Tracked`, all of it, except `at_middle`, below;
  - `dehomogenized`: the value `h/w` is already in `Piece::point`;
  - `Rounded::ratio`: its value passes through;
  - `Rounded::outward_ends`.
  All go in U2.
- PR 8247:
  - `euclidean` and `Rounded::abs`: no production caller (U0);
  - `Tracked::net_drift` and `box_drift` (U2);
  - `summed_bound` (U3a and U14);
  - `Rounded::doubled` (U8).

**The only copy of a formula**, re-spelled at the caller when the door
goes:

- `Rounded::step` (PR 7652) holds the only `f64` spelling of the
  de Casteljau and blend step that `Piece::halves` uses: product, then
  sum, no FMA. It must be re-spelled identically to
  `SpanLocate::homogeneous_step` (U2).
- `Tracked::at_middle` (PR 7652) holds a bracket's half-width, an
  enclosure's width and not rounding. It is carried as an enclosure
  (U2).

**Carriers of a non-rounding term**: these cannot go with the rounding
charges alone.

- PR 7221's `with_charge` lets in `vertex_section`'s `skew` (geometric,
  U5), `implicit` and `pose`'s `frame_error` (Q6), and `spline_trim`'s
  enclosure reach (U2).
- PR 8247's `widest_bound` and `weighted_bound` carry the same
  `frame_error` share.
- PR 7221's `lower_end` and `upper_end` read `one_line`'s noise (U9) and
  the harmonic extremes, including `frame_error` (U3a).

Each goes when its last caller is re-posed and Q6 is answered.

**PR 7145** added no door. It moved `half_angle`'s value-error tuples
into `Rounded`. The re-posing is U3a's, and `half_angle`'s 11 sites
(the gate counts 1) go with it. PR 7221's `piece.rs` (`Taylor::over`,
no gate site) goes with U3a.

## Rows on other slates that ask for a charge

Their remedy is a charge, which the principle forbids. Each is re-framed
by the unit named, and should be edited by that unit, not closed
unread.

- `charttail/the-spline-chart-arms-read-an-uncharged-f64-cut` (U2: the
  cut is a convex blend, well conditioned).
- `cpair/the-curve-pair-line-line-crossing-is-read-from-the-carriers-origins-uncharged`
  (U4: read from the foot, not charged).
- `germ/the-line-cone-depth-charge-leaves-the-lead-and-cos2-rounding-uncharged`
  (U4).
- `embedwalk/the-depth-gaps-f64-rounding-is-of-the-pads-order-near-the-least-tolerance`
  (no unit here. `walk` is not in the census because it charges nothing;
  its re-posing is its own).
- `inside/a-rays-root-rounding-reaches-its-order-but-not-its-trim-test-or-the-blocking-arms`
  (U4).
- `certread/hand-written-ulp-pads-stand-in-for-interval-arithmetic`
  (P3: about 60 hits, almost all in tests. Its production hits are rows
  here, in U13, U8 and U1).

## Corrections to the seed row (`site-rounding-charges-owed-a-re-posing`)

The orchestrator owns that row; these corrections are not applied here.

- `recourse::kernel_limit_ending` is `kernel_limit_end`.
- `section_cert::ruling`'s `shrunk` no longer exists in topo; it went
  with `sectcone`.
- `topo::props::quad_lane::end_slack` is in
  `geom_brep::props::quad::rotational`.
- `solid_contain`'s `over_root_slope` and `charged` are in
  `curve_face::line_quadric`.
- `profile::seg::resolution_headroom` does not wait on the far-centre
  row: `Arc2` is a separate 2D form (U10). That row is itself closed
  (PR 7203).
- `pair_section::gap`'s list leaves out `turning`'s `toward_zero`.
