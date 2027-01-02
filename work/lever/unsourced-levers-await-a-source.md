---
id: unsourced-levers-await-a-source
kind: issue
title: Lever arms that fit none of the three sources are pinned unsourced, awaiting Ev's ruling or a re-posing
status: open
opened: 2026-11-02
priority: P1
cost: H
pr: 7141
---


Found by the `onehome/one-extent` unit (2026-11-02), which typed every
lever arm (`geom_core::Lever`) and built each from one of the three
sources Ev ruled on (PR 6329, `crates/geom-core/README.md` "Float
rounding"): a read of the consumed extent, a curvature arm, the session
box; rates moved to the metric doors. These arms fit none. Each carries
a `// Unsourced lever: …` line at its call and is pinned per crate by
`scripts/gates/lever-sources.sh` (`lever-sources.counts`, pinned per
file: 63 references at the unit's merge). A fourth source is Ev's
call; otherwise each family is re-posed.

**1. A source exists, but reading it would move verdicts by rounding.**
The arm is the norm of a vector scaled to an extent, or a sum of
reads, where the honest read is the extent itself or their union:
- the sector and germ arms, read through one home,
  `topo::boolean::sectors::metering_arm` (and `departure_arm_lever`,
  which `sector_shape`, `splitting::insert`, `splitting::neighborhood`
  and `splitting::rules` call), and `leaned_lever` (an arm times a
  lean's sine); `census` wedge arm. The vector is a unit tangent times
  `edge_extent_inf`; its norm differs from the extent in the last bits;
- `boolean::vtxfac` `held_reads` (a ball about the runs' shortest arm,
  which can under-state the region) and `unglued_flat_sector`'s ball;
- sums of radii or reaches, whose union read is their `max`:
  `rim_wedge` `same_circle` (2), editor-core
  `checks::at_rest` `constant_pairing`, `eval::measure` `parallel` and
  `plane_round`, `mate::coset` and `mate::value` (2) (`Arm`, an f64
  sum), `geom_brep::curve_pair::pose` `route` (`length + e + e`);
- arc lengths, where the extent reads are diameters:
  `offset_axial` `corner_arms` circle case, `ring_path`
  `spline_crossings` arc piece, `curve_pair::pose` `line_line` and
  `line_conic`; `chord_join` `SectionOval.extent` (the larger half-width,
  short of the oval's ball); `chart_region` `hyp` (2,
  `√(reach² + r_max²)`).

- lengths read off a line's parameter span where the edge extent reads
  the end points' distance: `offset_axial` `corner_arms`' line,
  `boolean::reduce` `line_cone_roots` (`dir.norm()·|Δt|`).

**2. A tolerance or a rounding standing in for an arm** (re-pose, not
a lever): `validate` `resolved`, `boolean::join` `off_conic_slack`,
`dihedral` `wedge_reads_zero_at_the_arm` / `_offer` (`band.escalate()`),
`pcurves` joint room (`d − 2ε`), `intersect` `pn_apex_tangent_reach`,
`pn_apex_point_reach` and `pair_bound` far/near/offset (the plane's
apex distance plus its rounding; `levered_inv` differs in the last bit),
`fate` `sign` (a unit arm on a unit vector's length or a turn count).

**3. A length a caller hands in with no geometry behind it**:
`geom_brep::ssi` `SsiDomain::extent` (a `pub f64` field; its producers
in `pair_section` are geometric, its ~80 test literals are not):
`ssi::boundary`, `ssi::certify::tube_transversality` and its test twin,
`ssi::march::decide_transversality`, `ssi::section::decide_crossing`;
`ssi::march` `ssi_closure_tangent` (the marched polyline's length);
`boolean::trace` `ray_crossings` and its line piece (a ray length) and
`plane_misses` (distance from a plane's stored origin);
`census` `parallel_reading` (a line's parameter interval);
`ring_path` lead `Piece::Segment` (zero, a placeholder); editor-core
`trace` (2: a coordinate gap; a carrier size plus an offset);
`splitting::containment` `extent_from`'s edge balls (topo's own
`step_ball`/`carrier_ball`/`conic_arc_ball`), `solid_contain`
`carrier_roots` (`RuledFaceRegion::reach`, a topo boundary read),
`boolean::recl` corner ball.

**4. A carrier's stored term or a coefficient**: `pcurve_cache` focal
`beta` (a map coefficient), Villarceau `tilt` (its honest arm, the
Villarceau circle's radius, equals `R` only to the band), `unit_sign`
(2, a speed with no span), `spiric_chart_axis` (the chart's `R`);
`props::curved` `require_cone_circle` `off_axis` (a residual).

**5. `profile` (6)**: `seg` `sagitta`, `junction_reverses`,
`junction_turn`; `path` seam side and `resolve_fillet`; `sugar`
`arc_fillet_trims`. Each is a length of the consumed path (a chord, a
leg), an extent read in kind, but `profile` does not depend on
`geom_brep`, so it has no extent home to read through: whether it gets
one is a design call.

**2026-11-02 (orchestrator).** PR 6410 adds one pin while fixing main after PR 6387 (reads/holdings) collided with this change. In `topo::boolean::overlap::one_sense` (`bool_overlap_senses`), the cosine of two unit normals is levered at a unit arm. Its source is the faces' extent (the sine × extent reading), and the holdings lane owns that choice.

## Slate triage (2026-11-08, ONEHOME split)

- Moved to ONEROUND (`work/oneround/`) by `git mv`, id and body unchanged. ONEHOME measured 78 budget points against 35 after PRs 6371 and 6380 landed, and split along its seams (`work/README.md` Track size): the rows on f64 rounding, levers and the consumed extent that PR 6380 and PR 6391 filed went to ONEROUND.

## Read against main at pickup (2026-11-19, ONEROUND orchestrator)

From the two designers weighing this row for Ev, each item checked in the tree before it was written here.

- **The site list above is stale.** `rg 'Unsourced lever' crates` gives 66 markers, matching `lever-sources.counts`; the title's 74 and the body's 63 are both old. Gone: `splitting::containment` `extent_from`, `boolean::recl`'s corner ball, `checks::at_rest` `constant_pairing`, `unglued_flat_sector`. New and not listed: `star::order` (2), `star::cut`, `coincide::replay`, `link::chord_rows`, `boolean::fan` (2).
- **About seven of the pins are test code**, which the five families have no place for: `star::cut`, `star::order`'s probe, `boolean::fan` (2), a `join` fixture, `link::chord_rows` (`#[cfg(test)] mod`), `ssi::certify`'s test twin. They belong on the fixture doors and need no ruling.
- **`geom_brep::sector_shape::metering_arm(arm: T) -> Lever<T>` is a `pub fn` over one pinned reference**, so every caller that hands it a length is invisible to the per-file pin. The count understates the exposure.
- **`topo::boolean::trace::plane_misses` levers a tilt at the plane carrier's stored origin** (`(origin − point).norm()`), so one plane stored with two origins gives two verdicts. That is a defect whatever the lever's source turns out to be.
- **`editor_core::mate::coset::Arm(f64)` is a second lever type**, whose doc calls it "the one door a lever is formed through".
- **`Lever::curvature` has no caller** under `crates`; `curvature_radius` and `levered_inv` carry its cases.
- **"A sum of radii whose union read is a max" holds only from a shared pivot.** Where each region is read from its own reference point the honest read is across both, and a max under-states it.

## Reconciled for Ev (2026-11-19, ONEROUND orchestrator)

Two designers agree after four rounds (`docs/DESIGN-FORK-LOG.md` row 290): no fourth source, both `unsourced` doors and the pin deleted, each site re-posed by the role its length plays. The question to Ev is the `[ev]` PR this note rides.

- **More exposure the pin cannot see, checked in the tree:** `geom_core::Margin::sagitta(curvature_rel, arm: Lever<T>)` took a bare `arm: T` until PR 7143 typed it (11 production calls), and `Margin::over_lever(measure, lever: T)` with `over_lever_down` (43 calls outside `geom-core`) still take a bare lever.
- **Not needing a ruling, by both designers' read:** the seven test sites go to the fixture doors, and the arms whose honest read moves only last bits are re-read (`metering_arm`'s callers, the line parameter spans in `offset_axial`, `reduce` and `census`, `leaned_lever`, `intersect`'s quotient forms). `[simple.conditioned]` already covers them.
- **For the unit that builds the answer:** classify each of about 34 `Lever`/`LeverBounds` struct fields outside the extent home (a regex count, a heuristic) by two questions: does the struct already hold what the lever is read from (then it is a method, never a field beside); if not, do all its readers pin their data at one point (then it may hold the lever; else it holds its region). `BoundSupport::Bisector.arm`, `BoundSupport::Conic.extent` and `star::walk::Sector.arm` are the three the designers left to it. `Lever::max`'s doc ("a read of the union of their extents") holds only from a shared pivot.
- **Unsure, per both:** `pcurve_cache`'s focal β and `unit_sign`, `coincide::replay`'s power-of-two arm. About 35 to 40 of the 66 sites were classified from their comments, not read; nothing was built or measured, and "about 30 sites move verdicts by more than bits" is an estimate.

## Ev's answer (2026-11-19, PR 7141)

"sounds great! i am less sure about the records thing but it seems fine unless there's some kind of weird information flow that results". So: no fourth source; `Lever::unsourced`, `ExtentBall::unsourced` and `lever-sources.counts` go; each site is re-posed by the role its length plays and the moved verdicts are accepted; the point-level reads move to `geom-core` beside `Lever`; the README's text is as merged.

**The records rule carries Ev's condition.** A unit that changes what a record holds (`SsiDomain`'s ball, a sector's `arm`, `SectionOval::extent`, `Piece::Segment`'s `lever`, editor-core's `Arm`, and whichever of the roughly 34 lever fields the two questions reach) says in its PR what now flows where: which readers gain a view of geometry they did not hold before, and whether any crate or module comes to read a region it had no business knowing. A flow that looks odd goes back to Ev before it lands, on that unit's PR.

The design question is closed; what is left on this row is the build, cut into units at spec time.

## Added 2026-11-20 (`oneround/lever-doors`, the lever-fields pass)

PR 7143 mints curvature arms from carriers, and where the record or function it reaches also needs the radius as geometry it holds the two side by side, paired by whoever builds the record. Each is a half-fix. Where they are headed: the record holds the carrier (a `Circle`, the sphere or the cylinder) and derives both the radius and the arm from it, as `surface_group`'s `Unmated(FaceKey, Circle)`, `census::circle_plane(&Circle)` and `solid_contain`'s rim site do.

- `geom_brep::props::curved` — `SphereArc { centre, axis, radius, arm }`, `SeamLoops { radius, arm }`, `RimArms::uniform(r, arm)`, and the sphere, cylinder and torus functions that take `radius` (or `minor`) beside `arm` (or `tube_arm`), threaded from the surface-match doors. The radius feeds areas, pole points, residuals and `IsoChart`; holding the surface means re-threading about twenty signatures.
- `geom_brep::pair_section::ruling` — `RuledCylinders { rho, r, lever }` and `RuledCylinderSphere { r, lever }`. The first's lever is the lesser of two cylinders' arms; `rho` and `r` feed the discriminant, the meeting point and its velocity.
- `topo::ring_path` — `Quadric::Sphere { centre, radius, arm }`, where `Quadric::Cylinder` holds `radius` alone and reads its arm from the surface handed to `Quadric::lever`.
- `topo::ring_path` — `Quadric::lever(&self, surface, p)`: the record and the surface it is of are passed side by side, so a sphere's stored `arm` and the `surface` argument are two sources of one arm.
- `geom_brep::props::curved::cone_boundary` — `RimArms::uniform(rim_radius, Lever::curvature_radius(rim_radius))`: the one pair whose arm is minted from its own scalar (`cone_arm`'s `|v|·sin α`, or `1`), a pinned bare door.
- `topo::census::point` — the module's own `Surface::Sphere { center, radius, arm }` and the `(c, r, arm)` tuples of `on_sphere` and `sphere_sphere`.
- `topo::solid_contain` — `(radius, arm)` in `latitude_after` and `latitude_extremes`; `sphere_chart_trim` is handed the sphere and its destructured centre, radius and axis together.
- `topo::boolean::ops` — `SphereRecut` holds `arm` alone and reads no geometry from it.

## Read against the tree (2026-11-21, `oneround/unsourced-bits`)

Corrections to the site list above, each checked in the tree at that branch's base (main with PR 7143):

- **`topo::boolean::sectors::metering_arm` and `departure_arm_lever` do not exist.** The one home is `geom_brep::sector_shape::metering_arm(arm: T)`, with nine callers: `geom_brep::sector_shape::sector_shape` (2, reflex and straight), `topo::star::walk` (3), `topo::sector_shape` (`ruling_chord`, `apex_extrema_inside`) and `topo::splitting::insert` (2). The arm reaches every caller as a bare `T` held in `SectorShape::arm`, `FullTurn::arm` and `topo::sector_shape::ApexShape::arm`, the shorter of two departure vectors' norms, so reading the edges' extents there changes what those records hold.
- **`line_cone_roots` is in `geom_brep::curve_face::line_quadric`**, not `boolean::reduce`.
- **`leaned_lever` was `topo::star::order`'s**, re-exported through `boolean::sectors`; it is now `star::leaned`, a reading foreshortened by the smaller lean, levered at the sector's arm, which is still the metering arm's unsourced arm.
- **`offset_axial::corner_arms`** reads its line and fallback arms through `edge_extent_inf`; its circle arm stays the arc length, unsourced. Its verdict acts on every sign (a Zero at `offset_axial_corner` passes to the corner's next pair), so the circle arm takes both bounds, with `ring_path`'s twin, in the arc-length family.
- **`intersect`'s quotient forms** (`pn_apex_tangent_reach`, `pn_apex_point_reach`, `pair_bound`'s far, near and offset) are family 2's (a stand-off plus its rounding over a sine), already listed there.
- **The `metering_arm` family waits whole for the records unit** (ONEROUND orchestrator, 2026-11-21): the row's "bit-only, needs no ruling" was wrong for it, because the arm is not in hand where it is levered. Reading the edges' extents means changing what `SectorShape::arm`, `FullTurn::arm` and `ApexShape::arm` hold (Ev's condition on records). A `BoundSupport::extent()` read would convert only `star::walk` and `splitting::insert`, leaving the family read two ways, and `BoundSupport` is itself one of the records that unit settles. Where the extent actually is: each conic bound's `ConicDeparture::extent` (`edge_extent_inf`), held as `BoundSupport::Conic.extent`; a line bound's chord is its `BoundSupport::Chord` end points. `census`'s wedge arm is the same arm (`Wedge::arm` is `SectorShape::arm`), read twice in `census::edge_in_own_face` (its wall sides and `strictly_inside`; `edge_in_curved_face` folded into it on 2026-12-19), so it waits with the family. That fold added a consumer: the wall-side sign (`pm_census_ef_wall_side`, levered at the edge's length) now reads a planar wall against a planar face too, where the touch analysis read it at its own lever before; an edge with a cylinder or cone face it is a ruling of, lying in a planar face, stays on the touch analysis (the chord reading), since the edge's length is the wrong scale for a curved wall's tangent (PR 9625). Arm 2 is a consumer too (2026-12-22, `honeone/arm-two-reads-the-wedges`, PR 9748): two solids' planar line touches read by `line_wedges` and `edge_in_face_sides` (the reading `edge_in_own_face` wraps with its same-solid gate), but only where no sheet the arm levers runs shorter than the edge (`census::wedges_answer_alone`); everywhere else the touch analysis reads them at its own scale, as before. The guard is there because the arm reports false interference on a short wall. The review's probe (FULL review of PR 9748, ε = 1e-9, K = 10, `Tol::witness()`): the floor `[-1,2]² × [-1,0]` and a strip plate, profile `(0,0),(1,0),(1,w),(0,w)`, `w = 0.02`, `z ∈ [0, 0.03]`, mapped `z − φ·y` with `φ = −12ε`, resting exactly on its `y = 0` edge, its far edge lifted 0.24ε and never below the floor. Unguarded, `validate_pseudomanifold` reads `TouchInterference { a: Edge(15v1), b: Face(1v1), witness (0.5, 0.02, 2.4e-10) }`, where main reads `CensusUndecidable`: `edge_in_face_sides` takes the bottom's sheet against the floor at the edge's 1 m, −12ε, a crossing, while the sheet runs 0.02 m and ends on the floor. Same on the L-plate lifted 12ε/m (`(0.75, 0.02, 2.4e-10)`), on the spike `slab_and_spike_apart((2,1), (2.02, 1+0.12ε), (2,2))` and, for two coincident edges, `slab_and_spike_apart((4,1), (4−0.12ε, 0.98), (4.5,1.2))` (a crossing for a 0.12ε dip; its mirror a rest). The L-plate's threshold: 0.5ε/m `Rest`; 2, 5, 9ε/m `InBand`; 10.5, 12ε/m `Crossing`. Pinned in `census::edge_in_face_agreement::a_sheet_short_of_the_edges_length_leaves_arm_two_to_the_touch_analysis`. How planes part near tangency over a sheet's own run ("over the narrower face's run R") is RESTFRONT's open `[ev]` PR 9727; when it is answered, arm 2's fallback is revisited, and pass 4 and pass 5, which read the same arm inside one solid unguarded, with it (`work/honeone/pass-four-and-five-lever-a-short-wall-at-its-edges-length.md`).
- **Converted by that unit (PR 7227)**: six test sites, `leaned_lever`, the line spans (`corner_arms`' line arm, `curve_face::pose::line_cone_read`, `census::parallel_reading`), and `corner_arms`' fallback arm (chord → the extent from below, until `oneround/unsourced-unions` reads both bounds). Moved at its review: `corner_arms`' circle arm to `oneround/unsourced-unions`, `intersect`'s five quotients to `oneround/unsourced-stand-ins`, and `census`'s wedge sides and `ssi::certify`'s test twin (it mirrors `SsiDomain::extent`) to the records unit.

## Read against the tree (2026-11-21, `oneround/unsourced-unions`)

Corrections to family 1's sums and arc lengths and to family 5, each checked in the tree at that branch's base (PR 7227 with main):

- **editor-core `eval::measure`'s two sites read a record.** `arm` sums `Carrier::Plane`/`Cylinder`/`Sphere`/`Pose`'s stored `reach: T`, each a face's cover read once from that carrier's own reference point, and the carrier keeps no cover or face key to read again. The union's honest read is across both faces from one pivot, so it needs `Carrier` to hold its region (an `ExtentBall` from `ExtentBall::of_cover_from`, moved with the seat) in place of the number: the records rule's change, left pinned for that unit. `PlanePair::arm` in `geom_brep::carrier_pose` then holds the arm it was handed.
- **`rim_wedge` `same_circle` was one site, not two**; it now reads both circles' covers from `ra`'s centre.
- **`ring_path`'s arc piece**, `chart_region`'s `hyp` (2), `curve_pair::pose`'s `route`, `line_line` and `line_conic`, and `overlap::one_sense` are converted by that unit.
- **`profile`'s six are not one kind.** `sugar::arc_fillet_trims` levers `Leg::arm`, a field `Leg::at_corner` fills: a record. `seg::junction_reverses` and `junction_turn` and `path`'s seam side take `Seg::arm()`, for an arc `min(radius, chord)`: a curvature arm folded with a two-point read, so the conversion needs a 2D curvature door as well as the 2D point reads. `seg::sagitta` (the chord) and `path::resolve_fillet` (the anchors' separation) are two-point reads alone. The point-level reads (`points_lever_from`, `points_diameter`) are `lever-doors.sh` doors whose pins only fall, and they read `Point3`.

## Evidence (2026-11-23, ORBIT `orbit/one-sphere-escape-cut`, PR 7602)

The `topo::boolean::ops` entry above (`SphereRecut` holds `arm` alone) is gone: `SphereRecut` and its lever are deleted with the re-chart.

- 2026-12-21 (SECTCONE U4, `sectcone/turn-lane-retires`): `boolean::join` `off_conic_slack` is gone.

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).

## Update (2026-12-23, `boxes/one-chart-window`)

The `topo::solid_contain` entry is gone: `latitude_after`,
`latitude_extremes` and `sphere_chart_trim` are deleted.

## Evidence (2026-12-25): `plane_misses` answers a wrong `true`

Worked by hand from the text of `topo::boolean::trace::plane_misses`
(`crates/topo/src/boolean/trace.rs`, the `Surface::Plane` arm). **Not
run.** The note above says one plane stored with two origins gives two
verdicts. One of the two is a decided wrong answer, not a refusal.

At the default band (zero at 1e-9, escalating at 1e-8), take the frame's
plane through `point` with normal `n`, and a plane face tilted 5e-5 rad
to it:

- **Origin stored 1e-5 from `point`, along `n`.** The tilt is levered at
  1e-5, so its margin is 5e-5 × 1e-5 = 5e-10, which reads `Zero`. The
  arm then asks `off(origin, 0)`, whose gap is 1e-5, past the band. It
  returns `Ok(true)`: the plane misses.
- **The same plane, origin stored 1 away along itself.** The margin is
  5e-5 × 1 = 5e-5, which reads `Positive`. It returns `Ok(false)`: the
  planes meet.

The second is right: the planes meet in a line about 1e-5 / 5e-5 = 0.2
from `point`. On the first, editor-core's `traced`
(`crates/editor-core/src/trace.rs`) refuses `TraceStepFault::NoTrace`
for a face that has a trace. Whether that line lies on the face depends
on the face's extent, which this reading does not consult.

## `plane_misses` answers over the session box (2026-12-25, `lever/plane-misses`)

The defect above was run, on a document and at the kernel's door, and is
fixed. The cylinder's arm had it too: a pin leant 0.5ε/r, its wall 20ε
off, is met 40·r along, and was shown to be missed.

- **What it reads now**: by how much the plane is past any meeting with
  the carrier in the session box, the distance between the two at the
  sketch's own point less the sine of the lean levered at the box's far
  distance from that point (`geom_core::Lever::session_box_from`). No tilt
  is a verdict of its own, so `TraceRead::PlaneLead` and its unsourced arm
  are gone.
- **When it is asked**: for the reason of a refusal, once a piece is read
  to take no crossing of the carrier, for every carrier it reads
  (`docs/predicate-dimension-audit.md`, F90). A crossing that exists is
  taken, so neither a tilt in the band nor a trace past the box refuses.
- **The count.** `Unsourced lever` markers under `crates` go from 22 to
  21, by `grep -rn 'Unsourced lever' crates`. The title no longer holds a
  count: the 74 it had was the count at the row's filing.
- `boolean::trace` is off the list in family 3: its `ray_crossings` and
  line piece read the run's cover before this change, and `plane_misses`
  held its last pin.

## A written coordinate is met over the box (2026-12-25, `lever/plane-misses`)

Family 3's last `editor-core` `trace` site is gone. `reach` held a
heading's rate across a coordinate's line at the distance to that line,
so a leg 0.1 m long and rising 10 µm was told that its heading never
reaches the coordinate.

- **What reads it now**: `profile`'s `run_to_coordinate`, for the step
  `line_to` a coordinate. It asks whether the pen stands off the line, by
  how much the line is farther off than the box's diagonal along the
  heading, and whether they meet ahead. The rate is no verdict of its own.
- **What it does not ask**: how far rounding moves the end along the line
  ([its item](a-long-flat-outlines-corner-stands-past-the-headroom-at-the-least-eps.md)).
- **The count.** `Unsourced lever` markers under `crates` go from 21 to
  20, by the same `grep`.
