---
id: site-rounding-charges-owed-a-re-posing
kind: issue
title: The rounding charges the run-owns-rounding lane could not re-pose: each a quotient by a vanishing quantity or a squared form, owed a pose or a distance form
status: open
opened: 2026-11-02
priority: P1
cost: H
refs: [8299, 6329, 7523]
---


Filed by PR 6380 (`onehome/run-owns-rounding`), which builds the run's
admission rule (`geom_core::tolerance::admissible`) and deletes the
charges of the coordinates' floor (the short-chain charge in
`solid_contain`'s vertex gap, the coordinates' share of
`ring_path::resolution`, which now reads only a reading's own spread
about its first point). Under
`crates/geom-core/README.md`, "Float rounding", a charge that exists
because its formula is ill-conditioned is re-posed, not deleted. These
were not re-posed there; each stays, and each production file holding
one is a `re-pose` or `pose` row (or holds those words) of `scripts/gates/bare-rounding-sites.tsv`
(which counts bare `f64::EPSILON` / `UNIT_ROUNDOFF`, `rounding_charge(`
calls and `Rounded` paths). Every such row's file is named below; a
re-posing that empties a file lowers or drops its row in the same change.

## Quotients by a vanishing quantity (a pose decided first)

- `topo::vertex_section`, `read_sections`: the vertex's offset over the
  section's `sin ψ` (`Rounded::quotient`), attributed by
  `validate::resolved` at its `ε/K` share. Reading the headroom there
  instead offers the kernel's rounding as the user's lever at
  `ψ ≈ 0.1·K·u/ε` (sweep `a_vertex_on_a_grazing_plane`'s
  `a_reading_through_a_vanishing_sine_offers_no_lever` and
  `an_unresolved_section_reading_keeps_the_offsets_verdict`), so
  `validate::resolved` keeps its share until this is posed. Since PR 6376
  the quotient goes through `Rounded::divisor()`: a sine that does not
  clear its own bound leaves the offset's verdict standing (Ev's PR 4812
  rule). Re-pose it as a tangency pose decided before any division; do
  not remove `divisor()` without that.
- The charges PR 6376 routed through one home each:
  `Rounded::{room, toward_zero, divisor}` (`geom_core::running`), read by
  `vertex_section::read_sections`, `section_cert::ruling`'s `shrunk`,
  `pair_section::gap` and `solid_contain`'s `charged`. Each re-posing
  deletes one helper's site. `ruling`'s `before` is band-derived, not a
  rounding charge.
- `topo::census`, `gap_from_ends` / `reach_from_end`: a quotient by a
  decided sine, charged as it reads; the pierce and the span readings
  beside them are re-posed and charge nothing. These two are not
  re-posable by reading them plainly
  (`a-quotient-by-a-decided-sine-rounds-past-the-floor-on-the-definite-arm`).
- `topo::solid_contain`: the ray–plane crossing's `slack`, over
  `denom` (a near-grazing ray), the wall roots' `over_root_slope`, and the
  torus roots' slack.
- `geom_brep::curve_face::conic_quadric`, `ellipse_torus`, `circle_torus`,
  `reduce` (harmonic rungs): the form's noise (`geom::ConicPoly::noise`)
  over its per-metre rate.
- `geom_brep::curve_face::pose` (the first-harmonic lane, moved there
  from `conic_quadric`): `fn conic_quadric`'s circle × sphere extremes
  charged the frame's defect (`lo`/`hi.with_charge(h.frame_error)`),
  and `lane`'s first-harmonic extremes, each within the harmonics'
  noise plus the second harmonic's amplitude (`extreme`).
- `geom_brep::pair_section::gap` (`e_r1`, `e_r2` over `rho`) and
  `pair_section::ruling` (`tilt`). Two crossing cylinders' charge there is
  sized by how far off their common perpendicular's foot stands, and is
  needed near parallel: the foot is good to a roundoff of that distance,
  which divides by the axes' sine. It stood off its axis by up to 2e-8 m at
  a sine of 1e-8 between axes 1 m apart, and 7e-8 m at 1e-6 in a box of
  300 m (300 poses each, against exact arithmetic). The ruled side's
  region reading takes both that foot and the gap: a meeting's place along
  the ruling comes of the gap, from a frame that stands at the foot. So past
  the parallel band it is the foot's rounding that it can refuse by. A
  re-posing would read the meetings from a point of the axis near the
  region.

## Squared forms and cancelling sums (a distance form, or the Interval lane)

- `topo::cell_region`, `CHART_ROUNDING` (named so on 2026-12-24; it was read
  through `ADMISSION_FLOOR` before): how far off its trim a spline face's
  station is held, for the rounding of the trim's cuts at `f64`. Read at
  `Interval` the door needs none, which is EMBED's
  `a-spline-faces-door-is-placed-past-a-floor-because-it-reads-at-f64`.
- `geom_brep::implicit`: `sample_rounding`'s squares over `2r` (its
  point's far-centre share is below, under "Not this row"), and the
  harmonic machinery's `noise` (`conic_residual_harmonics`,
  `conic_torus_form`, `CEILING_PAD`), which the arc enclosure's
  Bernstein bound reads; the residual is the squared form, so a distance
  form changes the enclosure's function.
