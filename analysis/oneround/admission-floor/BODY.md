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
  door admits, as far out as the door admits each with the radii its own
  carrier keeps: a torus's `R + r`, a sphere's radius, none for a cone's
  apex.
- `in_the_box` puts them anywhere the door admits them, half of them
  pushed out to its faces, edges and corners, with radii up to the
  box's half-extent.
- A family states its lengths for a box of a kilometre and the harness
  scales them to the box the door reads, so at the default ε the radii
  run to 731 km. The worst held reading at one draw effort is 21.52 u·D
  of the budget's 32, at the default ε.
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

Every family row passes at the three ε rows (fast-set effort). geom-brep's and topo's are in the slow set (4.3–4.7 s and 1.3–1.6 s, ci profile, local); profile's, 0.38–0.43 s here, is well under the bar on the gate's machine.

Printed and not held, at the corners:

- the ray reach's incidence and rise: both divide by the carrier's
  radius, and the site keeps its charge;
- the meridian's deviation: it divides by R − r, outside the rule's
  form, and its site keeps its charge;
- ruled cylinders: the site keeps its `bare-rounding: re-pose` charges.

The ray×torus quartic of `solid_contain` has no family here; it is filed
as `work/oneround/the-ray-torus-quartic-readings-have-no-admission-family.md`.

## 3. The stored-extent refusal

