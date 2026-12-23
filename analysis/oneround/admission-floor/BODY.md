# The admission floor is a distance budget at the box diagonal

Builds the text Ev approved on this PR (2026-12-18): the geom-core README's
"Float rounding" section and its "Stored lengths" bullet. Unit:
`work/oneround/the-admission-floor-is-a-distance-budget-at-the-box-diagonal.md`.

## 1. The constant

- `ADMISSION_FLOOR = ROUNDING_BUDGET_UNITS · u · SESSION_BOX_DIAGONAL`,
  that is 32·u·D with D = 2√3·box, about 1.23e-11 m
  (`crates/geom-core/src/tolerance.rs`). The doc states the principle
  first: a posed reading between in-box points stays within the budget of
  its longest length. 32 is marked as the current means.
- `EPS_MIN = ADMISSION_FLOOR/(K − 1)`, about 1.37e-12 m at K = 10.
  `eps_min(k)` takes the larger of that and `COORDINATE_FLOOR = u·box`,
  which binds past K ≈ 112.
- `rounding_reach = D·(K − 1)·ε / ADMISSION_FLOOR`. That is about
  2.53e6 m at the default ε and about 3.47e3 m at the least ε. Main's
  reach was twice as long (5.07e6 m at 1e-9): the reach halved. The floor
  grew 6.93× (main's 16·u·box against 32·u·D), and ε_min with it.
- Re-read readers: every reader of `ADMISSION_FLOOR`, `eps_min`,
  `rounding_reach` and `SHORT_CHAIN_ULPS` was reworded against the new
  text. `SHORT_CHAIN_ULPS` keeps main's value: the ten charged sites keep
  main's charge, which is not this unit's. `walk.rs`'s `slope_lever`
  reads the floor per metre of the diagonal at the box: 32·u·box where
  main read 16·u·box. Its lever doubles, so a spline slope's sign is read
  on half main's room. Main's new `continued_lever` (PR 9771), the side a
  continuation past a span's end is read on, reads the same budget
  through the same helper (`budget_at_the_box`), and two of that PR's rows
  are posed at a height where the halved room still reads. On the suites `spline_composite_posed` reads
  10018 Positive and 624 Negative on both trees, at both ε.

## 2. The family tests

The family rows live beside the sites they read. Each row calls the
site's own generic formula at `f64` and at `Interval` through one
harness, `test_utils::admission` (`Floor`, `Draw`, `Reading`,
`family`). The draws come from what the door admits:

- Each stored point is found by bisecting the session-box door's own
  predicate, `geom_brep::session_box::admits_stored`, at the run's band.
  The harness takes it as a closure (`Admits`), since test-utils is a
  leaf crate.
- The search runs out to the reach along each axis, so a door that
  admits more is drawn further out.
- `at_corners` puts the two points at opposite corners of the box the
  door admits, as far out as the door admits each with the draw's
  lengths as its radii.
- `in_the_box` puts them anywhere the door admits them, half of them
  pushed out to its faces, edges and corners, with radii up to a
  kilometre.
- Both are **held** to the budget. `in_the_box` is a held row at the
  same effort as the corners.
- `within_the_reach` is gone: the door no longer admits those points.
- The `Floor` is read at the box the door reads: its diagonal is the
  run's reach, and its floor `32·u·R` is the run's headroom
  `(K − 1)·ε`. At the least ε that is the session box and the admission
  floor.
- The draw's doc states the invariant: with each centre at least its own
  radii inside the box, the centres' distance plus both radii never
  passes D.
- Lengths the door admits at no point are drawn again.

A reading is either **held** (its `f64` value within the floor of both
ends of its enclosure) or **printed** (shown, not held, because its site
keeps a charge of its own outside the rule's form).

- `crates/geom-brep/src/admission_family_rows.rs`: sphere–torus,
  coaxial tube, cone apex–torus, cone–sphere, circle–torus meridian,
  ruled cylinders.
- `crates/profile/src/admission_family_rows.rs`: segment–circle (profile
  takes geom-brep as a dev-dependency for the door's predicate; the edge
  is acyclic).
- `crates/topo/src/admission_family_rows.rs`: the ray-reach readings
  (`solid_contain`'s plane incidence and its sphere carrier's rise,
  clearance and terms).

Every family row passes at the three ε rows (fast-set effort). The
rows are in the slow set: 4.3–4.7 s for geom-brep's, 0.38–0.43 s for
profile's, 1.3–1.6 s for topo's (ci profile, local).

Printed and not held, at the corners:

- the ray reach's incidence and rise: both divide by the carrier's
  radius, and the site keeps its charge;
- the meridian's deviation: it divides by R − r, outside the rule's
  form, and its site keeps its charge;
- ruled cylinders: the site keeps its `bare-rounding: re-pose` charges.

The ray×torus quartic of `solid_contain` has no family here; it is filed
as `work/oneround/the-ray-torus-quartic-readings-have-no-admission-family.md`.

## 3. The stored-extent refusal

- **The criterion.** `geom::StoredExtent` (`crates/geom/src/stored_extent.rs`)
  is a carrier's stored points, each with the radii it keeps about it.
  It comes from `Surface::stored_extent` and `Curve3::stored_extent`:
  - plane and line: the origin;
  - cylinder: the axis point, with r;
  - sphere: the centre, with r;
  - torus: the centre, with R + r;
  - spindle: the centre, with |R| + r;
  - circle: the centre, with r;
  - ellipse held at its centre: the centre, with its larger semi-axis;
  - ellipse held on its arc: the anchor alone;
  - spiric: its torus's centre with R + r, and its plane's foot at the
    stored stand-off;
  - cone: nothing. The apex stands far off wherever a wall is nearly
    parallel to its axis, so a reading from a far apex is outside what
    the README promises. Said at the code as the README bullet says it.
  - spline and approximated surfaces: nothing (filed:
    `work/oneround/splines-and-approx-surfaces-list-no-stored-lengths.md`).
- **One home for the predicate.**
  `geom_brep::session_box::stored_past_reach` asks each stored point's
  reach along an axis (largest `|coordinate|` plus its radii). It asks
  that against `geom_core::tolerance::stored_extent_bound`, which is
  `E·R/D`: the session box scaled by the run's reach over its diagonal,
  about 731 km at the default ε and 1,001.9 m at the configured least
  ε (1.37e-12, rounded to three digits). Every door reaches it, through
  certify's check 0 and topo's `faces_past_reach`.
  - The band, the straddle and the non-finite handling are as before. A
    reach in the band of the bound is within it, and a straddle is
    refused. A non-finite reach is left to check 1 and to the cover.
- **The refusal is a limit of the kernel** (`[failure.taxonomy]`
  row 2):
  - `ValidationError::PastRoundingReach` and
    `CertifyError::PastRoundingReach` read `Refusal::Limit`, listed with
    the row-2 lanes whose words name a lever.
  - Its words: "its carrier stores a centre reaching X m past the Y m
    the kernel reads at this tolerance, a limit of the kernel; eps = Z
    would read it".
  - Recourse: "draw the piece nearer the origin, with shorter radii; or
    loosen the tolerance, as a last resort; this refusal may indicate a
    kernel bug worth reporting" (`[tolerance.recourse]`). The words stay
    within the 75-word standard on every route
    (`refusal_concision_at_rest`).
  - `eps_admitting_extent` names the ε whose bound holds the extent.
- **Order.** The doors ask the box first and the extent only after it,
  so a body past the box keeps the box's refusal.
- **Rows at the door** (`crates/geom-brep/src/session_box.rs`):
  - each kind's point with each of its radii at 1% past and inside the
    bound, the radii summed along an axis;
  - a cone's apex ten bounds out, unasked;
  - the arc-held anchor alone;
  - the band's edge and the straddle;
  - the refusal's words;
  - the five certification doors after the box.
- **Boundary rows** (`crates/sweep/tests/session_box_reach.rs`), on both
  sides of the scaled box:
  - at the least ε the scaled box is the session box itself: the barrel
    (a 50 m ball's zone with 40 m rims) whose extent reaches 995 m builds
    at every ε, and at 1,005 m, its piece 35 m inside the box, is refused
    at the least ε only;
  - at the default ε a slab 600 m across with one side an arc of radius
    365 km (extent 730 km) builds, 366 km (732 km) is refused, and so is
    2,400 km (every length the old reach held alone);
  - a 5 km mirror (a 20 m slab, one side an arc of radius 5 km) builds at
    1e-9 and 1e-6 and is refused at the least ε;
  - the 100 m tank tapering 0.3 mm over 10 m (apex about 3,300 km off)
    builds at 1e-9 and 1e-6. At the least ε its wall's chart residual
    (0.47 nm) refuses it first, before any extent is asked, and the row
    pins that. A frustum whose apex stands twice the reach off builds at
    every ε.
- **D2, D3, E3** are pins on the scaled box: D2 is the bound ×1.4 and
  ×1.5, D3 an in-band extent refused, E3 the admitting ε read against
  the reach rather than the scaled box.

## 4. The count

(a) **Runs admitted today below the new ε_min.** Main's ε_min at K = 10
is about 2.0e-13; the new one is 1.37e-12. Main admits every run between
the two, and the doors now refuse them. On the suites, batteries and
demos those runs are the 1e-12 rows and jobs: every CI, nightly and
probe job at 1e-12, and every row that read 1e-12 as its tightest band.
All of them moved to the least ε (section 5). No other run at an ε in
that interval was found. Separately, 83 sites in 46 files build bands
below the floor directly through `Band::new`, past the doors. They are
rows, not runs, so they are filed rather than moved here:
`work/oneround/rows-construct-bands-below-the-admission-floor-directly.md`.

(b) **Carriers past the scaled box**, against main, which has no such
door: `analysis/oneround/admission-floor/COUNT.md` has every body, with
its size and shape. In short:

- **At the default ε**, the suites, the tour and the wild corpus lose
  only arcs of radius 1,000 km and lines anchored 1,000 km out, in rows
  written for that. By probe the door newly refuses arcs of radius
  366 km to about 1,000 km; past that main refuses too.
- **At the least ε**, the tour and the wild corpus lose nothing. The
  suites and probes lose arcs of radius over about 500 m, slabs whose
  planes are anchored 5 km out, and round bodies inside the box whose
  place along an axis and radius sum past 1 km.
- **Slender cones from STEP files** were refused at both, through the
  seam line the importer anchored at the apex. The importer now holds
  a cone's and a cylinder's ruling at the foot of the point it runs
  through (`step-import`'s `generators_through`), and every seamed frustum
  of the sweep that main imports imports.

### For the body, under "What it costs"

At ε = 1 nm nothing in the test suites, the tour or the wild corpus is
refused except four rows written to try a carrier 1,000 km out. In
between, an arc of radius 366 km to about 1,000 km is newly refused; past
that main refuses it too.

At the smallest admitted ε (1.37e-12 m) the scaled box is the session box
itself, and more is refused. The tour and the wild corpus lose nothing;
the suites and probes lose these:

| body | read as reaching |
|---|---|
| a 20 m part with one side an arc of radius over about 500 m | twice the radius |
| a ring 1.5 km across, lying level 300 m up | 1,050 m |
| a hollow pipe ring 2.2 km across, tilted, wholly within 901 m | 1,103 m |
| a barrel 100 m across, its middle 945 m up or higher | 1,005 m or more |
| a 100 m ball cut level 960 m up or higher | 1,010 m or more |
| a funnel 1.2 km across at its mouth, the mouth 911 m up | 1,523 m |
| slabs whose planes are stated from a point 5 km away | 5 km |

**A body wholly inside the box can be refused there.** The rule adds a
carrier's radius to its centre along every axis, a circle's own axis
included, where the circle itself has no extent. It has to: a reading
adds two carriers' radii to the distance between their centres, so two
level rings of radius 1 km, one at each end of the box, read 4,000 m
against a diagonal of 3,464 m. This bites only within a radius of the
box's face, and only near the smallest ε.

A slightly tapered tank from a STEP file keeps building. The importer
held a cone's seam line at the far apex, so the refusal met the apex
through that line. It now holds the line at the wall. Of 30 seamed tanks
tried at ε = 1 nm, main imports 23 and this branch all 30.

## 5. The least ε in CI

The least ε is **1.37e-12**, about ε_min at K = 10, the tightest
tolerance the doors admit. It is named once, in `.config/least-eps`.
Rust reads it through `test_utils::least_eps()`; the workflows
(`ci.yml`, `nightly.yml`, `probe.yml`) and `scripts/ci-filter.py` read
the file. Rows and goldens key it as `least`, not by its digits, so the
next change of floor moves one file.

Every 1e-12 row and job moved to it. Goldens and pins that moved:

- `m10_6_accounting_1e-12.txt` became `m10_6_accounting_least.txt`,
  re-blessed. `perf12_census_1e-12.txt` became
  `perf12_census_least.txt`, unchanged.
- `m10_6_certifying_keys.txt` was re-blessed: it gains
  `session_box_stored_reach`.
- Decision-count pins gain the new decision's records: EXTRUDE_LOG
  905→929, INSTANCE_LOG 1→7, asm2a 1→7 (direct_total 1012→1036), drive
  482→517, m10_8 520→544, finish boxed 5→6, and the nested-part log
  `1 + 2·(INSTANCE_LOG − 1)`.
- Least-ε pins: asm2b's digest; `fillet_stored_tangency`'s count 28→27
  and `GOLDEN_LEAST`; the chord schedule's pin at δ 1e-5; the tilted
  sphere pair's pinned-red order; `arc_held_rows`'s `REFUSING` table,
  rekeyed by band (fix pass 1 removed 61 exact duplicates the earlier
  rekey had written; 242 entries remain, and a row now holds each pose
  named once); the far-walls pins; the tongue
  censuses; `tier_gate`'s ambient cells. Main gives the same values at
  1.37e-12 for the moves that check against main; offers differ,
  because below ε_min they are withheld (D4 ¶4).
- Rows keyed on an ambient ε of exactly 1e-12 would have stood down at
  every row once no job runs 1e-12. They are rekeyed by row
  (`test_utils::eps_row`) and run at the least ε:
  `section_end_poses` (its pose tables, and the section-end pins
  re-measured: one map-residual pose, one junction pose, two poses that
  now build); `role_battery_tests`; `a_cylinder_split_just_off_its_rim_vertex`;
  `crossing_equal_rods`; `near_tangent_pierce_poses`'s witnesses;
  `section_cert_axis_pose_rows`; `shallow_arc_extrude_grid_interval`
  (its census at the least ε, (29, 18, 13, 0), pinned red against main's);
  `a_closed_conic_in_the_partners_face`'s crescent unions (four cells
  moved: two Pierce→Built, two Pierce→Unprofiled); `far_thin_disc_sign`;
  `a_spiric_cut_far_off_and_turned_reads_as_at_home` (four rows; two
  pinned-red texts re-measured); `a_vertex_on_a_grazing_plane`;
  `chart_incidence` (the zero band is left at 2^13 m rather than 2^12);
  and `msolve14_run_scalar`'s corpus digest (`0x484a_484c_d969_fd0c`).
- Pins moved by the new decision or by rows that had kept a 1e-12
  default:
  - `revalue_corpus`: plate_param before its parting, (3345, 7542) →
    (3445, 7682) (compared, checks); boss_union (2626, 4084) → (2697,
    4173); cut_cylinder's pinned red, 2569 → 2613 compared. The
    per-row floors' 1e-12 field became `at_least`, keyed to
    `least_eps()` and measured there: plate 2128 moved (floor 2127),
    boss 1721 (floor 1720). Before, it panicked at any ε other than 1e-12.
  - `thin_far_rows`: answered 928 → 920 of 1024. The row's own ε
    moved 1e-12 → 1e-11 in an earlier commit of this PR.
  - `review_m5_pr7b_ssi`'s multicell wall certifies at the least ε too.
    Its `certifies_here` set reads `least_eps()` where it read 1e-12.
  - `a_far_arcs_lens_reads_its_own_width` ran only at 1e-12. Its
    lenses validate only on that ε's roundings: scaled to the least ε,
    lenses 0, 1 and 3 refuse (lens 0 refuses on main's tree too). It is
    pinned red at the least ε and filed:
    `work/green/a-far-arcs-lenses-validate-only-at-1e-12s-rounding.md`.
  - `decide_6_read_cost_interval` is `#[ignore]` evidence with
    measured columns at 1e-6, 1e-9 and 1e-12. It is left as it is, so at
    the least ε it panics "a measured ε row".
- Rows the reach now refuses at some row:
  - The `session_box_reach` frustum row stands down at 1e-6, where the
    wall is stored as a cylinder.
  - tess-meter's `r1_mesh5_reach` probe gains an in-reach cone. Its
    1e-7 wall's apex is 1e7 m out, past the reach.
- pncad-py's `test_validate` child ran at a committed ε of 1e-12. It
  now runs at `.config/least-eps`, with its resolution derived from that ε.
- The fast-set bar: four sweep rows the head puts over 0.25 s on the
  hosted runner (0.26–0.29 s) join `.config/nextest.toml`'s slow set.
- geom-core's own `test_support::at_the_frame_cost_band` reads
  `.config/least-eps` directly. A test-utils edge from geom-core would
  put test-utils in the python seed set, which `ci-filter.py
  --selftest` forbids.
- Offer rows stand down at the least ε through
  `test_utils::the_offer_stands_down`, because every in-band offer
  there is withheld.

## Mutants

Script: `analysis/oneround/admission-floor/mutants4.py`. Each was applied to
`c11e6f26e8`, built, and run at 1e-9 and the least ε over the door's rows.
The clean tree passes; each mutant is red at both ε.

| mutant | red in, at 1e-9 |
|---|---|
| bound x1.4 | `an_extent_not_shown_within_the_bound_is_refused_as_past_it`, `every_carrier_kinds_stored_extent_is_asked_against_the_scaled_box` and 4 more |
| bound x1.5 | `an_extent_not_shown_within_the_bound_is_refused_as_past_it`, `every_carrier_kinds_stored_extent_is_asked_against_the_scaled_box` and 4 more |
| in-band refused | `the_scaled_box_is_read_at_its_edge_and_in_its_band` |
| non-finite asked (filter dropped) | `an_extent_not_shown_within_the_bound_is_refused_as_past_it`, `check_1_names_the_analytic_datum_that_describes_no_locus` |
| straddle admitted | `an_extent_not_shown_within_the_bound_is_refused_as_past_it` |
| each length alone (the old door) | `every_family_holds_its_reading_within_the_floor_at_the_diagonal`, `a_carrier_held_about_a_point_of_its_piece_is_asked_that_point_alone` and 7 more |
| radii one at a time | `every_carrier_kinds_stored_extent_is_asked_against_the_scaled_box` |
| certify asks before the box | `every_certification_door_asks_the_reach_after_the_box`, `a_brick_past_the_session_box_stops_at_the_edge_door_at_every_scalar` |
| certify never asks | `every_certification_door_asks_the_reach_after_the_box` |
| spindle minor radius unread | `every_carrier_kinds_stored_extent_is_asked_against_the_scaled_box` |
| torus minor radius unread | `every_carrier_kinds_stored_extent_is_asked_against_the_scaled_box` |
| spiric plane unread | `every_carrier_kinds_stored_extent_is_asked_against_the_scaled_box` |
| ellipse semi_v unread | `every_carrier_kinds_stored_extent_is_asked_against_the_scaled_box` |
| cone apex asked | `a_cones_apex_is_not_asked` |
| arc-held ellipse asked its radii | `a_carrier_held_about_a_point_of_its_piece_is_asked_that_point_alone` |
| eps_admitting_extent wrong | `the_eps_an_extent_names_is_the_one_whose_bound_holds_it` |
| certify classes it definite | `a_finding_stands_as_its_ending_reads` |
| validation classes it definite | `a_finding_stands_as_its_ending_reads` |
| recourse loosens without the last resort | `the_refusal_is_a_kernel_limit_naming_a_looser_eps_last` |
| topo gate never asks | `an_edges_carrier_carried_past_the_reach_is_refused_naming_the_edge` |
| topo move never asks | `a_faces_carrier_carried_past_the_reach_by_a_move_is_refused`, `an_edges_carrier_carried_past_the_reach_is_refused_naming_the_edge` |
| topo reach before box | `a_faces_carrier_carried_past_the_reach_by_a_move_is_refused`, `an_extreme_scale_image_is_the_session_boxs_to_refuse` |
| topo move asks the reach before the box | `a_faces_carrier_carried_past_the_reach_by_a_move_is_refused` |
| move asks the stored surface | `a_faces_carrier_carried_past_the_reach_by_a_move_is_refused` |
| move asks the stored edge | `an_edges_carrier_carried_past_the_reach_is_refused_naming_the_edge` |
| edges never asked | `an_edges_carrier_carried_past_the_reach_is_refused_naming_the_edge` |

The door that asks each length alone (the approved text's first form) is
red on the family row `every_family_holds_its_reading_within_the_floor_at_the_diagonal`.

## Per-decision differential against main

The meter (`analysis/oneround/verdict-use/apply-meter.py`) ran on main
`55017e23b` and on this head. It covered topo, sweep, editor-core and
step-import under the ci profile, at the default ε and at 1.37e-12. Main
admits 1.37e-12 (its ε_min is 2.0e-13), so the least-ε columns compare
the same tolerance.

| | main | head |
|---|---|---|
| default ε: decisions | 208 497 468 | 210 608 886 |
| default ε: Indeterminate | 2 469 040 | 2 469 079 |
| least ε: decisions | 217 633 929 | 220 003 730 |
| least ε: Indeterminate | 4 329 329 | 4 335 911 |

- **The new decision**, `session_box_stored_reach`, is 2 134 984 Positive
  and 2 Negative at the default ε, and 2 114 991 Positive and 45 Negative
  at the least ε. Each Negative is a refusal: the N1–N3 classes of
  section 4.
- **Verdicts moved on tests green on both trees.** At the default ε the
  net Indeterminate change is +45:
  - +88 `link_wedge` in `datum_carriage::a_mirror_split_and_measure_near_a_datums_origin_are_levered_about_it`;
  - −44 `curve_carrier_piece*` over three `face_chart_and_signed_depth`
    rows;
  - +1 `least_turn_conditioning`.

  At the least ε the net is −210:
  - −220 `curve_carrier_piece*` in the same rows;
  - +28 in `datum_carriage`;
  - +8 `enters_material` and +4 `split_sector_coplanar` in the
    apex-ruling rows;
  - −28 `least_turn_conditioning`.

  Each traces to a fixture, not to a reading:
  - `datum_carriage` and `face_chart_and_signed_depth` place their bodies
    at the band's meeting height, `√(K·ε·rounding_reach/2)`, which moves
    with the reach (`face_chart_and_signed_depth.rs:752`), so the input
    moved, not the verdict on it.
  - The apex-ruling rows stood down at 1.37e-12 on main and run at the
    least ε here.
  - `least_turn_conditioning` reads the least-turn row whose tilts are
    capped at 0.05 rad (`mate/value.rs`).
- **The rest of the count difference** is coverage, not verdicts:
  - rows that refuse at the reach now stop earlier;
  - rows keyed to the least ε run here and stood down on main;
  - 28 tests fail on main at 1.37e-12 (rows it pins at 1e-12), so their
    decisions are cut short there.
- **Failures in these runs.** Head at the default ε: `revolve_axis_gaps`
  (N1, refused at the reach, awaiting the ruling). At both ε:
  `review_copy_out_1::three_dual_interval_bodies_copy_out_to_their_interval_builds`,
  a stack overflow that main shows too. It passes at CI's
  `RUST_MIN_STACK=8388608`, so it is local only. In the full ci-profile
  runs, `enclosure_mints` is red on main and filed
  (`work/splice/held-gained-located-and-the-named-mints-test-was-not-told.md`).

## Hosted run

**Run 50441565163, head `20ff6a4ca`.** Every red here was fixed in
`6f6995510` except main's own:
- lint: the ci-filter selftest. geom-core's optional test-utils edge was
  removed.
- tools: the tess-meter probe gets an in-reach cone.
- python: the `test_validate` child at ε 1e-12.
- kernel: the frustum row at 1e-6; the kink (N1, awaiting the ruling);
  four fast-set rows over the bar, moved to the slow set.
- `enclosure_mints` is main's red.
- slow set: 12 reds.
  - Mine: revalue ×3 and `thin_far_rows`, re-pinned.
  - Main's: `offer_rows::every_withdrawn_tolerance_stays_withdrawn`,
    plus seven rows red in main's nightly 50394791717 (default shards):
    `raw_door_census`, `a_pierce_held_in_a_curved_face`,
    `a_plane_through_a_cones_apex` ×3, `bisector_nodes`, `square_search`.

**Run 50454838302, head `6f6995510`.**
- Green: python (1085 tests), tools, test (app), demos (tour + wild),
  mesh meter, corrupt input, sym instrument, interval, viewer, step
  fixtures, closure.
- lint: red at `python lint (ruff)`, E741 in this PR's
  `mutants.py`. Fixed in `0c6b4a09e`.
- test (kernel), steps 1–12 green.
  - Step 13 (default ε): `enclosure_mints` (main's, filed) and the kink
    row (N1). The kink's message read as if 1.47e6 m were the length,
    when it is the length less the reach: the apex is about 4.0e6 m out,
    past 2.533e6 m. The message now names the excess as that
    (`c6b9defa8`).
  - Step 15 (1e-6, least): `enclosure_mints` at both ε, and at the
    least ε `certify::tests::d2_the_mint_arithmetic_is_pinned_in_bits`
    and `d2_iso_move_is_unbounded_in_the_anchor_offset`. Those two are
    this PR's: the door reads the reach at the band it is handed, and
    the d2 fixture certifies under its own band (zero 1e-9 at every ε),
    while the rows predicted the refusal from the run's reach. Fixed in
    `366ef26eb`; green at default, 1e-6 and least.
  - Steps 17–19 green.
- demos (tour walk at the least ε): the bottle's wall 3 moved to
  `SplineCrossingUnsettled { why: Floor }`. This is main's: main
  `02e8b146d` alone moves it the same way at its own 1e-12 row
  (built and run locally), and so does `20ff6a4ca`, which was green
  here, once merged with that main. Main holds it as
  `work/splice/main-red-klein-wall-3-refuses-spline-crossing-unsettled-floor-at-1e-12.md`
  (the orchestrator bisected it to PR 9446).
- slow set: 8 reds of 668. The four rows this PR re-pinned (revalue ×3,
  `thin_far_rows`) pass. None of the eight is this PR's:
  - `offer_rows::every_withdrawn_tolerance_stays_withdrawn`, filed in green;
  - `a_plane_through_a_cones_apex` ×3, `a_pierce_held_in_a_curved_face`,
    `bisector_nodes` and `square_search`, all red in main's nightly
    50394791717;
  - `tier_gate::every_corpus_import_passes_the_shared_gate` (TAIL_TURBINE
    refuses at entity #170, not at edge #217). Main `02e8b146d` fails it
    identically when run locally. Filed:
    `work/green/main-red-tier-gate-tail-turbine-refuses-at-an-unprojected-spline-end.md`.
**Run 50468450071, head `e9944423f`** (main merged again).
- Green: python, tools, mesh meter, corrupt input, sym instrument,
  demos (tour + wild), viewer, step fixtures, interval.
- lint: red at the doc gate's rustdoc pass. A doc link in this PR's
  `test_utils::pinned_red` named `crate::least_eps`, which is both a
  function and a module. Fixed in `db00225b3`: it links the function.
- test (app): `refusal_concision_at_rest` rendered the reach refusal in
  78 words, over 75, after `c6b9defa8` named the excess. Fixed in
  `db00225b3`: "longer by X m than the run's rounding reach of R m",
  74 words.
- test (kernel), steps 1–12 and 17–19 green. Steps 13 and 15 hold only
  main's `enclosure_mints` (at every ε) and the N1 kink row at the
  default ε. The d2 rows pass.
- demos (tour walk at the least ε): main's wall 3, as above.
- slow set: 8 reds of 668, the same eight main's rows as run
  50454838302's.


🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01EdpJs4u2dbk4DiZ5NB1vpa

## Fix pass 1

Answers both reviews of `1050bbf5a` (brief `admission-floor-fix-1.md`).
The held points are left as they stand: the door's criterion for a
reading between two carriers, the recourse text against
`[tolerance.recourse]`, and N1's statement and the door's order against
the cone unit. The door's decision and its recourse text are unchanged.

### Rows that were keyed to 1e-12 (item 1)

The sweep for the class was by shape, not by file. Patterns, with hits
and in-class sites:

| pattern | hits | in class |
|---|---|---|
| `(1e-12,` (a tuple keyed by ε) | 121 | 4: `verbs_cylsph_opening` pad guard, `a_ringed_wall…` pad guard, `near_tangent_census_edge_face_lane` ×2 |
| `^\s*1e-12,$` (a table field) | 80 | 52: `ladder_rows` ×50, the tour's `PINNED`, `tangent_arc_near_a_full_turn` |
| string literals holding 1e-12 | 80 | 6: `shell_general_door`, `encl_curved_loft_shell`, `germ_sphere_torus_placements` ×2, `m5_pr7_ssi` stand-down texts ×2 |
| `CAD_TOLERANCE_EPS` (a child handed 1e-12 runs at 1e-9) | 124 | 3: profile `common/mod.rs`, `germ…` ×2 |
| comparisons against 1e-12 (`eps > 1e-12`, …) | 5 | 2: `wire_loft_end_profile_lift`, `a_coaxial_kiss_along_a_circle` |
| `.github`, `scripts`, `.config` | 42 | 0 |
| float match arms `1e-12 =>` | 9 | 6: `m5_pr7_ssi` ×4, `chart_incidence` ×2 |
| `ENV_EPS` child spawns | 1 | 1: topo `splitting/classify.rs` |
| `k-eps-[0-9e` regexes | 1 | 1: `nightly.yml` (its class lacked `.`) |
| `1e-12\]`, `\[1e-12,`, `"1e-9" =>`, `.config/nextest*.toml`, pins near `pinned_red::row` | 92, 19, 20, 16, 3 | 0 (explicit bands, migrated arms, comments) |

Each in-class site is keyed by row (`test_utils::eps_row` or
`least_eps()`), and where it pinned a measured value that value was
measured again at 1.37e-12:

- `ladder_rows`' `REFUSING`, keyed by row; `arc_held_rows`' `REFUSING`
  lost its 61 duplicates and gains `the_refusing_list_names_each_pose_once`.
  Two least `f64` poses ("two in one plane", 1e6, θ 0.3 and 5.0) were
  never measured at 1.37e-12; measured, they refuse as
  `curve_pair_pose_extreme`.
- `chart_incidence`: least boundaries 9 and 13.
- `m5_pr7_ssi`: least sample ranges, loop d = 1 `5190..5510` (5349
  measured), d ≠ 1 `5730..6090` (5909), arc `1280..1360` (1319).
- `tangent_arc_near_a_full_turn`: the least list as measured.
- `verbs_cylsph_opening`'s transversal pad guard: 1.9e-10 at the least ε
  (widest measured pad 4.54e-11).
- `a_ringed_wall_divided_by_a_carried_chord`: 5.3e-12 at the least ε,
  four times the widest pad measured there (1.3050e-12; the row ran
  10707 s at 1.37e-12 and passed).
- the tour's `PINNED` least row, measured at 1.37e-12: the certifiable
  box's bound and web move in their last digits (the real and cut plates'
  bits are the 1e-9 row's).
- `verbs_cylsph_opening::a_ball_scraping_the_wall_refuses_at_the_section_pass`:
  at the least ε the oval builds in the direct pose, on main (`eb7d6574d`,
  run at 1.37e-12) as here, so the row asserts that it builds there; the
  re-posed twin still refuses with the R-loop refusal here. Main's run
  stopped on the direct pose, so main's twin is not read.
- `near_circular_sections`' two rod rows pinned the leading digit of a
  margin that is `4.9·ε` or `7.34·ε`, which at 1e-12 was the multiple's
  own digit; at 1.37e-12 the margin prints `6.708e-12` and `1.006e-11`,
  so the row now pins the digit printed at the run's ε. At the least ε the
  turned 100 m rod's fifth tilt builds (13 of 56 sites refuse, not 14).
- Main's rows added since the last merge and keyed to 1e-12 are keyed by
  row and measured at 1.37e-12: profile `common::grid_a_half_turn`
  (the half-turn class takes 69 incoming and 93 outgoing grid-A entries
  and refuses 75 authorings at the least ε, against main's 23, 35 and 27
  at 1e-12: its chord threshold `2000/reach` is 0.576 here, 0.394 there,
  about 33° of a half turn against 23°), and with it the censuses of
  `review_fillet_overrun_nearest_fit_r1_probes` (348, 2103, 545, 0, 27)
  and `_r2_probes` (545, 2130, 348); `fillet_radius_at_anchor`'s grid A
  (3023, 2801, 222) and line×arc (246, 228, 18) rows and their typed-back
  refusals (92 and 9, all in the half-turn class); the profile README's
  two angles (0.045° at 1e-9, 33° at the least ε); `fillet_centre`'s four 1e-12-only rows; `fillet_run_fit`'s
  arc-tip row (it validates at the least ε, so it is pinned at 1e-6
  alone); `fillet_stored_tangency`'s count (46 at the least ε, main's 47
  at 1e-12) and `GOLDEN_LEAST`; sweep `a_lens_cell_wide_past_its_ball`'s
  pinned red (at the least ε the same predicate on keyed edge 7v1,
  enclosure to 2.66e-12).
- `mesh` `chords::the_schedule_is_the_same_whichever_side_asks_first`
  asks at δ 1e-4 at the least ε (1e-5 elsewhere) and `expect`s where it
  returned bare; `chords::the_circles_phase_against_the_cuts…` reads the
  pair at d 1e-4 at the least ε as well (the pair at 1e-5 does not build
  there), its approach band `2·d`; `asm4_split_inline`'s 2.0 is only at the least ε (0.5
  at the others).

### The family rows read the sites' own formulas (item 2)

Section 2 above is rewritten for this pass. In addition:

- **Mutants.** r1's `h·1.000001` in the sphere gap, r2's `near + ρ·1e-9`
  and r2's `off + |q|·1e-9` in `off_the_tube` are each red, in
  `each_site_reads_its_exact_pose`: integer poses, exact in `f64` and in
  `Interval`, read through the sites' generic formulas. A mutant applied
  to both lanes moves both ends together, so the spread alone does not
  see it (the family row alone passes under r2's near mutant); the
  exact-pose anchors are what pin the formulas.
- **The composed frames' read-back** stays printed, not held: 33.11 u·D
  at effort 200, over two chains, where the frames' own term is 91–99
  u·D. The README has no sentence on readings composed over two chains:
  that is an open point, and no README text is added for it here.
- **Stored extents anywhere in the box.** Each family is also read,
  printed, on `in_the_box` draws: the held rows' lengths five times over
  (radii up to a kilometre), each point uniform in the box shrunk by the
  draw's lengths, half the draws pushed to its faces and corners, and
  each family's worst draw logged. At effort 200 and the least ε the
  worst is 18.92 u·D (`circle_torus_meridian`), then 17.74
  (`sphere_torus_gap`, `cone_apex_torus`), 13.01, 11.82, 8.28 and 7.09:
  every worst draw is two near-opposite corners with small radii, under
  the corner rows' worst (21.43). The draws' angle is drawn on the unit
  disc and normalized, not through `cos`/`sin`, so no system `libm` call
  enters the harness.
- **The eleventh site**, `Window::along_b` (`window.rs:417`, hand charges
  16ε and 2ε|m|), has no family: filed as
  `work/oneround/window-along-b-skew-term-has-no-admission-family.md`.

### The reach door, pinned (items 3–5)

- **Order.** `every_certification_door_asks_the_reach_after_the_box`
  (geom-brep) and topo's
  `review_m4_pr2_transform::an_extreme_scale_image_is_the_session_boxs_to_refuse`
  both pin it.
- **The boundary.** `the_reach_is_read_at_its_edge_and_in_its_band`
  reads lengths at 1 ± a few ulps of the reach and inside its band.
- **The kinds.** The kinds row gains the spindle torus's minor radius,
  the ellipse's second semi-axis and the spiric's offset as `Offset`.
- **Moved bodies.** A moved body's face and edge carriers are asked
  where the motion places them: topo `in_session_box_at` reads each
  face's surface and each certified edge's carrier through the motion,
  and `in_session_box` asks the edges at the validate gate.
  `ValidationError::PastRoundingReach` gains `edge: Option<EdgeKey>`.
  Rows: `an_edges_carrier_carried_past_the_reach_is_refused_naming_the_edge`
  and `a_faces_carrier_carried_past_the_reach_by_a_move_is_refused`; the
  latter also carries the body 2 km, out of the box, and holds the box's
  refusal alone, at the move and at the validate gate (the order, in the
  reach rows as well as in `review_m4_pr2_transform`).
  r2's 3 km circle does not build through an extrude at the least ε (the
  cylinder's rung-3 bound, about 1.2e-11, against a band about 2e-11
  wide, builds only radii to about a tenth of the reach), so these
  rows re-carry a unit box's edge and face past the reach directly.
- **Non-finite lengths.** The trace: the datum checks do refuse them,
  by name. Topo's tier 3 check 1 refuses a plane whose origin is no
  number as `PoisonedSurfaceDatum` (pinned by
  `check_1_names_the_analytic_datum_that_describes_no_locus`), and at
  certify the box's cover refuses a carrier it cannot read
  (`Unknown::NonFinite`) before the reach is asked. A first version of
  this pass refused them at the door and took that refusal from check 1
  (the row went red); the door leaves them to those checks again, as main
  did. At `Interval`, a finite length whose enclosure straddles the reach
  is refused as past it; a point `f64` margin inside the band, or an
  enclosure wholly inside it, is admitted. Row:
  `a_length_not_shown_within_the_reach_is_refused_as_past_it`.
- **Mutants**, each built and run at the default and the least ε, on
  geom-core, geom-brep and topo's reach rows:

| mutant | default ε | least ε |
|---|---|---|
| D2a the reach ×1.4 | red (5): `a_length_not_shown_within_the_reach_is_refused_as_past_it`, `every_carrier_kinds_stored_lengths_are_asked_against_the_reach`, `the_reach_is_read_at_its_edge_and_in_its_band`, `a_faces_carrier_carried_past_the_reach_by_a_move_is_refused`, `an_edges_carrier_carried_past_the_reach_is_refused_naming_the_edge` | red (5): `a_length_not_shown_within_the_reach_is_refused_as_past_it`, `every_carrier_kinds_stored_lengths_are_asked_against_the_reach`, `the_reach_is_read_at_its_edge_and_in_its_band`, `a_faces_carrier_carried_past_the_reach_by_a_move_is_refused`, `an_edges_carrier_carried_past_the_reach_is_refused_naming_the_edge` |
| D2b the reach ×1.5 | red (5): `a_length_not_shown_within_the_reach_is_refused_as_past_it`, `every_carrier_kinds_stored_lengths_are_asked_against_the_reach`, `the_reach_is_read_at_its_edge_and_in_its_band`, `a_faces_carrier_carried_past_the_reach_by_a_move_is_refused`, `an_edges_carrier_carried_past_the_reach_is_refused_naming_the_edge` | red (5): `a_length_not_shown_within_the_reach_is_refused_as_past_it`, `every_carrier_kinds_stored_lengths_are_asked_against_the_reach`, `the_reach_is_read_at_its_edge_and_in_its_band`, `a_faces_carrier_carried_past_the_reach_by_a_move_is_refused`, `an_edges_carrier_carried_past_the_reach_is_refused_naming_the_edge` |
| D3 an in-band length refused | red (1): `the_reach_is_read_at_its_edge_and_in_its_band` | red (1): `the_reach_is_read_at_its_edge_and_in_its_band` |
| N1 the finite filter dropped (a poisoned datum asked at the door) | red (2): `a_length_not_shown_within_the_reach_is_refused_as_past_it`, `check_1_names_the_analytic_datum_that_describes_no_locus` | red (2): the same two |
| N2 an enclosure straddling the reach admitted | red (1): `a_length_not_shown_within_the_reach_is_refused_as_past_it` | red (1): `a_length_not_shown_within_the_reach_is_refused_as_past_it` |
| O1 certify asks the reach before the box | red (1): `every_certification_door_asks_the_reach_after_the_box` | red (1): `every_certification_door_asks_the_reach_after_the_box` |
| O2 certify never asks the reach | red (1): `every_certification_door_asks_the_reach_after_the_box` | red (1): `every_certification_door_asks_the_reach_after_the_box` |
| S1 the spindle's minor radius unread | red (1): `every_carrier_kinds_stored_lengths_are_asked_against_the_reach` | red (1): `every_carrier_kinds_stored_lengths_are_asked_against_the_reach` |
| S3 the spiric's offset unread | red (1): `every_carrier_kinds_stored_lengths_are_asked_against_the_reach` | red (1): `every_carrier_kinds_stored_lengths_are_asked_against_the_reach` |
| S4 the ellipse's second semi-axis unread | red (1): `every_carrier_kinds_stored_lengths_are_asked_against_the_reach` | red (1): `every_carrier_kinds_stored_lengths_are_asked_against_the_reach` |
| E3 `eps_admitting_length` off by 2× | red (1): `the_eps_a_length_names_is_the_one_whose_reach_holds_it` | red (1): `the_eps_a_length_names_is_the_one_whose_reach_holds_it` |
| T1 topo's validate gate never asks | red (1): `an_edges_carrier_carried_past_the_reach_is_refused_naming_the_edge` | red (5): `a_seamless_frustum_band_does_not_hold_its_apex`, `an_edges_carrier_carried_past_the_reach_is_refused_naming_the_edge`, `a_sign_is_read_off_the_exact_volume_not_its_rounding`, `an_inside_out_slab_just_past_the_band_is_refused`, `the_census_gate_reads_a_shell_role_as_the_classification_does` |
| T2 topo's move never asks | red (2): `a_faces_carrier_carried_past_the_reach_by_a_move_is_refused`, `an_edges_carrier_carried_past_the_reach_is_refused_naming_the_edge` | red (3): `a_faces_carrier_carried_past_the_reach_by_a_move_is_refused`, `a_seamless_frustum_band_does_not_hold_its_apex`, `an_edges_carrier_carried_past_the_reach_is_refused_naming_the_edge` |
| T3 topo's gate asks the reach before the box | red (2): `a_faces_carrier_carried_past_the_reach_by_a_move_is_refused`, `an_extreme_scale_image_is_the_session_boxs_to_refuse` | red (2): the same two |
| T3b topo's move asks the reach before the box | red (1): `a_faces_carrier_carried_past_the_reach_by_a_move_is_refused` | red (1): the same |
| R2 the move asks the stored, unmoved surface | red (1): `a_faces_carrier_carried_past_the_reach_by_a_move_is_refused` | red (1): `a_faces_carrier_carried_past_the_reach_by_a_move_is_refused` |
| I4a the move asks the stored, unmoved edge | red (1): `an_edges_carrier_carried_past_the_reach_is_refused_naming_the_edge` | red (1): `an_edges_carrier_carried_past_the_reach_is_refused_naming_the_edge` |
| I4b edges never asked | red (1): `an_edges_carrier_carried_past_the_reach_is_refused_naming_the_edge` | red (1): `an_edges_carrier_carried_past_the_reach_is_refused_naming_the_edge` |

  Every mutant is red at both ε. The one survivor the brief leaves, S2,
  is left. The script is `mutants3.py` beside this file; the default
  set is truncated at six names per cell in its own log. Tier 3's
  `check_1_names_the_analytic_datum_that_describes_no_locus` was red on
  the clean tree in the first batch (the door's first non-finite refusal,
  above), so it is left out of the other cells. With the filter back, the
  clean tree passes every row of the filter at both ε, and N1 was run
  again against it.

### Disclosed and filed (items 6, 7)

- The door reads the reach of the band it is handed, not the run's:
  `work/oneround/the-reach-door-reads-the-reach-of-the-band-it-is-handed.md`.
- Splines and approximated surfaces list no stored lengths; an
  approximated offset (`SurfaceDescription::Offset { base: NURBS, d }`)
  stores `d`:
  `work/oneround/splines-and-approx-surfaces-list-no-stored-lengths.md`.
  `stored_lengths.rs`'s module doc now cites that row in place of its
  claim that the control net is the cover's hull.
- `step-import`'s `tier_gate` reads an interpretation ε of 1e-12, below
  the floor: `work/oneround/step-import-tier-gate-reads-an-interpretation-eps-below-the-floor.md`.

### Docs (items 8, 10)

- The kink row matches the filed defect's text whole ("the unified
  conventional residual at sample … definitely exceeds the tolerance
  band", and not `PastRoundingReach`), so the edge door's reach
  refusal cannot pass as it. Sections 4 and "What newly refuses" now
  say the row is pinned and green at the default ε, and that at the
  least ε it says nothing about the door.
- Section 1: the reach halved (5.07e6 → 2.53e6 m at 1e-9); the floor
  grew 6.93×.
- Readers of the reach that predate this unit, and now refuse at half
  main's lever:
  - the least turn (`rigid_motion.rs`, `TurnError::IllConditioned`
    where the lever passes the reach);
  - `mate/value.rs`'s lever refusal (`LeverRefusal::PastRoundingReach`);
  - `replace_face.rs`'s spline foot, posed against the run's reach
    (`geom::one_foot`);
  - profile's `fillet_half_turn` (new on main since the last merge):
    the two legs' roundings, `2·arm/|u₁ + u₂|`, against the run's reach.
    At the least ε it refuses below a chord of about 0.58 where main at
    1e-12 refused below about 0.39. Four profile rows meet it at the least
    ε and are pinned to the typed `NearHalfTurn` there:
    `path_differential`'s `line_by_arc_carrier_fillet_matches_loopbuilder_fillet_corner`
    and `the_advance_gate_discards_the_root_at_the_incoming_anchor` (chord
    0.425; they stand down), `path_property::the_new_arc_carrier_gates_decide_outside_the_band`
    (its other assertions stand), and `fillet_centre::the_coincident_carrier_recourse_is_followed_to_a_build`
    (the halving chain ends near a half turn).
  Their own rows pass at the default ε, 1e-6 and the least ε on this
  head (the topo, geom-core and editor-core runs below); the least turn's
  `least_turn_conditioning` decisions fell by 28 in the differential
  above.
- The two doc comments that said the reach is asked before the box now
  say after (`certify.rs`'s `CertifyError::PastRoundingReach`, topo
  `validate.rs`'s `ValidationError::PastRoundingReach`).
- The geom-core README's stored-lengths list now names the semi-axes,
  the spiric's stand-off, plane and line origins, and that an arc-held
  conic is asked its anchor's distance alone.
- `rigid_motion.rs`'s "16u·D" sentence is scoped to one motion about the
  box's centre and cites the composed frames' 91–99 u·D.

### Stand-downs and loosened pins at the least ε (item 11)

Every `the_offer_stands_down` row keeps its other assertions at the
least ε, and asserts the "tighten the tolerance" text present exactly
when the offer stands (below ε_min the offer is withheld, D4 ¶4, and the
ending reads "no tolerance a run admits decides this"). By site, what
still holds at the least ε, and what turns:

| site | holds at the least ε | turns at the least ε |
|---|---|---|
| topo `sector_shape.rs` | rung `Straight` | tighten text absent at both corners |
| topo `sectors.rs` (three rows) | decision, predicate, subject, lever, no "declare"; the decided-zero arm and the in-band margin text | the "if … intended, tighten" clause and the offer value absent |
| topo `vtxfac.rs` | the escalation, no kernel-defect ending | tighten text absent |
| topo `contain.rs` | decision `Loop(Boundary)`, `Escalation::Margin` | tighten text absent |
| topo `review_m3_pr3_pil` | three rows' decision, escalation, margin, ending | tighten text absent |
| topo `props_sphere_cap_door` | the census of undecided distances | tighten text absent |
| profile `review_fillet_recourse_arm_r1_probes` | `FilletOffsetLineCircle`, the no-corner recourse | the tighten clause absent |
| sweep `blend/mod.rs` | decision, source, lever, subject of all three | the second-order offer absent |
| sweep `recourse_roster` (three rows) | levers, markers, subjects, no "declare" | tighten clause and offer value absent |
| sweep `contact_edge_must_carry` | variant, site, predicate, margin in band, recourse | the tighten text absent |
| sweep `a_plane_near_a_needle_cones_apex` | three poses' variants, decisions, levers, margins | tighten text absent |
| sweep `verbs_sphsph_opening` | the escalation, the lever past tangency, the decided-zero arm, the crossing pair builds | the offer absent |
| sweep `blend_recourse_followability` | the escalation, recourse, no "declare", the clear and larger-size levers | the offer is not followed (there is none) |
| geom-brep `dihedral.rs` (three rows) | rung `Arm`, the collapsed-arm block, every `("dihedral_arm", extent)` quote | the wedge quote reads `dihedral_arm` (no offered band) |
| geom `radius.rs` | markers, subjects, stage prefixes, the lever | tighten clause and offer absent |

Other pins loosened or left at the least ε:

- `analytic_image_rows.rs:1051`'s `assert_eq!(levers, 0)` stays: its
  comment gives the reason. The one in-band reading (600 m out) was in
  band only at 1e-12; at the least ε it is decided, as at 1e-9 and 1e-6,
  so the lever's half reads nothing at any admitted ε, and the zero is
  pinned so that a reading coming into band says so.
- `chords.rs`'s bare `return` became an `expect`, at δ 1e-4 at the
  least ε.
- `asm4_split_inline`'s 0.5 → 2.0 holds only at the least ε, as measured
  there; the other ε keep 0.5.

### Style (item 12)

Done: PastReach's and the validation error's field docs name their
fields; the module headers no longer say the box never reads stored
terms; the `stored_lengths` count is asserted (at most four). Left,
with reasons:

- the reach's three spellings (`rounding_reach`, `Tol::rounding_reach`,
  the band's) are three callers' entry points, each read by its own
  callers;
- `band_row` re-enumerates the rows that `eps_row` names, because it
  keys a band, not the run;
- k-lint's and `ci-filter.py`'s prose still say 1e-12 in places that
  describe history;
- `census.rs:22810`, `d2_past_the_reach`'s 0.5·reach, and the doors'
  hand-written kinds list are left as they read: each is a row's own
  choice of pose, and changing them moves no verdict.

### The hosted slow-set job of the last head

Job 155819224802 (head `1050bbf5a`, the slow set at the default ε) has
14 reds. Eight are the rows the earlier hosted runs of this PR already
traced to main (`tier_gate`'s corpus import, `a_pierce_held_in_a_curved_face`,
`a_plane_through_a_cones_apex` ×3, `bisector_nodes`, `offer_rows`'
withdrawn offer, `square_search`). The other six are not in the earlier
jobs' sets, and each is red on main's tip `6629bfb3b` as well, run locally:

- `torus_ring_rows` ×3: the winding's verdict record per run, the same
  counts on main and on this head (14691840, 11441280, 14362560 against
  the pins 13323840, 10333440, 13007040). Counting only the records that
  are not `session_box_stored_reach` gives the same counts on this head,
  so the reach decision is not in them.
- `revalue_corpus`: `boss_union_apart_to_its_parting` (main 2629 against
  its 2626; this head 2715 against the PR's 2697), `plate_param_apart_to_its_parting`
  (main 3348 against 3345; this head 3460 against 3445), and
  `cut_cylinder`'s pinned red (main compares 2569 under the in-step move,
  this head 2615). Main drifted three decisions past its own pins. The
  rest of this head's difference is this PR's (71 decisions on
  `boss_union` when its pin was set, 86 now; this pass adds edge asks at
  the gate), not measured further. The pins are left as they are: they
  are red on main.

### Runs

Local, on this pass's head before the closing merge of main (debug, `-P ci`):

- `geom-core`, `geom-brep`, `topo` whole: 9988 of 9988 at the default ε
  and at 1e-6; 9987 of 9988 at the least ε, the one red (`sectors`'
  lever-arm row) fixed and re-run green.
- Every row of every edited module (1093 rows across ten packages, slow
  rows included): at the default ε and at 1e-6,
  `verbs_cylsph_opening::a_ball_scraping_the_wall_refuses_at_the_section_pass`
  is red (the direct pose builds the oval), and it is red the same way on
  main's tip `6629bfb3b` at the default ε, run there; at 1e-6 also
  `m5_pr7_ssi::a_branch_beside_a_close_crossing_is_sampled_by_its_own_curvature`,
  red on `6629bfb3b` at 1e-6 with the same message.
  At the least ε every red was a count keyed to main's 1e-12 and is
  re-measured above; the re-pinned rows were re-run green at all three ε.
  Not finished at the least ε: `verbs_cylsph_opening`'s
  `a_torus_operand_passes_the_pair_gate_and_builds` and
  `a_transversal_pose_builds_in_both_poses` (stopped past 40 minutes
  each), and `cylinder_sphere_frame::*` (left out: past 49 minutes, and
  their guard is keyed at 1e-9 alone). The ringed wall's least row ran
  alone: 10707 s, passed.
- The family rows at effort 200, at the least ε and at the default ε.
- The mutant batch (items 3–5): every mutant red at both ε.
- `cargo clippy --workspace --all-targets --all-features -D warnings`:
  clean. `cargo fmt --all`: clean. `scripts/run-gates.sh`: every gate OK.
  `scripts/check-python-lint.py` with ruff 0.16.1: OK.
  `scripts/work.py lint`: ok (one warning, not this PR's).
  `scripts/check-slow-set-names.py --members` over the ten edited
  packages: no dead entry among them.
  `scripts/doc-gate.sh --workspace-pass`: red only in `viewer` (five
  unresolved links: `pane/create.rs`, `pane/graph.rs`,
  `pane/properties.rs`, `app.rs`), which this PR does not touch.