- `geom_brep::pair_section::ruling`'s cone side (`RuledCone`: the
  coefficients' `charges`, `axis_distance`'s quotient, the clearance
  ceiling's, `Form::slack`) and `pair_section::cones`' one site: the
  same debt `topo::boolean::section_cert::ruling` carried, which
  retired when topo's section certificate moved its cone pairs onto the
  section value (`sectcone`, the section certificate's cone-pair unit).
  The re-posing is the cone sweep's: a distance form for the cone's
  clearance, the ruling's quadratic read in a frame at its foot.
- `geom::curves::conic::polynomial` (`re-pose,far-centre`; the one
  polynomial along a conic, PR 9150): the running bounds a coefficient
  carries from its formation (`Position::height`'s compensated constant
  and its pair, `Position::squared_distance`'s dots), the evaluation's
  (`ConicPoly::jet_at`, `half_angle_rounded`), the first degree's
  (`extremes_rounded`'s swing and sum, and about an anchor a short
  chain's charge of the swing at the phase's reach), and
  `split_second`'s amplitude: each a squared or cancelling form's
  rounding, carried, owed the distance form (a degree-two reading
  posed as a distance about the point it is decided at). Its
  whole-turn readings' slack (`ConicPoly::noise`, read by
  `range_over_turn`, `derivative_bound` and `sup` over harmonics
  re-expanded about the centre) is a `far-centre` charge, below.
- `geom::curves::conic` (`far-centre`): beside `running_point` (below),
  the running offsets and sines (`running_offsets`, `running_sin_cos`,
  `transcendental`'s ulp per sine), which the polynomial's jets read;
  `transcendental`'s ulp is the libm's own and owes nothing, the offsets'
  differences wait with `running_point`.
- `geom_brep::curve_pair::pose` and `pose::window`
  (`pose`'s sites are the gate's row for it; its line router's two
  world-origin mints are scheduled by
  `work/onecopy/the-line-router-charges-its-margins-with-world-origin-noise.md`,
  and `window`'s polynomials read locally since PR 6525),
  `geom_brep::half_angle`,
  `geom_brep::chart_singularity`, `topo::sector_shape`.
- `geom_brep::curve_pair::pose::Range::rootless` (PR 10651): whether two
  circles, or a line and a circle, pass each other at their nearest by more
  than the rounding of their radii. At the band there is no answer yet: a
  lens thinner than the zero can be metres long, and is then two crossings
  away from the touch, while a touch drawn exact is stored as a lens of its
  rounding, whose roots stand micrometres off. A decision at the band needs
  the touch as a fact that the sketch states.
- `geom_brep::curve_pair::pose::Level::jet_at`: the level `X²/A² + Y²/B² − 1`
  is read exact by `pose::window` and by the coplanar subdivision. It
  charges nothing, but it is the same debt: it divides by the squared
  semi-axes, so its rounding as a length grows with the aspect, which
  the admission rule does not cover. Measured under PR 7221 at 0.77
  (height) and 1.5 (level times `L`) zero bands on the far needle; the
  thin far `b` pose is unbuilt; PR 6565's touch arm reads the same jet.
  Whether a definite verdict goes wrong at an admitted (ε, K) is not
  known without a probe. So it has its own row at P1:
  `the-windows-level-jet-is-read-exact-where-its-rounding-grows-with-the-aspect`.
- `geom_brep::props::curved::require_turn_read`: a sign of an exact norm
  of two cancelling tangents, which a charge holds off zero; owed a
  decision at the band, levered.
- `mesh::sizing::sphere_face_widest_cos`: the widest latitude's cosine
  read as `√(1 − s²)` from its sine `s`, which cancels at a cap near a
  pole (`s → 1`). It charges nothing and is a sizing first guess (the
  certificate decides, and the correction refines), so no verdict
  rests on it; owed the cosine read from the latitude itself, or
  `√((1 − s)(1 + s))`. Found by PR 9026's review (its NOTE 9).

## The gate's other production rows (each a charge or a pose read at rounding)

- ~~`editor-core::resolve::pick` (`t_span`, `early_out_margin`,
  `crossing`, `quotient`, `triple_bound`): a ray–triangle crossing's
  error bounds, Shewchuk-style; owed the crossing posed as an orientation
  decided at the band.~~ Re-posed by PR 7928 (`vgeom/pick-band`): the
  graze decided at the band, the edges' orientations as if exact, the
  order a margined verdict at `K·ε`; the rows are gone from the gate.
- `editor-core::mate::value::chain_turns` (`pose`): gimbal lock read as
  `cos β > √u`; owed a decision at the band.
- `mesh::chart_table` (`SingularPoint::passed_by`) (`pose`): a point
  past a singular row that ends the chart's domain (a sphere's pole),
  read a few ulps past the row's `|v|`.
- `mesh::cert::rounding_allowance`: the verdict's own rounding.
- `geom_brep::edge_nurbs::kernel_limit_ending`: a message's "kernel
  limit" arm, read at a width of a few ulps of the extent.
- `geom_brep::extent::turn_lever`: the axial offset's rounding.
- `geom_brep::intersect` (`plane_cone_section`'s gap and axis charges,
  `pair_bound`'s seam).
- `geom_brep::ssi::certify::frame_direction` (`FRAME_ROUNDING`, `pose`):
  a frame direction lifted to an enclosure is read at its midpoint where
  each component is at most 16 ulps wide, and refused as a family past
  that; owed with the midpoint read itself. The ring composite's
  reading of it is gone (2026-11-21, the search's limb 2 reads through
  the edge certificate's enclosure-valued reader); the chart tube's
  partner form (`chart_partner_form`) is its one reader now.
- `geom_brep::carrier_image::resolution` (`RESOLUTION_ULPS`, `re-pose`):
  a wall image's foot is settled, and its miss asks no knot, within 64
  ulps of the wall point's largest coordinate; owed the projection's
  acceptance posed at the wall's own scale
  (`work/sectarms/the-wall-images-foot-resolution-counts-ulps-at-the-walls-point.md`,
  which records what goes red without it).
- `geom_brep::pair_section::spline_implicit::bracket`,
  `pair_section::torus` (`decide`, `sphere_gap`),
  `pair_section::torus_arms` (`square_pose`, `square_folds`).
- `profile::sugar::offset_circles`: the least lever, at `LEVER_ULPS`.
- `topo::boolean::boxes::sphere_reach`, `topo::boolean::circle_roots`
  (`conic_off_plane`, `harmonic_crossing`),
  `topo::splitting::section_loops::conics_clear` (deleted by PR 7436;
  the nesting reads `curve_pair::meet`).
- `topo::injective::few_ulps`, `topo::separation::image`'s slop,
  `topo::props::rounding_bound` (deleted: a dual's role is its base's
  read), `topo::props::quad_lane::end_slack`.
- `topo::cover::holds_points` (`re-pose`): whether a face's cover holds
  its stored vertices, decided on the nearest distance moved toward zero
  by a short chain's charge at the point's distance from the origin plus
  the cover's far distance (`geom_core::running::distance_toward_zero`).
  Added by PR 7262 (the turn lever) at its delta review's ruling V2,
  after a brick 1e6 from the origin at ε 1e-12 read a plane face's cover
  as missing a vertex by rounding, and the reader panicked. So charged,
  a vertex is held when the cover stands off it by up to the band plus
  the charge (16 half-ulps of `|p| + far`, about `1.8e-15 · (|p| + far)`:
  at ε 1e-12 it passes ε from about 560 units out, and is about 3ε at the
  session box's corner), and the bound from above may be short by as
  much. Owed: the
  cover read in a frame at the face (its balls' centres and its boxes
  relative to a point of it), so the distance is posed well-conditioned
  and the charge can go.

## Not this row

- `geom_brep::carrier_resolution` and `profile::seg::resolution_headroom`
  (with `BelowSceneResolution`), which guard a carrier stored far from the
  arc it serves: they wait on
  `work/oneround/a-conics-point-is-evaluated-from-its-far-centre-not-its-vertex.md`.
- The gate's `far-centre` rows, which wait on the same row:
  `topo::ring_path` (`resolution`'s spread about the reading's own point,
  and `path_resolution`'s conic arcs through `carrier_resolution`),
  `topo::chord_join` (`carrier_resolution` on a section pin),
  `geom_brep::curve_pair::pose`'s `one_curve_gap` (its conics' stored
  semi-axes; `pose`'s row is `re-pose,far-centre`),
  `geom_brep::implicit::sample_rounding`'s point term `|C₀| + speed_hi`
  (a conic point summed from its stored centre and semi-axes; the row is
  `re-pose,far-centre`), `geom::curves::conic`'s `running_point`
  (the same evaluation, `Rounded`), and `geom::curves::conic::polynomial`'s
  whole-turn slack (`ConicPoly::noise` over the harmonics `harmonics()`
  re-expands about the centre, read by `range_over_turn`,
  `derivative_bound`, `sup` and every whole-turn reader in `geom_brep`;
  `work/conic/` holds that reading's own row).
- `geom_brep::ssi::compensated` (`exact-arith`) and
  `editor-core::test_support` (`fixture`): not charges.
- `geom_core::one_line`'s charge (inside geom-core): its precision arm is
  reached only by spans of several kilometres at K = 10, past the box,
  and by a run whose K is near 1.

- 2026-11-03 — retired on main by the boxes cover refactor (PR merged
  before PR 6380's last merge of main), so dropped from this list and
  from the gate's rows: `geom::curves`'s spiric charges
  (`spiric_period_box`, `spiric_f_enclosed`) and
  `topo::splitting::containment::conic_arc_ball`'s `|C₀|` pad.

- 2026-11-08 — PR 6380's merge of main (2,450 commits behind) re-seeded
  the gate's rows. **Moved on main**, same charges, same schedule:
  `topo::boolean::{circle_roots, circle_torus, ellipse_torus}` are now
  `geom_brep::curve_face::{circle_roots, circle_torus, ellipse_torus}`;
  `geom_brep::edge_nurbs::kernel_limit_ending` is now
  `geom_brep::recourse::kernel_limit_ending`; `topo::sector_shape`'s
  `Rounded` difference is now `geom::frame::plane_offset_rounded`.
  **New on main since the gate was seeded**, each a `re-pose` row, owed
  the same re-posing as the squared and cancelling forms above:
  `topo::spline_trim` (`floor`, `blend`, `bezier_cells`, `Piece`: a
  spline enclosure's per-control rounding, carried by
  `geom_core::running::Tracked` and its doors),
  `geom_brep::pcurve_cache::spline_incidence`, `pcurve_cache` itself and
  `pcurve_cache::projected`, and one more site each in
  `curve_pair::pose`, `implicit` and `pair_section::spline_implicit`.
  These entered main before the gate did, so nothing ratcheted them.

- 2026-11-09 — the gate derives its doors from `geom_core::running`'s
  `pub` items (`onecopy/gate-blind-spots`), so the rows above now also
  count `direction_rounding`, `exact_vec`, `unit_defect`, `running::dot`
  and `cross`, `SHORT_CHAIN_ULPS` and `DIRECTION_UNITS`. The same charges
  are now seen through doors the hand-spelled list missed:
  `section_cert::ruling`, `implicit`, `pcurve_cache`, `props::curved`,
  `geom::frame`, `geom::curves::conic`, `topo::vertex_section` (its
  `direction_rounding` over the section's sine) and `conic_quadric::mod`
  (a `direction_rounding` term). **New row**: `topo::boolean::fan`
  (`pose`): `conditioned` reads `direction_rounding(arm)/s` against the
  band to decide whether two fans' crossing is read. That is rounding
  read as the zero of a pose, owed a decision at the band on `s` itself.
  The same lane swept `rounding_charge` terms that grow with distance
  from the world origin. Each hit is already scheduled, here or under
  the far-centre row: `curve_face::circle_torus`'s centre term
  (`(C − O) + (c − O) + R`, beside its harmonic rung), `implicit`'s
  `sample_rounding`, `profile::seg`'s `reach(q) + reach(centre)`, and
  `curve_pair::pose`'s `one_curve_gap`. `conic_conic`'s `noise` is filed
  as `work/onecopy/transverse-range-charges-the-global-height-with-world-origin-noise.md`.

## Slate triage (2026-11-08, ONEHOME split)

- Moved to ONEROUND (`work/oneround/`) by `git mv`, id and body unchanged. ONEHOME measured 78 budget points against 35 after PRs 6371 and 6380 landed, and split along its seams (`work/README.md` Track size): the rows on f64 rounding, levers and the consumed extent that PR 6380 and PR 6391 filed went to ONEROUND.

## The apex start's `gap_err` (2026-11-23, `oneround/readings-not-levers`)

`geom_brep::intersect`'s `apex_start` reads the plane's stand-off from
the cone's apex as `|δ̂| + e_δ` (the rounded gap's magnitude) over a
sine. Dropping `e_δ` passed every geom-brep test of the `ci` profile
when the unit first measured it. Two rows hold it now:
`pn_apex_tangent_generator::a_far_stated_grazing_plane_is_read_to_its_gaps_rounding`
(a needle cone, `α = 1e-4`, and its grazing plane stated 900 m from the
apex: the gap reads exactly zero and its rounding over `sin 2α` is
`3.5e-9 m`, in a band of `1e-9`) and
`pn_apex_pair_over_a_span::a_plane_through_the_apex_reads_its_reach_on_its_gaps_rounding`.
The term itself still goes with this row's re-posing of
`plane_cone_section`'s gap charge.

## A sweep for a tolerance inside the reading (2026-11-22, `oneround/readings-not-levers`)

Swept: every production `from_f64` of `band.zero()`, `band.escalate()`,
their ratio or `tol.eps()` (`scripts/gates/from-f64-sites.tsv`, 37
occurrences in 21 files), each followed to its use, for a band threshold
multiplied into (or used as the arm of) a reading decided in that same
band. Three have the shape, all precision-headroom gates this row
already holds: `profile::seg::resolution_headroom`,
`profile::sugar::offset_circles`' least lever, and
`topo::census::span_charge` (`pm_census_span_precision`, of the span
family above, not named there before; removed since with the span
family's re-posing). Four are near it and are
scheduled: `census::span_reach` (removed since, with `span_charge`) and
`pcurve_cache::incidence_at`'s
charge fraction (here), `pair_section::torus_arms::parallel_torus_arm`'s
neck (here, with `torus_arms`), and `curve_pair::pose::route`'s arm
`length + 2Kε`, a pinned `Lever::unsourced` of the sibling units. One
more has the shape and is this unit's own:
`topo::boolean::join::off_conic_slack`, `2ε·cot ψ`, the band's zero
scaled by a pure number and summed into the far row `travel` decides in
that band. It is no rounding charge but a stand-off of the sites, kept
as `decide_across`'s swing by the design (`docs/DESIGN-FORK-LOG.md` row
303) and removed by
`work/oneround/the-joins-sites-are-read-on-the-conic-so-the-travel-carries-no-swing.md`.
The rest are windows, brackets, pads and additive stand-offs. Not seen by
this pattern: a threshold that reaches a reading through a record field
or a helper's return (`ruling`'s `before`), and `f64`-typed arithmetic
that never passes `from_f64`.

Correction (2026-12-01, PR 7928's review): the struck pick bullet's
"graze decided at the band" is superseded; the pick decides no graze
(a ray meets a face at every slope, at a point of its triangle), and
the gate rows are gone all the same.

- 2026-12-06 — a re-pose for the torus's own charge (SPLICE, PR 8520's sweep). `geom_brep::implicit::conic_form_sup` charges the torus's degree-four `F` at `R⁴·ε` of its terms ("the torus's degree-four form cancels to `R⁴·ε`"; since PR 9167 the range over the turn of `ConicTorusForm`'s polynomial, its coefficients each charged). PR 8520 poses the curve and piece composites of the same form about a point `k` of the tube's core (`geom_core::spline::compose::TorusPose`). With `q = k + p`, `F = (C + 2k·p + |p|²)² + 4R²(p_z² − r²)`, `C = |k|² − R² − r²`. That is the same polynomial with no `R⁴` term, and on a span near the tube its terms are of size `R²r²`. A conic's harmonics about such a `k` (the conic's centre pushed to the core, where it is near the tube) would carry the charge at `R²r²·ε` instead. Not done there: `implicit.rs` is GERM's, and the charge is this row's.

## The track's main line (2026-12-11)

Ev on PR 8299 (2026-12-05): the principle stands (well conditioned, then
`f64` is exact and nothing charges, pads or estimates rounding), and a
charge goes with its site's re-posing. So this row is no longer the
residue of one lane: every site that holds a rounding bound at `f64` is
on it, re-priced P1 (a second treatment of rounding beside the ratified
one, entrenching as doors are built on it) and H.

Added to the list above:

- **The doors this track added to `geom_core::running` since 2026-11-19**
  (PRs 7145, 7221, 7652, 8247): they moved charges behind named doors
  where they should have been removed. The bare-rounding list rose from
  230 to 284 production sites over those units. No unit adds a door to
  `running` or moves a formula into one.
- **The conic readers of PR 7523's third decision**: readers of degree
  two and up "read a rounding bound at the point", and `geom` returns
  values with one. The README sentence of that PR (a conic is its stored
  point plus two vectors; its centre is a datum) is a re-posing and
  stands; the rounding bound read at the point is a site here unless Ev
  asks for that decision to be re-weighed (asked on PR 8299, 2026-12-11).
- **The charges PR 6380 kept "as amplification"** and the two a review
  restored, which were not put to Ev.
- **One sentence not audited**, from fork 270 (`f8cc36edf5`,
  2026-11-14): at the least turn's pole "the pose's band also reaches as
  far as the quotient's lever passes the run's rounding reach". It sizes
  a band by conditioning where no re-posing removes the singularity;
  offered to Ev on PR 8299 for a designers' read.

**Owed first: a census and a cut.** One read-only pass that lists every
site by the kind of re-posing it needs (a pose decided before a
division; a distance form in place of a squared one; a datum read at the
point of use), and cuts them into units by reader family. Each unit
counts what moves, and a class of valid bodies that newly refuses goes
to Ev before it lands.

## The census and the cut (2026-12-11)

Taken by a read-only lane; the files are on `oneround/reposing-census`
at `a2addf0122`, under `analysis/oneround/reposing-census/`: `sites.tsv`
(one row per site, with its disposition), `units.md` (the cut, each
unit's sites, re-posing, what moves and what could newly refuse),
`questions.md` (the sites no re-posing removes, as twelve design
questions) and `method.md` (the instruments and what they cannot see).
The counts are the lane's: 215 site rows over 510 occurrences, and 16
rows for `running`'s doors.

The units, in the order the cut gives them. A unit is filed as a row
when it is dispatched; until then it lives in `units.md`.

| unit | what | sites | cost | waits on |
|---|---|---|---|---|
| U0 | doors and readers nothing calls, and the door gate | 12 | E | filed: `uncalled-rounding-doors-readers-and-the-door-gate-are-deleted` |
| U1 | pads on well conditioned formulas | 60 | M | filed: `rounding-pads-on-well-conditioned-formulas-are-deleted` |
| U2 | spline control drift, `Tracked` | 49 | M | filed: `spline-control-drift-is-not-charged-and-tracked-is-retired` |
| U9 | span projection noise, with the `census.rs` sites of U1 and U5 | 17 + 3 | M | PR 8333 (it edits `census.rs`) |
| U4 | line against quadric, and rays | 27 | M | filed: `a-line-against-a-quadric-is-read-from-its-foot-and-charges-no-shift` |
| U3a | harmonic noise | 80 | H | Q5 (Q6 is answered: `a-stored-frame-is-read-as-its-rotation-and-nothing-measures-its-defect`) |
| U5 | vanishing sines, less `census.rs`'s two and `RuledCylinders`'s four | 19 | M | filed: `a-vanishing-sine-is-posed-at-the-band-before-any-division` |
| U6 | the pair section's gap, and the ruled cone and cylinders (with U5's four in `ruling.rs`) | 45 + 4 | H | U1 (both edit `pair_section`) |
| U11 | poses read at rounding | 13 | M | Q2, Q4 |
| U12 | the mesh certificate | 4 | M | filed: `the-mesh-certificate-reads-about-the-triangles-corner-and-charges-nothing` |
| U13 | the injective chart's slack | 25 | M | filed: `chart-turns-are-read-off-stored-ends-and-the-injective-slack-goes` |
| U14 | pcurve incidence | 20 | M | Q8 |
| U16 | mass properties | 10 | M | Q11 |
| U10 | profile arcs, and since PR 11024 (2026-12-25) `profile::seg`'s `span_excludes`, `arc_clear_of_carrier` and `end_clear_of_circle`, charged for arcs of 1e5 m and more, whose rows are red without them | 7 + 3 | M | filed: `a-profile-arc-is-read-from-its-far-centre-and-charges-the-rounding` |
| U3b | the torus walk | 35 | H | Q5 |
| U8 | the conic's running point, and carrier resolution | 26 | H | Q10 |
| U7 | the apex gap on a needle cone | 9 | M | Q1 |
| U15 | the SSI settle noise | 17 | M | Q9, Q12 |
| U17 | rigid motion | 9 | M | Q7 |

Twenty sites are no unit (not rounding, probes, the admission rule).

**The questions** (`questions.md`): Q1 a needle cone's apex gap; Q2 the
least turn's pole and the rounding reach (the fork-270 sentence above);
Q3 an offset circle that shrinks to a point; Q4 a cusp narrower than
the band; Q5 a torus walk's remainder, and the ellipse's harmonics; Q6
a stored frame's orthonormality defect (rounding, or a discrepancy of
the datum?); Q7 a rigid motion is never exactly rigid at `f64`; Q8 a
refinement stop's floor; Q9 a Newton settle target in world
coordinates; Q10 PR 7523's third decision; Q11 a volume sign read with
no `Interval` lane; Q12 an enclosure builder's own `f64` terms.
Designers weigh each before a unit it gates is built; Q2 and Q10 are
already offered to Ev on PR 8299.

**The doors** (`units.md`, "The doors"): deletable outright with their
units; `Rounded::step` and `Tracked::at_middle` each hold the only copy
of something that is not a charge and is re-spelled at its caller (U2);
`with_charge`, `widest_bound`, `weighted_bound`, `lower_end` and
`upper_end` carry a term that is not rounding and go when Q6 is
answered and their last caller is re-posed.

**Names above that have moved** (the census's corrections):
`kernel_limit_ending` is `recourse::kernel_limit_end`;
`section_cert::ruling`'s `shrunk` is gone; `end_slack` is in
`geom_brep::props::quad::rotational`; `over_root_slope` and `charged`
are in `curve_face::line_quadric`; `profile::seg::resolution_headroom`
does not wait on the far-centre row (closed by PR 7203; `Arc2` is a 2D
form of its own, U10); `pair_section::gap`'s list also holds
`turning`'s `toward_zero`; `geom::plane_offset_rounded` (the plain
`(q − origin)·n` with a first-order bound on its rounding, U5) has a
third reader the census does not list, `topo::splitting::classify`
(beside `vertex_section`'s two), found by `oneround/apex-gap`'s review.

**Rows on other slates that ask for a charge**, each re-framed by the
unit named and edited by it: `charttail`'s
`the-spline-chart-arms-read-an-uncharged-f64-cut` (U2); `cpair`'s
`the-curve-pair-line-line-crossing-is-read-from-the-carriers-origins-uncharged`
(closed as not wanted: `[simple.conditioned]` charges nothing at `f64`), `germ`'s
`the-line-cone-depth-charge-leaves-the-lead-and-cos2-rounding-uncharged`
and `inside`'s
`a-rays-root-rounding-reaches-its-order-but-not-its-trim-test-or-the-blocking-arms`
(U4); `embedwalk`'s
`the-depth-gaps-f64-rounding-is-of-the-pads-order-near-the-least-tolerance`
(no unit here: `walk` charges nothing, and its re-posing is its own);
`certread`'s `hand-written-ulp-pads-stand-in-for-interval-arithmetic`
(its production hits are sites of U13, U8 and U1).

## Q6 answered (2026-12-11): a stored frame is read as its rotation

Two designers agree, and the clause the question set against the
principle (PR 7323's "a reader that levers a frame charges these") was
never put to Ev: the unit
`a-stored-frame-is-read-as-its-rotation-and-nothing-measures-its-defect`
deletes `Frame::rounding`, the terms built on it and `Frame::square`.
Left by that answer, for the units named:

- **The harmonic unit (U3a):** `curve_face::pose::lane_first_as` puts
  the second harmonic's amplitude (`lane_noise(noise, A₂)`) in
  `Rounded.error`, and it rides into `widest_bound` and
  `weighted_bound`. It is a geometric range of the residual, not
  rounding, and is held as one (or dropped where `A₂` is decided Zero).
  It, not the frame share, is what keeps those two doors alive.
- **The rigid-motion question (Q7):** `measured_frame` decides to keep a
  product's bits or re-square it by reading `rounding_charge` margins at
  `f64`. One designer leans to re-squaring always; the other notes a
  no-op move would then change last bits. Weighed with Q7.
- **The SSI unit (U15):** `ssi::certify::frame_direction`
  (`FRAME_ROUNDING`) reads a lifted frame direction back at its
  midpoint: the same family, not examined.
- **Not a site, a gap:** a designer found no stored-form rule for a
  surface whose radius or slant reach passes the run's rounding reach
  (conics have the arc-held form; `rounding_reach` is read only by the
  least-turn mint). Unverified.

## Q5 in reconciliation (2026-12-11): what is agreed, and two sites it found

Two designers agree that no reader takes a VALUE from a whole-turn
harmonic expansion or from the torus's expanded quartic: values are read
at the point from a well conditioned form, and `conic_torus_jet`'s
charge is load-bearing until that re-posing lands (it is not a pad; the
pads unit is told). They differ on what the torus walk reads (the
quartic set up about a point of the core circle, or the distance to the
tube) and on a cell's remainder; a second round is running.

Sites it found that the census did not list, for the torus-walk unit
(U3b): `circle_torus::parallel_roots` forms
`(contour² − offset² − radius²)/(2·radius·offset)` and takes its `acos`,
charged `rounding/sin spread` (owed a half-angle form from products of
length differences; its vanishing sine is the tangent pose). And the
ellipse against a torus (`ellipse_torus::torus_walk_metered`) does not
read the jet at all: it reads the quartic's values off the harmonics
with `noise` (`work/germ/conic-doors-walk-their-taylor-terms-through-the-harmonics-noise.md`,
since fixed for the torus by PR 9167 and for the rest by PR 9591).

## After the first unit landed (2026-12-11, 20:58Z)

**PR 8987 (U0) is on main** (`af9b6b44ea`): the rounding doors and readers no production code called are deleted, with the `rounded-bound-reads` gate. Names this row cites above that are gone with it: `geom_brep::implicit::sample_rounding`, `conic_residual_harmonics`, `conic_residual_extremes`, `conic_arc_residual_range`, `torus_curvature_bound`, and `unit_defect`. What reads the conic harmonics now is `curve_face`'s conic root doors (`conic_sphere_harmonics`, `conic_cylinder_harmonics`, `circle_sphere_harmonic`), which are sites of the torus-walk question below.

**What the deleted gate registered and nothing now names by door:** the calls of `running`'s doors in `curve_pair::circle_roots`, `curve_face::pose`, `implicit`, `pcurve_cache` (`spline_incidence`, `spline_trim`), and `vertex_section`'s read of a `Rounded`'s `.error`. The bare-rounding gate counts them as sites of their files (its header says what it cannot see); each is in a unit of the cut or behind a question.

**Corrections to the census, from the units so far.**
- `Rounded::abs` keeps a production caller (`implicit::conic_cone_residual`, read by `curve_face::conic_quadric`); `running::euclidean` keeps `Tracked::net_drift` until the spline-drift unit retires it; `Tracked::rounding` has no reader and goes with that unit.
- `Rounded::{quotient, select_le_zero, divisor}`, `direction_rounding` and `validate::resolved_as` keep callers (the sine-pose lane's finding); `fan::conditioned` had a second caller in `join.rs`.
- `running::distance_toward_zero` is read by `topo::cover::holds_points`; the census's U8 ends that caller.
- U1 (pads, PR 9010): ten of the census's `d` sites are not pads. Each chain starts from a world-coordinate difference, then projects it and takes a norm (9 to 13 roundings at that difference's scale), against about 4.6 the admission floor covers at the box diagonal: `pair_section::torus::{sphere_gap, SphereTorusPose::decide}`'s coaxial tube, `ruling::RuledCylinders::{discriminant, discriminant_slope}`, `cones::against_sphere`, `cone_torus::apex_on_torus`, `curve_face::circle_torus::meridian`, `profile::seg::segment_clear_of_circle`, and `solid_contain`'s torus root slack and `reach_margin`'s incidence. They keep main's charge and are `world-difference-chains-exceed-the-admission-floor-at-the-diagonal` (`sphere_gap` reads the wrong side at the least ε without it). Three more are not pads either: `implicit::circle_sphere_harmonic`'s `lo`/`hi` chain (its bound is divided by the roots' vanishing slope `√(−lo·hi)` in `harmonic_roots_as`), `window::Window::along_b`'s `2ε·|m|` and skew terms (a conic parameter far from zero; the velocities' rounding at the semi-axes' scale), and `geom::carrier_speed`'s `DEFECT_ROUNDING` (a parameter unbounded by the box, read against a steep slope beside a near-pinch). The census's `b` sites `pair_section::farthest`, `pcurve_cache::patch::Patch::over`, `spline_implicit::bracket`'s `next_up` and `cells::Cells::near` are hand-written outward rounding of an `Interval` lane's bound, owed the computation at `Interval`. `pair_section::gap`'s far-centre group goes with U6, whose branches share its `Rounded`. `cones::against_sphere`'s swing is read across four rows, not two. The first eight of the ten, and `along_b`'s skew, have since lost their charges under the floor at the diagonal (that row's Closed section); `solid_contain`'s two are `solid-contains-torus-roots-and-reach-incidence-divide-by-what-may-vanish`.

**Q1 answered: a plane's stand-off from a point is its one posed reading.** Two designers agreed on their first reports. The census read the needle cone's apex gap as well conditioned over an ill conditioned sine; it is the reverse. `(apex − q)·n` with `q` far along the plane cancels terms the size of `|apex − q|`, so it loses digits exactly where the gap is decided, and its re-posing is already on main: `geom::plane_offset` on `Real::difference_dot` (PR 7411), which `intersect.rs` was never swept onto. Unit: `a-planes-stand-off-from-a-point-is-its-one-posed-reading-in-every-section-arm` (`oneround/apex-gap`, dispatched). **The class**, for every unit after it: a far-stated datum's offset spelled by hand, over a definite but small sine, is not a site with no re-posing; the offset is read through the door. Two other sites of the shape were found this week (a vertex on a grazing section plane; `torus_arms::{square_pose, square_folds}`'s fold drift) and the sine-pose lane is asked which reading each takes.

**Q5 (what a conic's walk against a torus reads): five rounds, converged to a trade.** Agreed: nothing reads a whole-turn expansion's value; the torus quartic is never expanded about the torus's centre; signs, roots and margins are in metres from the distance read at the point; a crossing too shallow to place is the tangent pose, decided first; the half-angle ladder leaves these doors; main answers carriers that wind round the tube today (measured by both on the crate), so the answer keeps them, and the distance bounded at second order is rejected by both. What is left is what the walk steps over a cell: the distance itself (one function, any torus) or the surface's own form about a point of the carrier (the fewest cells; two functions in step). The last report is awaited before it is stated for Ev. `conic_torus_jet`'s charge is load-bearing until the torus is re-posed, and no unit deletes it first.

**Q7 (a rigid motion from twelve numbers): round 2.** Three designers; after round 2 two of them meet on: the columns kept, no door from twelve numbers in production (STEP by `build_axes`, the editor's and viewer's frames a `RigidMotion` end to end), every product at a point scalar re-squared by one polar step with nothing measured. The third's round 2 is awaited.

**Q8 and Q9 (where an iteration stops at the spacing of floats): round 2.** Three designers meet on the stop (observed progress; no count of spacings) and on reading a refusal's reason from an enclosure; they differ on details in reconciliation.

**A question the census did not ask** (a designer's finding on Q7): `UnitVec3::measured` and its doors (`kept_or_squared`, `checked`, `held`, `stated`, `through_isometry`, `half_turned`) make the keep / square / poison decision on `rounding_charge` and `SQUARING_REACH` for one direction, at dozens of sites; and `topo::transform::map_carrier_stretched` reads the length `through_isometry` divided by, to rescale a line's parameter, span, chart image and pcurve rows. It is Q7's shape one dimension down and takes Q7's answer once that is settled, as a unit of its own.

**What a gate cannot see** (a designer's finding on Q9): a count of float spacings (`n · finest_at(x).width()`) is not an `EPSILON` multiple or a `running` door, so the bare-rounding gate has no row for `ssi/march.rs`. The unit that removes the counts says whether a pattern for the shape is worth a gate row.

## A thin wall's normal, read far along its axis (2026-12-11, `oneround/sine-pose`)

`geom_brep::implicit_gradient` reads a cylinder's normal at `p` as the
rejection of `p − o` from the axis, `o` the frame's stored origin. The
difference `p − o` rounds at `u·|p − o|`, and only its part square to
the axis, of length `r`, survives. So the normal's direction is known
only to about `u·|p − o|/r`, and `vertex_section`'s `sin ψ` (the cross of
the plane's normal with it) inherits that error over the sine.

Measured through the kernel (`implicit_gradient` and the cross norm, 20
points round the wall, each compared with an exact decimal evaluation
of the same `f64` inputs). Axis `(1, 2, 3)/√14`, origin
`(12.3, −45.6, 7.89)`, the vertex `L` along the axis from the origin,
the plane turned `ψ` along the ruling:

| `r` | `L` | `ψ` | worst relative error of `sin ψ` |
|---|---|---|---|
| 1 | 1 | 1e-7 | 3.0e-9 |
| 1e-2 | 500 | 5e-11 | 0.18 |
| 1e-3 | 500 | 5e-10 | 0.17 |
| 1e-3 | 100 | 3e-10 | 0.086 |

Owed: the normal read about the foot of `p` on the axis, with `p − o`
taken so its part along the axis does not round the rest. It is shared
by every reader of `implicit_gradient`, so the re-posing is not the
vertex section's alone.

## 2026-12-18: names PR 9015 changed

PR 9015 (`oneround/line-foot`) deletes `line_quadric::About`: every line
× wall, sphere and cone quadratic is read about the line's closest
approach (`Moved::nearest`), the edge door's wall and sphere included,
where they read the line's start. The wall's and the sphere's charges
(`Centred::charged`, `disc_bound`, the root slack, `over_root_slope`)
are deleted; the cone's is `line_quadric::ConeCharge` (`charged`,
`disc_bound`, `slack_at`), as on main. Read the citations above in those
terms.

- 2026-12-21 (SECTCONE U4, `sectcone/turn-lane-retires`): `topo::boolean::join::off_conic_slack` is gone: the join reads each site's orthogonal foot on its carrier, and no slack is charged.

## 2026-12-23 (SECTARMS): `pair_section::gap`

It is re-posed as a move in metres and holds no charge, no `turning` and
no `toward_zero`. The lines above that name it (the charges, `e_r1` and
`e_r2` over `rho`, and its share of U6) have no site left there.

## 2026-12-24: `one_curve_gap`'s charge cannot go while an ellipse is held on its arc

PR 9580's admission floor covers a gap between two conics held at their
centres. The stored extent bounds their radii, and the chain's own count,
`15.1u·(m_e + m_f) + 5u·g`, then fits the floor's `32·u·D`. It does not
cover an ellipse held on its arc: that one is asked its anchor alone
(`Ellipse::stored_extent`; `session_box.rs`'s row admits one with
semi-axes twice the bound), and production mints it
(`geom_brep::mapped::placed_ellipse`). Its offset to its constant rounds
at its semi-axis, which nothing bounds:
`the_one_curve_gap_holds_a_derived_centres_rounding` is a pair at 1e9 m
that the bare gap reads one and that stand over 1e-9 apart. So the charge
stays.

The charge itself can pass the band, which has its own row:
`the-one-curve-readings-charge-reads-one-far-ellipse-as-two-curves`.

What does not wait for either: a gap proven zero is one curve, with no
charge added (`pose::one_curve`).

## 2026-12-25: an open conic's two (PR 10418)

- `geom_brep::intersect::conic_arc`, `ConeTilt::parabolic` (class `pose`):
  whether `K` is an exact parabola's zero, read at `8u·m²`. A `K` left at its
  rounding gives a weight wider than a point at an enclosure, which a carrier
  does not hold.
- `geom::NurbsCurve3::cut_to` (`re-pose`): whether the end a spline is cut
  at (a chord's, or an imported edge's) is at one of its knots. A site that stated the knot it stands on would need none.