- **The criterion.** `geom::StoredExtent` (`crates/geom/src/cover/stored.rs`)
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
  - Recourse: "draw the piece nearer the origin, with shorter radii" (the
    radii only for a point that keeps some, so not for a plane's or a
    line's origin); "or loosen the tolerance, as a last resort; this refusal may indicate a
    kernel bug worth reporting" (`[tolerance.recourse]`). The words stay
    within the 75-word standard on every route
    (`refusal_concision_at_rest`).
  - `eps_admitting_extent` names the ε whose bound holds the extent, and
    the sentence prints it rounded up, so a run at the ε as printed reads
    the extent.
- **Order.** The doors ask the box first and the extent only after it,
  so a body past the box keeps the box's refusal.
- **Rows at the door** (`crates/geom-brep/src/session_box.rs`):
  - each kind's point with each of its radii at 1% past and inside the
    bound, the radii summed along an axis, and a line's origin farthest
    along each axis in turn;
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
  366 km to about 650 km; past that main refuses too.
- **At the least ε**, the tour and the wild corpus lose nothing. The
  suites and probes lose arcs of radius over about 500 m, slabs whose
  planes are anchored 5 km out, and round bodies inside the box whose
  place along an axis and radius sum past 1 km.
- **Slender cones cut through their axis** were refused at both, and the
  first count missed them because its probes cut nothing: a section held
  each of its rulings at the apex. It now holds each at the wall, as main's
  bodies need: a tank of radius 10 m tapering 0.1 mm over 10 m halves at
  1e-9, and a column of radius 0.5 m tapering 2 mm over 5 m at the least ε.
  The sweep of every place the kernel makes a carrier is in `COUNT.md`. It
  found one more, the importer's line between two planes, now stored in the
  box; and one left as it is because no body that main finishes needs it,
  a slender cone's ellipse
  (`work/conic/a-slender-cones-ellipse-is-held-at-its-vertex-by-the-apex.md`).
- **Slender cones from STEP files** were refused at both, through the
  seam line the importer anchored at the apex. The importer now stores
  such a line in the session box, at a point its surfaces alone fix
  (`step-import`'s `anchored_by_its_surfaces`), so a second round trip prints what
  the first did. Of 588 seamed frusta it imports 465 at 1e-9 (main 389) and
  261 at the least ε (main 183). Main alone imports one at 1e-9 and two at
  the least ε, each lost to rounding at the size of ε; `COUNT.md` has where
  that costs more.

### For the body, under "What it costs"

At ε = 1 nm nothing in the test suites, the tour or the wild corpus is
refused except four rows written to try a carrier 1,000 km out. In
between, an arc of radius 366 km to about 650 km is newly refused; past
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
| a spindle 30 m across and 60 m long, its side an arc of radius 37.5 m, its middle 980 m out | 1,040 m |
| a wedge of a 60 m ball, or of a like spindle, wholly inside 990 m | 1,020 to 1,050 m |
| a lens 60 m across with an inner side of radius 78 m, touching the box | 1,130 m |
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

A suite told to run at an ε the kernel refuses would fall back to the
default ε and pass. So nextest runs `scripts/admitted-eps.py` before the
tests of every run (`.config/nextest.toml`), and it stops one whose
`CAD_TOLERANCE_EPS` is no number or lies below the least ε. `cargo test`,
the Python tests and the demos do not start from that file and are not
covered.

Every 1e-12 row and job moved to it. Goldens and pins that moved:

- `m10_6_accounting_1e-12.txt` became `m10_6_accounting_least.txt`,
  re-blessed. `perf12_census_1e-12.txt` became
  `perf12_census_least.txt`, unchanged.
- `m10_6_certifying_keys.txt` was re-blessed: it gains
  `SessionBoxRead::StoredReach`. The vectors less those rows alone give
  main's four keys.
- The steep ellipse at `k = 60` stops on another census read than at
  1e-12 (`PierceCurveClear` for `PierceSpanStraddle`), and
  `revalue_boss_union`, pinned red at 1e-12, passes at the least ε, so
  its pin is at 1e-6 alone.
- Decision-count pins gain the new decision's records: EXTRUDE_LOG
  905→929, INSTANCE_LOG 1→7, asm2a 1→7 (direct_total 1012→1036), drive
  482→517, m10_8 520→544, finish boxed 5→6, and the nested-part log
  `1 + 2·(INSTANCE_LOG − 1)`.
- Least-ε pins: asm2b's digest; `fillet_stored_tangency`'s count 28→27
  and `GOLDEN_LEAST`; the chord schedule's pin at δ 1e-5; the tilted
  sphere pair's pinned-red order; `arc_held_rows`'s `REFUSING` table,
  rekeyed by band (242 entries, each pose named once by a row); the far-walls pins; the tongue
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
- The fast-set bar: sixteen of main's rows over 0.25 s, in files this PR edits, join `.config/nextest.toml`'s slow set: four by the hosted runner's reading, twelve by this container's, scaled to the runner's speed.
- geom-core's own `test_support::at_the_frame_cost_band` reads
  `.config/least-eps` directly. A test-utils edge from geom-core would
  put test-utils in the python seed set, which `ci-filter.py
  --selftest` forbids.
- Offer rows stand down at the least ε through
  `test_utils::the_offer_stands_down`, because every in-band offer
  there is withheld.

## Mutants

Script: `analysis/oneround/admission-floor/mutants4.py`. Each was applied,
built, and run at 1e-9 and the least ε over the door's rows. The clean tree
passes; each mutant is red at both ε. "In-band refused", "straddle
admitted", the two class ones, the last-resort one and the last ten rows
were run on `60c2e7827d`, after the door's undecided margin moved into one
function; the rest on `c11e6f26e8`.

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
| the refusal names its ε from the margin's nearer end; from its opposite sign; rounded to the nearest | `the_eps_a_refusal_names_reads_the_whole_extent` |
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
| one recourse for every kind | `the_recourse_names_radii_only_where_the_point_keeps_some` |
| the point's `z` unread; its `y` unread | `every_carrier_kinds_stored_extent_is_asked_against_the_scaled_box` |
| the gate asks no face | `a_face_alone_past_the_scaled_box_is_refused_by_the_gate` |
| the ray's clearance off by a millionth | `the_ray_reach_reads_its_exact_pose` |
| the circle's foot miss off by 1e-9 of its foot | `the_circle_foot_miss_reads_its_exact_pose` |
| the circle–torus offset, the meridian's tilt term, the ruled discriminant's radius, each off by 1e-9 of itself | `each_site_reads_its_exact_pose` |
| a plane–cone ruling held at the apex | the six rows of `a_slender_cone_halved_through_its_axis`: the tank's and the tube's four at 1e-9, the column's two at the least ε |
| the node's rays parted at `t = 0` | `every_plane_cone_pose_lists_its_components` (1e-9) |
| the importer's plane–plane line held at the world origin's foot | `a_big_block_with_a_skew_corner_cut_imports` (at the least ε) |

The door that asks each length alone (the approved text's first form) is
red on the family row `every_family_holds_its_reading_within_the_floor_at_the_diagonal`.

## Per-decision differential against main

**Measured on an earlier head of this PR**, whose door asked each stored
length alone against the run's reach; the constant, the reach and every
reader of them are as they are now. It has not been run again since the
door asks each point's extent. What today's door refuses, against main, is
section 4's count, which was taken on it. The later door
refuses no less than that one, save a cone's apex, which it does not ask: a
point it admits lies within `R/2√3` along each axis, so within `R/2` of the
centre, and the radii it admits are under `R`. It refuses more, an arc of
radius 366 km at 1e-9 among them.

The meter (`analysis/oneround/verdict-use/apply-meter.py`) ran on main `55017e23b` and on that head. It covered topo, sweep, editor-core and
step-import under the ci profile, at the default ε and at 1.37e-12. Main
admits 1.37e-12 (its ε_min is 2.0e-13), so the least-ε columns compare
the same tolerance.

| | main | head |
|---|---|---|
| default ε: decisions | 208 497 468 | 210 608 886 |
| default ε: Indeterminate | 2 469 040 | 2 469 079 |
| least ε: decisions | 217 633 929 | 220 003 730 |
| least ε: Indeterminate | 4 329 329 | 4 335 911 |

- **The new decision**, `SessionBoxRead::StoredReach` (its log then named
  it `session_box_stored_reach`), is 2 134 984 Positive
  and 2 Negative at the default ε, and 2 114 991 Positive and 45 Negative
  at the least ε. Each Negative is a refusal by that door.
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
    with the reach (`face_chart_and_signed_depth.rs`'s `meet`), so the input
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
- **Failures in these runs.** That head at the default ε: `revolve_axis_gaps`, a cone's far apex refused, which the door no longer asks. At both ε:
  `review_copy_out_1::three_dual_interval_bodies_copy_out_to_their_interval_builds`,
  a stack overflow that main shows too. It passes at CI's
  `RUST_MIN_STACK=8388608`, so it is local only. In the full ci-profile
  runs, `enclosure_mints` is red on main and filed
  (`work/splice/held-gained-located-and-the-named-mints-test-was-not-told.md`).

## Runs on the branch merged with main

Local, dev profile, `--profile ci`, whole workspace, 22,227 tests in the
fast set. Not hosted runs.

| ε | head | passed | red |
|---|---|---|---|
| 1e-9 | `010f168327` | 22,225 | two, both green since `3ef5bd35ea`: `session_box_reach`'s pin and the certifying keys' golden |
| 1e-6 | `3ef5bd35ea` | 22,225 | main's two one-band cover rows (`work/green/main-red-two-one-band-cover-rows-hold-a-flat-slack-at-1e-6.md`) |
| 1.37e-12 | `3ef5bd35ea` | 22,225 | `arcs_crossing_at_unequal_radii_never_read_no_contact`, whose pin named its decision by its old text; and one seed of `a_gap_of_twenty_zeros_reads_transverse_for_each_partner`, red on main alone on that seed (`work/green/main-red-a-torus-gap-of-twenty-zeros-reads-undecided-on-one-seed.md`) |

The rows edited since `010f168327` pass at 1e-9 on `3ef5bd35ea`, slow ones
included (58 of 58). With the profile pin re-aimed, all of profile's fast
set passes at the three ε (855 of 855). Clippy (whole workspace, all
targets, all features) and every gate are clean on `3ef5bd35ea`.

Before the merge, on main `d110898afe`: at `2e1984c8c7` the tour (104 of 104 at 1e-9, 103 at the least ε) and the wild corpus ran;
the tour's red there, the impeller's digest, main has too, and so with the six reds of 221 slow cone rows at 1e-9.

On `44813f8f4d`, which merges main `0e1abbc94e`: the whole fast set at
1e-9 is 22,433 of 22,433, and the fast rows of the files that both sides
changed are 3,017 of 3,017 at 1e-6 and at 1.37e-12. The rows that the
merge touched, slow ones included (390), leave these red:

- at every ε, `m10_bulge_interval`'s three splits at the nominal, main's
  (`work/green/main-red-three-m10-bulge-rows-miss-the-cylinder-axial-gates-decisions.md`);
- at 1e-6, two that are red on main alone with the same readings
  (`work/green/main-red-a-cone-apex-chord-row-refuses-otherwise-at-1e-6.md`,
  `work/green/main-red-the-spline-past-the-seam-row-holds-a-flat-slack-at-1e-6.md`);
- at 1.37e-12, two pins of `near_circular_sections`, whose margins are
  re-aimed since as measured; the file passes at the three ε (11 of 11).

The whole step-import set, slow rows included, passes on that merge with the
importer's line stored where its surfaces alone fix it, at 1e-9 and 1.37e-12
(552 of 552); at 1e-6 one row is red, and red on main alone
(`work/green/main-red-a-section-edge-in-either-sense-misses-its-volume-pad-at-1e-6.md`).
The same on `53017dd329`, after the change below.

**The slow set's decision counts, on `eacb689e54`.** The stored extent's
bound now enters the margin as the band's own width
(`Band::stored_extent_width`), a literal at `Sym`, where an `f64` allowance
was an unknown. So the decision re-values with the scale, as the session
box's does: topo's interior witness keeps 1652 decisions (1616) with 117
opaque, as before. The washers of
`a_revolves_latitude_identity_is_symbolic_without_a_registration` read 590
and 896 numeric (570 and 872), one ask for each certification of an edge.
Both rows pass at the three ε, and the fast sets of geom-core, geom-brep,
topo, step-import and sweep at 1e-9 (14,671 of 14,671). Red there at every
ε, and on main:

- eight rows of `revalue_corpus`, whose `ContactRead` margins do not
  re-value (main's row
  `work/embedsmooth/revalue-declared-tangency-reads-a-contacts-touch-that-does-not-re-value.md`,
  with the table of the eight);
- `sym_9_the_drive_writes_the_ladders_receipt`, its symbolic count 1574
  for 1638.

On `b2cf6aaf74`, which merges the pins the slow set found at the least ε,
the slow and fast rows of the six files they are in pass at 1e-9 and at
1.37e-12 (64 of 64).

## The rows keyed to 1e-12, and what stands down

The door asks each stored point's extent against the scaled box (section
3). An earlier form asked each stored length alone against the run's
rounding reach; nothing of it is left but the names, which are filed
(`work/oneround/the-stored-extent-doors-names-still-say-reach.md`).

### Rows that were keyed to 1e-12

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

### The family rows read the sites' own formulas

In addition to section 2:

- **Exact poses.** Every site a family calls has one, exact in `f64` and
  in `Interval`: geom-brep's `each_site_reads_its_exact_pose` (the gaps,
  the tube, the cones, the circle–torus axes, the meridian's deviation,
  the ruled discriminant), topo's `the_ray_reach_reads_its_exact_pose`
  and profile's `the_circle_foot_miss_reads_its_exact_pose`.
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
- **The eleventh site**, `Window::along_b` (`curve_pair/pose/window.rs`, hand charges
  16ε and 2ε|m|), has no family: filed as
  `work/oneround/window-along-b-skew-term-has-no-admission-family.md`.

### Disclosed and filed

- The door reads the reach of the band it is handed, not the run's:
  `work/oneround/the-reach-door-reads-the-reach-of-the-band-it-is-handed.md`.
- Splines and approximated surfaces list no stored lengths; an
  approximated offset (`SurfaceDescription::Offset { base: NURBS, d }`)
  stores `d`:
  `work/oneround/splines-and-approx-surfaces-list-no-stored-lengths.md`.
  `cover/stored.rs`'s module doc now cites that row in place of its
  claim that the control net is the cover's hull.
- `step-import`'s `tier_gate` reads an interpretation ε of 1e-12, below
  the floor: `work/oneround/step-import-tier-gate-reads-an-interpretation-eps-below-the-floor.md`.

### Docs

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
  Their own rows pass at the default ε, 1e-6 and the least ε; the least turn's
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

### Stand-downs and loosened pins at the least ε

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

The line these rows print is `NOT ASKED (row): the tolerance it offers`,
not `SKIPPED`, since the rest of each runs.

Other pins loosened or left at the least ε. Main reads the same in each
case where its reading is given:

- `topo/src/validate.rs` (the ring-nesting row, "in the spiric's band"):
  either of two predicates may name the undecided point,
  `ContainRead::SpiricOn` or the clearance's own
  `ContainRead::SpiricClear`. Its margin is 1.358e-11, just inside the
  escalate edge.
- `topo/src/census.rs` (a point near an arc's end): accepts a point
  decided on the arc, at the least ε and at 1e-6, where the other ε read
  the end undecided.
- `profile/src/seg.rs` (`unequal_radii_want`): the larger pair is pinned
  to a typed refusal, `circle_side`, where 1e-12 read one crossing.
- `topo/src/rim_wedge.rs` (the shallow corner at θ 1): pinned to
  `EdgeKindUnread` at all three gaps, where the other ε read the turn.
- `sweep/tests/verbs_germarms2_interval.rs`: the skew pose's insertion may
  be refused one step earlier, at the carrier's incidence on its line
  chart, and the row returns there.
- `sweep/tests/tilted_sphere_pair.rs`: δ 1e-5 is pinned red (its circle's
  one turn is read 1.249e-11 short), and the row on the split at the
  pole's joint pins the same refusal and stands down. The work item it
  names now says so.
- `sweep/tests/session_box_reach.rs`: four rows state the door's refusal
  where a body in the box stores a carrier past it (a spindle, two wedges,
  a lens and a dome); each builds at the default ε.
- The volume guards of the spline-chorded unions (`differential::guard_at`,
  seven tables) and the witness search's cell bar (`cells_at_1_1`) were
  looked up by 1e-12 and so were absent at the least ε. Both are keyed by
  row, measured at 1.37e-12, and fail at a row their table lacks.

- `analytic_image_rows.rs`'s `assert_eq!(levers, 0)` stays: its
  comment gives the reason. The one in-band reading (600 m out) was in
  band only at 1e-12; at the least ε it is decided, as at 1e-9 and 1e-6,
  so the lever's half reads nothing at any admitted ε, and the zero is
  pinned so that a reading coming into band says so.
- `chords.rs`'s bare `return` became an `expect`, at δ 1e-4 at the
  least ε.
- `asm4_split_inline`'s 0.5 → 2.0 holds only at the least ε, as measured
  there; the other ε keep 0.5.

### Style

Done: PastReach's and the validation error's field docs name their
fields; the module headers no longer say the box never reads stored
terms. Left,
with reasons:

- the reach's three spellings (`rounding_reach`, `Tol::rounding_reach`,
  the band's) are three callers' entry points, each read by its own
  callers;
- `band_row` re-enumerates the rows that `eps_row` names, because it
  keys a band, not the run;
- k-lint's and `ci-filter.py`'s prose still say 1e-12 in places that
  describe history;
- a row's pose in `census.rs`, `d2_past_the_reach`'s 0.5·reach, and the doors'
  hand-written kinds list are left as they read: each is a row's own
  choice of pose, and changing them moves no verdict.
