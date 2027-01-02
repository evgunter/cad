# Predicate-comparand dimensional audit (M7, rim-dimensional unit)

Decision-boundary comparands in `geom-brep` and `topo` — every
`classify` / `require_zero` / `require_extent` / `decide` funnel call
and every raw `sign_within` use in shipped code — audited for the
ratified ε semantics (D4): **a margin classified against the linear
band must be a LENGTH in meters — the point deviation from specified
geometry**. Angles and dimensionless quantities meter through a named
lever arm (θ·r); squared quantities are rooted (or divided by a length,
the `/2r` linearization) before comparison; a product of two lengths is
an area-dimensioned defect (the class of the fixed `du_of_rims` bug and
the #89 in-band landing).

**Not *every* comparand, and not the workspace's.** Two bounds, both
deliberate, both measured rather than asserted — see *Coverage of the
two crates, measured* below the head matter. **(1) Two crates.** The
sweep reads `geom-brep` and `topo` and stops, because the dimensional
argument is made where the comparand is built and the out-of-ledger
crates make theirs at their own sites; the clause-(i) note below says
so of `profile`, `sweep`, `editor-core`'s eval/naming and
`geom-curves`, and the funnel-bypass paragraph after the tables calls
its scoping *"on purpose"*. The bound binds the **table**, not the
document: F12, F13, F14 and F15 are `editor-core` rows, carried here
because this is where the argument that named them lives. So **this is
not the workspace's predicate-name roster** — that is
`docs/K-REPORT.md` § *"The inventory method, restated"*, whose seven
orphans are all outside these two crates by construction (`profile`
×2, `sweep` ×2, `demos/tour` ×3), a fact *about* this bound and not a
hole in it. **(2) Not complete inside them.** At `43e2998d`, of
**255** funnel-reaching names in the two crates the tables and their
prose reached **230**, carried an individual `dim` verdict for **128**,
and missed **25** entirely, the 25 §D's **D46**. Those figures are
dated, and the instrument that took them read calls line by line. At
`9b882992`, read across lines, **475** names are written as a literal
at a funnel call and **188** of them are recorded nowhere (*Uncovered
names*, below the tables). The word *every* was this document's for a year and it was
never true of the second bound; it is retired here rather than
footnoted.

**One qualifier the first paragraph's *"every raw `sign_within` use"*
leaves open**: the sweep covers **shipped** code. A raw `sign_within` in a
test is outside it.

Trigger and method: the `props_rim_level_group` defect (fixed in this
unit — `crates/geom-brep/src/props/curved.rs`, the `RimLevel` level types)
metered a cone's already-length rim-level difference by `× arm`,
manufacturing an area. This document is the systematic sweep for the
rest of the family, and the input to the typed-margin (Margin-typed
classify seam) design conversation. Status column: OK (dimension
verified), FIXED (corrected — in the originating rim-dimensional unit
unless the row names the follow-up unit that did it), FLAG (defect or
concern found — disposition in the findings section).

**Living document.** A row and its disposition entry must never
disagree; retiring a finding updates both. Retired so far: F1 plus the
eight inline class-(c) sites (rim-dimensional unit, #197); F5 and most
of F6 (M6-3, #192); F3 and F4 (the F3+F4 dimensional unit — F3 was the
tree's last funnel bypass, so predicate-name attribution in the K
telemetry is now complete); F6's residue and F7 together (the typed-
margin fold-in — one quantity, the NURBS carrier's metric rate, that
three sites had handled three different ways).

**Known rot in the `file:line` column, recorded rather than swept
here.** Every pointer in the 143-row table below is hand-written, and
no test, lint or CI row checks any of them: an edit to a cited file
silently shifts every row below it. The two `splitting/rules.rs` rows
were re-resolved in #661 because that PR moved them (+2 lines) — and
re-resolving them showed the class in miniature: two of their four
pointers had been exactly right on main and were moved by this PR, and
the other two were **already stale by 3** before it. `DESIGN.md` cites
this audit as the migration ledger, so the pointers are load-bearing
for readers even though nothing enforces them. A sweep that re-resolves
every row — or that replaces line numbers with grep-able predicate
names, which do not move — is owed, and is not a side errand of
whichever PR happens to touch a cited file: **it needs its own unit.**

**Clause-(i) migration (the margin dimensional convention's typed
seam — executed by the margin-migrate unit).**
`geom_core::k_stats::decide` now takes a `Margin<T>` by signature;
every call site in the workspace constructs its margin through a
blessed door (`of` / `levered`+`sagitta`+`levered_inv` /
`norm3`+`norm2` / `metered` / `over_lever`; an unused `rooted` door
was dropped at the fix pass — dead surface, and `per_boundary` was
RENAMED and re-scoped to `over_lever` when Ev's layering ruling moved
the consistency backstops out of the seam, see below), and each row's
"comparand" column is the door's justification (out-of-ledger crates —
profile, sweep, editor-core's eval/naming, geom-curves — argue their
doors inline; their comparands are the same length shapes). Rows whose
comparand this ledger FLAGS as not-a-length are carried through the
seam by `geom_core::k_stats::decide_flagged(name, margin, band, row)`
— the finding lane: no `Margin` is constructed, the row id is a
compile-time argument at the site, and grepping `decide_flagged`
enumerates the clause-(i) debt exactly (F13 ×1, F14 ×1, F16 ×1,
F42 ×1, F44 ×1, F45 ×1 — 6 shipped sites, tracked as issue #214 and held by
`geom-core/tests/flagged_census.rs`: no new site ships without citing a
row that exists here. The count is this prose's, not a pin: a site
added under an existing row reds nothing).

**The metric door is two doors, and the rate carries its own bound
direction.** `Margin::metered(span, rate)` takes an
`InfSpeed<T>` and `Margin::metered_sup(span, rate)` a `SupSpeed<T>`
(`Margin::metered_sup_between` its two ends over a box) —
metres per parameter unit, transparent newtypes beside `Margin` in
`geom-core`, minted at each producer (`speed_lower_bound`,
`param_rate`, `chart_stretch_sup`, `nurbs_stretch_bounds`, `v_meter`,
the split and conic meters, `PatchRegularity`'s speeds,
`plane_nurbs_ssi`'s local chart speed). The direction is the semantic
content, and the rule that says which a site needs has one home —
`crates/geom-core/src/predicate.rs`'s module docs, *The rate pair,
beside the doors*. Before the pair, three shipped sites passed a
certified sup through a door whose doc promised an inf — correct in each case, argued in prose, checked by
nothing; the rows below now cite the door that matches the tag. The
conversions are one operation each (`span * s`, `m / s`), so no
margin's bits moved when the sites were typed.

**The `- **FNN**` bullet headings in *Findings (dispositions)* below are
machine-read** (#801). `flagged_census.rs` extracts the fourth argument
of every shipped `decide_flagged` call and requires it to name one of
them, so a row renumbered, retitled out of that bullet form, or never
written fails the suite rather than sitting as an unresolvable citation
in the kernel. Reformat the headings and the census says so — it refuses
to pass on an empty row set rather than reporting a hole of zero. The
site COUNT above is still hand-synced with the constant in that test;
that half derives from nothing and is §S13's *magic count*.
Composition disclosure (review MIN-2): `Margin` deliberately has no
arithmetic, so a margin whose FINAL op is a plain length
sum/difference/min/max may carry a lever, root, or quotient INSIDE the
`of` argument — seven shipped sites do (each dimensionally verified):
`props/curved.rs` sphere `props_rim_fit` (inline root), cone
`props_rim_fit` (inline lever `|v|·sinα`), cylinder and cone
`props_meridian_on_surface` (inline norms, and the radial sag's root
and quotient), `fillet/battery.rs`
`fillet3_radius_headroom` (inline quotient `r²/arm`) and
`fillet3_spine_regularity` (inline lever `r²·κ`), and
`pcurve_cache.rs`'s sphere `polar_rate` fallback (inline `·aa/radius`).
Structural debt to keep named, not a defect: full door-composition
would need Margin arithmetic, which the convention refuses. The
recorded margin stream is bit-identical by construction (each door
performs exactly the operation the bare site performed); the
probe-census diff row is the executed proof. F12 stays OUTSIDE the
seam by its unchanged disposition (below).

**The invariant lane (retired).** A consistency backstop between
integral results once decided on bare `T` through
`k_stats::decide_invariant` (Ev's #213 layering ruling). Its one member,
the boolean's volume backstop, left the operation path when Ev made its
relations a test oracle (`[ev]` PR 5780, PR 5842;
`topo::test_support::VolumeOracle`), and `[ev]` PR 6161 retired the
lane's DESIGN sentence; `decide_invariant` is deleted. Its three
predicates (`volume_backstop`, `volume_backstop_operand`,
`volume_backstop_violation`) are no longer decided. The former
`per_boundary` door is renamed `over_lever` and re-scoped to the
genuine geometric decisions (mean-width 2A/P, a volume's distance from
a bound over its surface area, chart-orientation areas, the crossing advance).

Factor conventions used throughout (verified against definitions):
`Curve3::Line.dir` unit ⇒ line parameter is arc length (m);
`Circle`/`Ellipse` parameters are radians with radii/semi-axes in m;
all stored surface axes/normals/`u_ref` unit; `implicit_residual` is
`/2r`-normalized to meters; `implicit_gradient` unit on-locus;
`curvature_lever_arm` meters; `TangentJet.kappa_rel` 1/m;
`speed_lower_bound()` meters per parameter unit.

## Coverage of the two crates, measured

**Against main at `43e2998d`, and dated** — carried explicitly, because
this is a survey written into the tree it surveys (§D's D23). Every
figure in this section is that tree's, taken with the line-shaped grep
below; the re-measurement at `9b882992` is in *Uncovered names*, and
the figures here have not been re-derived on its reading. *(Taken three
times: `f87b203`, then `a0a6e1a5` after main moved `census.rs` and
`splitting/rules.rs` under it, then here after `topo` gained `live.rs`
and rewrote `split.rs`. Every figure reproduced at all three.)*

**What is in scope.** K-REPORT's restated rule: a name is in scope if
it reaches the `geom_core::k_stats` funnel *however it is spelled at
the call site*. In these two crates that is nine spellings — `decide`,
`decide_flagged`, and the `check_residual` /
`classify` / `classify_len` / `require_zero` / `require_extent` /
`gap_is_zero` / `signed_is_zero` wrappers.

**Names — the deliverable.** **255** distinct predicate names: **217**
written as a literal at one of those spellings, and **38 carried** by a
module-private `const`, a struct field or a local table
(`sector_shape.rs`'s three consts, `ray_walk::ParityRows` twice over,
`transform.rs`'s two arrays, `carrier_eq.rs`'s margin tuples,
`contact_verify.rs`'s and `splitting/order.rs`'s loop tuples,
`pcurve_cache.rs`'s winding closure, `pcurves.rs`'s two closures).

| the document's relation to a name | count |
|---|---|
| carries an individual row with a `dim` verdict | **128** |
| named only in prose, no `dim` column | 3 |
| reached only through a family cell or slash-list | 99 |
| **reached, on the most generous reading** | **230** |
| **recorded nowhere, under any reading** | **25** |

**Reach is not verdict, and the asymmetry runs one way.** The 99 family
matches are a judgement: glosses like *"pm_census vv/ve/vf/ef gaps,
spans, residuals"* and *"sphere/torus meridian checks"* were read as
covering every name they plausibly reach, which is the reading most
favourable to this document. So **230 is a ceiling on REACH**, **25 a
floor on the hole** — a stricter reader moves names out of the 99 and
into the 25, and nothing can move one out of the 25, because those
names appear nowhere above this section in any form. And **reach is not
a dimensional verdict**: the number of names this document has actually
dimensioned, one row and one `dim` cell each, is **128**. The other 102
are covered by a family gloss or a sentence, which is a claim about a
family and not a check on a comparand.

**Sites are NOT the deliverable, and this is why.** Counting them is
still useful as a cross-check, so the ledger is below — but D19's
lesson (*"a count of SITES was never the right measure of a NAME
roster"*) has a second edge here: **about thirty helpers in these two
crates fix a name internally and have more than one caller** —
`require_extent`, `require_rim_incidence`, `du_of_rims`,
`classify_dihedral`, `enters_material`, `point_in_loop`,
`tangent_locus_relation` and the rest — so *"where a
decision is posed"* and *"where the funnel is called"* differ by a wide,
convention-dependent margin. The roster is unharmed (every one of those
names is a literal at the wrapper's own funnel call, so all are in the
210), which is exactly the point: the name count is stable under the
convention and the site count is not.

| | |
|---|---|
| raw matches of the ten spellings | 327 |
| − prose inside doc comments (`boolean/ops.rs:3`, `chord_join.rs:188`, `sector_shape.rs:412`, `:456`) | 4 |
| − a `format!("decide({rung}"` string inside a test (`chord_join.rs:2481`) | 1 |
| − two calls to an unrelated local `classify` closure (`splitting/join.rs:278`) | 2 |
| **= funnel call sites** | **320** |
| − forwarding hops (first argument is a name *parameter* of the enclosing fn or closure, so the name is chosen by its caller) | 13 |
| **= sites at which a name is fixed** | **307** |

**Both halves of the measurement have a blind spot, and neither is a
roster alone** (K-REPORT's framing; it reproduces here). A code scan
misses names not written at a funnel site — the 38 carried ones, 15% of
the roster. A corpus column misses names the corpus never exercises —
**83** of the 248 measured then do not appear in the committed M7 baseline at all
(`props_rim_interior_side`, since retired with the sphere's iso flux
arm, `props_rim_only_extent` and `props_rim_only_closed` are new here
and post-date it;
`props_rim_dir_group`, which it does carry, is retired),
and that baseline in turn still carries six spellings the tree has
retired (`bool_sector_*` / `split_sector_*`, unified to `sector_*` by
#652). Re-deriving:

```sh
# code half — every funnel site, all twenty spellings, both crates.
# It also matches doc-comment prose and `fn` definitions; the ledger
# above says which, and they are subtractions, not sites.
# `decide_positive` / `decide_negative` / `decide_nonzero` / `decide_magnitude` are `decide`
# with the caller's sign requirement folded in, `decide_past` is it
# asked whether a length lies past the band and not for its sign, `decide_apart`
# is it asked whether a lower bound does, and `decide_reported` is
# `decide` keeping the verdict for the refusal's words, so their sites
# are rows of this table like any other; `gate_measured` is deliberately
# absent — it classifies no margin and has no comparand to dimension.
# The `_reported` doors and `check_unlogged` (the F18–F25 door, the
# one-margin case of `unlogged`, F41's) are the same decisions keeping
# their verdict or leaving the log.
grep -rnE '\b(decide|decide_reported|decide_flagged|decide_flagged_reported|decide_positive|decide_negative|decide_nonzero|decide_nonzero_reported|decide_magnitude|decide_magnitude_reported|decide_apart|decide_past|decide_past_between|check_unlogged|check_residual|classify|classify_len|require_zero|require_extent|gap_is_zero|signed_is_zero)\s*(::<[^()]*>)?\s*\(' \
  crates/geom-brep/src crates/topo/src
# behavioural half — what the committed baseline emitted
zcat docs/k-report-data/m7-eps-1e-9.csv.gz | tail -n +2 | cut -d, -f2 | sort -u
# coverage — compare against THIS FILE WITH ITS TWO SELF-DESCRIBING
# SECTIONS REMOVED. `Uncovered names` lists the uncovered and this section
# names helpers that share spellings with predicates, so a re-derivation
# that reads the whole file finds a hole of zero and calls it closed.
sed -e '/^## Coverage of the two crates/,/^## geom-brep/d' \
    -e '/^### Uncovered names/,/^## Findings/d' \
    docs/predicate-dimension-audit.md
```

**The `grep` is line-shaped, and the tree is not.** rustfmt puts a
long call's first argument on the line after the `(`, and at
`9b882992` a literal-first-argument reading of the line-shaped grep
sees 283 names where a scan that lets the argument wrap sees 475. The
grep also reads every `#[cfg(test)]` module and every test-only file.
A re-derivation reads calls across lines, cuts each `#[cfg(test)] mod
… { … }` by brace matching (an attribute may sit between the two),
and drops each file a `#[cfg(test)] mod x;` declares; the figures
dated `9b882992` in this document were taken that way.

The first command is a **starting set, not an answer**: a site whose
first argument is not a literal has to be read, and a spelling not in
the alternation is invisible to it — `require_extent` was, until this
measurement, absent from the alternation while being named in this
file's own first paragraph. That residue is this table's standing cost,
disclosed rather than discovered.

**These names carry the K vocabulary and never reach the funnel**, so
they are correctly outside the 255 and a reader who greps for one
should know why. They live only in an `Indeterminate.predicate`:
- two through `predicate: Some("…")`: `contact_tangent_independent`,
  `tangency_sides_mixed`;
- three through a helper that fills that field for its caller:
  `contact_rest_senses_opposed` and `contact_rest_one_carrier`
  (`rest_pair_verdict`'s `definite`), and `tangency_conformal`
  (`verify_tangency`'s `label`);
- the name argument of each shipped `k_stats::straddle` call, two
  decided bounds on one quantity straddling the band (the call sites
  are the list: `grep -rn 'straddle(' crates/ --include=*.rs`, outside
  `#[cfg(test)]`, whose `lane_straddle`, `finish_straddle` and
  `rh_straddle` are fixtures):
  - an ellipse's lower and upper bound on one distance, or on its span's
    overlap, under each caller's conic rows: `bool_contact_arc_straddle`,
    `point_in_arc_loop_conic_straddle`, `pm_census_ef_cross_arc_straddle`,
    `bool_ruled_region_arc_straddle`, and
    `bool_sphere_region_arc_straddle` and
    `bool_torus_region_arc_straddle` (each a circle edge's rows, whose
    two bounds are one, so neither is raised);
  - `curve_carrier_straddle`, `geom`'s on-carrier reading of a point
    whose lower bound on the distance from a conic and the gap at its
    foot straddle (`curves::on_carrier`);
  - `curve_pair_span_end_straddle`, a span end's side read Zero against
    the point's chord to that end, and `curve_pair_span_past_straddle`,
    a kept piece's clearance read near against that chord
    (`curve_pair::span`);
  - `curve_pair_meet_stretch`, two meetings of one stretch read apart
    with a point between them read on (`curve_pair::meet`);
  - and a blend's battery straddle, which carries its decision's own
    funnel row, so it adds no name here;
- five as the name argument of a `k_stats::gate_measured` call:
  `plane_nurbs_transversality_reported`,
  `curved_nurbs_transversality_reported` and
  `nurbs_pair_transversality_reported` (`edge_nurbs`), and
  `shell_walls_extent` and `shell_moved_walls_extent` (`shell`).

The two `k_stats` doors record the escalation on the open frame but
classify nothing, so their names are outside this table for the same
reason the twelve `predicate` names are.
The list is `predicate: Some("…")`, `OpenSign::named`'s argument,
`straddle("…"` and `gate_measured("…"` over every crate's production
code, minus every name a funnel call takes; that scan cannot see a name
passed through a variable, a `const` or a row struct's field, so each
such site (a helper whose `predicate` is a parameter, a `straddle` whose
row is not a literal) is read to its literals by hand.
None decides anything, none appears in the M7 baseline, and none has a
comparand to dimension.

**The exception: a corner's straddle name across a gap.** Where a corner
or wedge sign is read between two rays that leave two points, the reading
goes through `decide_across` with the corner's row as its far row and the
row's straddle name as its floor (`geom_brep`'s `read_off`). So for the
rows that name carries (`pm_census_overlap_corner_straddle`,
`pinch_corner_straddle`, `bool_fate_corner_straddle`,
`bool_rider_pass_straddle`, `split_cone_corner_straddle` and
`bool_fate_corner_bend_straddle`) the straddle name does reach the funnel
and does decide:

- the corner's own row, across a gap, reads a magnitude: `|m| + gap`, the
  row's margin and the distance between the two rays' points, in metres.
  Its sign is Positive or Zero, never Negative;
- the straddle name reads the signed one, `m` drawn toward zero by the gap,
  in metres, and its sign is the answer.

A corner that truly turns across a gap therefore flips the straddle name,
and that is the name a drive's flip reports. A corner read with no gap (its
own two sides, a lever with no second point) keeps its signed margin under
its own row, and its straddle name stays an escalation's alone.

**It was nine, and the ninth is why this paragraph is worth keeping.**
`pm_census_containment` was an `invalid(band, …)` tag the tier-3′
census minted when the point-in-face door refused for a reason that
metred nothing — an arc-bearing loop no walk expresses, an exhausted
parity schedule, unwalkable topology. A name that decides nothing is
outside the audit by this paragraph's own rule, but it still reached a
user, inside an `Indeterminate` claiming a predicate by that name had
been posed and come back poisoned. The census now carries the door's
own typed refusal instead, and the tag is gone from the tree.

**Why no gate on 128 / 230 / 255 / 307 — the third answer to Q6.**
Not "it is guarded" and not "dating it is enough": a gate would have to
fix the family-matching convention in code, and that convention is the
judgement this section is careful to expose rather than freeze. A green
gate would assert a reading, not a fact. What *is* mechanical is
already elsewhere — `geom-core/tests/flagged_census.rs` holds every
`decide_flagged` site to an existing row, and the K sweep recomputes the emitted-name set
on every merge. The 25 are scheduled as their own unit (§D's **D46**),
which is what actually moves the number.

## geom-brep

| site | predicate | comparand | dim | status |
|---|---|---|---|---|
| geom/src/curves.rs `Curve3::spiric` (SHELL axial-closed; through `spiric_regime`, the regime's one predicate, under `SpiricReader::Mint`) | spiric_off_axis | `offset`, the plane's signed stand-off from the axis — a length; `Zero` refuses, the oval being a meridian `Circle` (C1, most exact kind first) | m | OK (new in SHELL axial-closed) |
| geom/src/curves.rs `Curve3::spiric` (CURVED-SPIRIC; through `spiric_regime`) | spiric_two_ovals / spiric_two_ovals_floor | `(major_radius − minor_radius) − \|offset\|` — the length the two-oval regime closes by, decided before any root, at no swing (`decide_across`) | m | OK (new in CURVED-SPIRIC) |
| geom-brep/src/intersect.rs `plane_torus_section` (SHELL axial-closed; through `geom::spiric_regime`) | pt_spiric_off_axis / pt_spiric_two_ovals / pt_spiric_two_ovals_floor | `d`, the axis-parallel plane's stand-off, then `(R − r) − \|d\|` — the length the two-oval regime closes by, decided before the spiric is minted — read with `pt_axis_in_plane`'s sin×extent beside it (`decide_across`) | m | OK (new in SHELL axial-closed) |
| topo/src/boolean/slit.rs `spiric_on_curved` (through `geom::spiric_regime`) | topo::SlitRead::RiderSpiricOffAxis | a spiric carrier's `offset` — a length; `Zero` leaves the carrier unread | m | OK |
| topo/src/boolean/slit.rs `spiric_on_curved` (through `geom::spiric_regime`) | topo::SlitRead::RiderSpiricTwoOvals / topo::SlitRead::RiderSpiricTwoOvalsFloor | `(R − r) − \|offset\|` of a spiric carrier, at no swing (`decide_across`) | m | OK |
| geom-brep/src/curve_face/pose.rs `spiric_plane` (through `geom::spiric_regime`) | curve_face_pose_spiric_off_axis / curve_face_pose_spiric_two_ovals / curve_face_pose_spiric_two_ovals_floor | a spiric span's `offset`, then `(R − r) − \|offset\|`, at no swing (`decide_across`): outside the two-oval convention the arm refuses as a fault | m | OK |
| geom-brep/src/curve_face/pose.rs `spiric_plane` | curve_face_pose_plane_parallel / curve_face_pose_plane_offset | the tilt `\|û × n̂\|` of the spiric's plane off the plane, levered by the oval's reach `R + r`; then the spiric's plane's height off the plane, to within that levered tilt | m | OK |
| geom-brep/src/curve_face/pose.rs `stands_off` | geom_brep::EdgeFacePose::Clearance | how far a run stands off the surface at least, whichever way it leans: a conic's centre's distance less its larger semi-axis, and less `Kε` more (`culled`); a line's middle's distance off a cylinder wall less half its drift `\|d × â\|·(t1 − t0)` (`off_the_wall`); a spiric's height over a plane at its cover ball less the ball's radius times the planes' tilt (`off_the_plane`); the least height of a conic's own run over a plane, on whichever side of it (`arc_off_the_plane`) | m | OK |
| geom-brep/src/curve_face/pose.rs `plane_line` | geom_brep::EdgeFacePose::PlaneRun, over geom_brep::EndRunRead::At and geom_brep::EdgeFacePose::AxisParallel | a line's height over the plane at each end of its run, `(o − O)·n̂ + (d·n̂)·t`; then, where those do not settle it, its drift `\|d·n̂\|·(t1 − t0)`, `d` unit | m | OK |
| geom-brep/src/curve_face/pose.rs `line_spheroid_read` | geom_brep::EdgeFacePose::Disc | the depth of a line below the spheroid's tangent plane at its vertex: the depth `disc/(\|d\|²·2r)` of its image inside the sphere of the lesser radius, a length, over the pure factor that the map leaves of a depth there. It has the line's own depth's sign, is that depth at first order, no less than it inside and no more than the distance outside | m | OK |
| geom-brep/src/curve_face/pose.rs `line_spheroid_read` | geom_brep::EdgeFacePose::SpheroidGraze | the vertex's distance from one of the spheroid's points, which bounds its distance from above | m | OK |
| geom-brep/src/curve_face/pose.rs `lies_in_plane` | geom_brep::SplinePlaneRead::Cover | `max \|x·n̂ − O·n̂\|` over the supports of a spline span's cover, its net met with its pieces': at or over the span's own distance from the plane | m | OK |
| geom-brep/src/curve_face/spiric_plane.rs `on_the_oval` | spiric_plane_oval_side | a root on the torus of a line of the spiric's plane: its offset along `axis × û` from the axis's projection on that plane, at least `√((R − r)² − offset²)` from zero on either oval | m | OK |
| geom-brep/src/curve_face/spiric_plane.rs `spiric_plane_method` | spiric_plane_oval_in_band | where no line the door reads meets the oval: a point of the oval's distance across the line `P ∩ Q`, less the band's escalation over the planes' tilt sine, the moved lines' distance from it | m | OK |
| geom/src/curves.rs `Curve3::spiric` (CURVED-SPIRIC) | spiric_frame_orthogonal | `axis · u_ref`, a cosine of unit vectors, levered at `major_radius + minor_radius` (the farthest point the frame places) | m | OK (new in CURVED-SPIRIC) |
| dihedral.rs:140 | dihedral_arm | min(curvature arms, extent) | m | OK |
| dihedral.rs:151 | dihedral_wedge | sinθ (unit-gradient cross) × arm | m | OK |
| enters.rs:84 | enters_material_arm | caller arm (contract: m) | m | OK |
| enters.rs:95 | enters_material | cos(unit,unit) × arm | m | OK |
| enters.rs:141 | tangent_sector_order2_arm | caller arm | m | OK |
| enters.rs:153 | tangent_sector_order2 | normal curvature (1/m) × arm²/2 | m | OK |
| newell.rs:165 | newell_plane_residual | (p−centroid)·n̂ | m | OK |
| geom-core/src/period.rs (`Period::turn`, **the turn rule**; asked by every row that cites it, each under its own `TurnRows`) | the caller's `TurnRows::turn` / `TurnRows::straddle` | the headroom `(period − extent)` crossed at the rate: through `Margin::metered` at an `Exact` rate and at a `Bounded` rate's inf, through `Margin::metered_sup` at its sup — at a `Bounded` site `TurnRows::turn` carries both readings, two bounds on one quantity; a straddle carries the hull of the two readings | m | OK. Each question has one home — `Period::not_over` (with the one admission of an undecided reading, `TurnUndecided::not_over_at_sup`: the sup reads the headroom definitely positive), `Period::strictly_partial`, `Period::whole_turn` — and the rows citing this one ask through them. The extent is a parameter span (an `Extent`, never reversed), so it crosses through the rate pair (`[tolerance.margins]` (iii)), never `Margin::levered`. `Over` and `Short` read the inf, the "definitely apart" side; `Whole` reads the sup, which certifies smallness; a pair whose readings disagree escalates (`k_stats::straddle`, on the straddle row). At an `Exact` rate the two reads are one |
| certify.rs:849/858 | interval_span_forward/winding (Circle) | span × radius / (τ−span) × radius, through `Margin::metered`; the winding half is the turn rule (row above) at `Exact(radius)` | m | OK. The radius IS the carrier's own parameter rate (`|dP/dθ| = r` exactly), the same number `pcurve_cache::param_rate` mints as an `InfSpeed` for a circle, so this crossing goes through the metric door like the Nurbs arm two rows down. Exact, so it is the inf and the sup at once: the forward claim is *definitely apart* (the inf side), and the winding half admits `Whole`, a smallness claim (the sup side), which an exact rate certifies too |
| certify.rs:872/877 | interval_span_forward/winding / interval_span_winding_straddle (Ellipse, and Spiric at its minor radius) | span × min(\|major\|, \|minor\|), through `Margin::metered`; the winding half is the turn rule (two rows up) at `Bounded(geom::carrier_speed::turn_defect_speed_lo, geom::carrier_speed::turn_defect_speed_hi)` — the inf and the sup over the gap or overlap itself, which `ConicArc` reads too: on an ellipse the speed at its middle less or plus the larger semi-axis times half its width, the inf floored at the smaller semi-axis; on a spiric the minor radius below and `spiric_rate_bounds` over the defect above — whose straddle row is `interval_span_winding_straddle` | m | OK. `|dP/dθ| ≥ min(|a|, |b|)` (the semi-axes carry no order and no sign; `minor` in the ordinary order), so the smaller semi-axis magnitude is a certified LOWER bound on the ellipse's own parameter rate — an `InfSpeed`, the same mint `param_rate` and `splitting::classify` make for the same kind. Conservative in the direction a forward claim needs |
| certify.rs (`decide_turn`, periodic arm) | interval_span_chord / interval_span_sense (Circle, Ellipse, Spiric; `Extent::forward_by_arc`) | the chord between the span's end points, through `Margin::norm3`; then the span × the carrier's sup speed (`speed_range`), through `Margin::metered_sup` | m | OK. Read only where `interval_span_forward` at the floor is short of positive. The chord is a lower bound on the arc, as the floor's product is, so the forward claim keeps its direction; the sup reading gives it the sense the chord lacks (`Δt·sup ≥ arc ≥ |chord|`). A short span at an ellipse's fast vertex reads up to `sup/inf` less at the floor, and the chord does not |
| certify.rs:883 | interval_span_forward (Line) | span (t IS arc length) | m | OK |
| certify.rs:1164 | nurbs_span_meter | knot-domain length × speed_lower_bound() — the net's arc-length lower bound, reparametrization-invariant | m | OK (metered door; the collapsed-arm gate on the meter) |
| certify.rs:1175 | interval_span_forward (Nurbs) | span × (m/param) | m | OK |
| certify.rs:917/925 | carrier_endpoint_start/end | point distance | m | OK |
| `within_band.rs` `line_on_plane` | `WithinBandRead::LineEnd` | a line's distance from a plane at each end of its span, a length: its height read two ways and met, at a point scalar on its data lifted to intervals. The plane's normal is a frame's axis, unit to rounding | m | OK |
| certify.rs:950/958/992/1000 | carrier/tangent_on_surface_1/2 | implicit_residual (/2r-normalized) | m | OK |
| certify.rs:1015 | tangent_second_order | κ_rel·arm²/2 | m | OK |
| geom-brep tangent.rs (`TangentJet::parallelism`; decided in certify.rs `run_checks` and, as `contact_tangent_parallel`, in topo `contact_verify.rs`) | tangent_normal_parallel | sinθ / κ_rel (arm = 1/κ_rel, the D4 ¶1 tangency lever) where the second order is Positive at the sample; sinθ × the folded lever arm (`dihedral::folded_lever_arm`) elsewhere, where the certificate's definite reading only renames its refusal and the contact table's is its verdict | m | OK (note N4) |
| certify.rs:1047 | carrier_matches_mapped_source | point distance | m | OK |
| certify.rs:1057/1068/1076 | carrier_on_seam_* | residual / radial·unit | m | OK |
| certify.rs (the tangent arm) | tangent_tube_margin / tangent_drift_coaxial | κ·arm² less the drift; a torus's or cone's coaxiality defect `dev` (the carrier velocity's departure from its Killing field, metres), whose zero is what gives the drift its argument | m | OK |
| certify.rs (`gap_orientation`, the tangent arm) | tangent_gap_orientation | n̂₁·n̂₂ (unit implicit gradients) levered by the faces' `reach`, through `geom_brep::gradient_alignment`; a perpendicular verdict refuses as the nonzero gate refuses a zero, renamed by a definite `tangent_normal_parallel` at the folded arm | m | OK |
| certify.rs (the tangent arm) | tangent_gap / tangent_gap_hull_sup | `r₁ − σ·r₂`, two implicit residuals (/2r-normalized) under the decided orientation σ = ±1; σ one along the edge (a flip refuses on the orientation's margin); between samples a certified enclosure of `d₁ − σ·d₂`, each `dᵢ` the carrier's signed distance per part (`f` over a divisor certified positive) on one partition both surfaces share (`pcurve_cache::touch_enclosure`) | m | OK |
| certify.rs:1143/1151/1162 | witness_* | residuals / point distance | m | OK |
| intersect.rs:949/953/892 (`plane_cylinder_ruled`, `plane_cylinder_section`) | pc_axis_plane_parallel / pc_parallel_gap / pc_parallel_gap_floor / pc_rim_alignment | sin×lever, the lever over the reach from the rulings' hinge: the consumed region's axial distance from the hinge's station (`Reach::hinge_lever`) plus its distance across the wall from the hinge at second order, `abs(sin)/(1 + cos)` × a length (`Reach::turn_lever`: the face's reach from `at`, a conic edge read over the span it holds, `Reach::span_reach_from` (a circle arc exactly, an ellipse arc by its quarters), and `at`'s offset across the wall from the normal's own off-axis part; the germ frame and chord_join's cylinder lane serve only where that reach and the whole-turn one agree, `chord_join::agreed_section`); \|r−gap\| + \|sin×lever\| and r−gap shrunk toward zero by \|sin×lever\| (`decide_across`: the gap and the tilt as one sum, the floor deciding the definite side); sin×r | m | OK |
| intersect.rs:694 | ps_frame_seam | (sin−0.5)·r — deterministic frame tie-break, not a coincidence question | m | OK (note N5) |
| intersect.rs `sphere_sphere_section` | ss_carrier_identity / ss_carrier_external / ss_carrier_internal | `d + \|r₁ − r₂\|`, `d − (r₁ + r₂)`, `d − \|r₁ − r₂\|`, `d` the centres' distance — lengths of the two carriers, bare | m | OK |
| intersect.rs `ss_frame_seam` | ss_frame_seam | `(‖n̂ × û‖ − ½)·r`, a sine levered by operand A's radius — deterministic frame tie-break, not a coincidence question | m | OK (note N5, `ps_frame_seam`'s twin) |
| pair_section.rs (`CylinderSpherePose::decide`, read by `cylinder_sphere_section`, the ℝ³ march, the boolean's section table and its guard) | cs_coaxial / cs_wall_reach / cs_near_reach / cs_far_reach | the sphere centre's distance `d` from the cylinder's (unit) axis; coaxial `R − r`; off the axis `R − \|d − r\|` and `R − (d + r)` | m | OK |
| intersect.rs:705 | ps_center_gap | r − center-plane distance | m | OK |
| intersect.rs (`plane_spheroid_section_read`) | geom_brep::SectionPoseRead::PlaneSpheroidGap | the spheroid's support along the plane's normal, `√(a²·\|n × axis\|² + c²·(n·axis)²)`, less the center-plane distance: the distance to the tangent plane beside it | m | OK |
| intersect.rs (`plane_spheroid_section_read`) | geom_brep::SectionPoseRead::PlaneSpheroidRim | the sine of the plane's normal to the axis × the wall's radius of curvature about the axis at the section: how far along the wall the section stands from the parallel | m | OK |
| geom `surfaces/radius.rs` (`Radius::of`, the cylinder's and the sphere's radius witness; each producer's row is `geom::rows::RadiusMint`'s) | surface_radius_positive / offset_radius_floor (`geom_brep::offset_surface`) / axis_vertex_radius (`sweep`'s revolve, a profile vertex's radial coordinate) / blend_cylinder_radius (`sweep`'s blend, a band cylinder's radius: predicate 3 on a straight spine) | the radius a cylinder or a sphere stores, decided positive on the run's band where the surface comes to exist (DESIGN `[sizes]`) | m | OK |
| geom `surfaces/ring.rs` (`RingTorus::of`, the torus's ring witness, which `Surface::Torus` and its spiric `Curve3::Spiric` hold; the tube's row is the producer's, `geom::rows::RadiusMint`'s) | torus_tube_positive (a stated or derived torus: STEP import, the revolve's wall, the blend's corner) / offset_radius_floor (`geom_brep::offset_surface`) / ring_torus_convention | the tube `r`, then the ring half `R − r`, decided positive on the run's band (the file's at import) where the torus comes to exist (DESIGN `[sizes]`) | m | OK |
| geom `surfaces/spheroid.rs` (`SpheroidRadii::of`, the spheroid's witness, which `Surface::Spheroid` holds; minted by `sweep`'s revolve at the wall of an ellipse arc centred on the axis) | geom::SpheroidEnd::Equatorial / geom::SpheroidEnd::Polar | the equatorial radius `a`, then the polar radius `c`, each decided positive on the run's band where the radii come to exist (DESIGN `[sizes]`) | m | OK |
| geom `surfaces/elliptic.rs` (`reads_round`, the choice of form that `Surface::over_ellipse` and `Surface::swept_from_conic` make; STEP import calls the second) | geom::CylinderForm::Round | `2\|a − b\|` for the right section's semi-axes: twice what the mean circular cylinder's normal turns by at the lever of its radius, so that a smooth joint keeps half of ε. Zero takes the circular form, and in the band or past it the elliptic one, which is exact, so it never refuses | m | OK |
| geom `surfaces/sheet.rs` (`SpindleSheet::of`, the spindle sheet's witness, which `Surface::Spindle` holds; minted by `sweep`'s revolve at a wall whose arc reaches the axis) | spindle_tube_positive / spindle_far_end / spindle_not_sphere / spindle_horn_end | the tube `r`, then the range `−r < R ≤ r`, `R ≠ 0` of the signed `R`: `R + r` decided positive, `R` decided nonzero (its sign the side the sheet keeps), `R − r` decided negative or zero, each on the run's band where the sheet comes to exist (DESIGN `[sizes]`) | m | OK |
| intersect.rs (`plane_sphere_section_read`) | ps_center_gap | the section radius `√((r−\|s\|)(r+\|s\|))`, whose sign is the gap's; it is then minted (`geom_core::Size::new`), and a root past the range refuses there (`SectionError::Size`), not here | m | OK (GERM conic-constructions audit) |
| intersect.rs:834–882 | cc_* (`cc_radius_equality`, `cc_axes_parallel`, `cc_coaxial` and `cc_coaxial_floor`, `cc_parallel_gap` and `cc_parallel_gap_floor`, `cc_axes_coplanar`) | lengths / sin×extent / common-perpendicular; the coaxial distance and the gap each summed with the axes' sin×lever (`decide_across`) | m | OK |
| geom-brep elliptic_wall.rs (`plane_elliptic_classified`, a plane's cut of an elliptic cylinder) | geom_brep::SectionPoseRead::PlaneEllipticRound | the difference of the cut's two semi-axes, a choice of form: Zero stores the section's circle, and in the band or past it the ellipse, which is exact, so it never refuses | m | OK |
| geom-brep elliptic_wall.rs (`wall_reading`, the within-band reader's stage on an elliptic cylinder) | geom_brep::WithinBandRead::EllipticRange | the greatest end of the enclosure of a carrier's signed distance from the wall over its span, each distance bounded through the wall's two semi-axes | m | OK |
| intersect.rs:2232/2246/2276/2327/2337 (`plane_cone_section`) | pn_apex_on_plane, pn_apex_section (and `pn_apex_section_floor`), pn_apex_point_reach / pn_apex_pair_reach / pn_apex_tangent_reach, pn_axis_normal, pn_conic_type | m·unit, the apex gap (`pn_apex_on_plane`); trig diff×extent, summed with the apex gap (`pn_apex_section` and its floor, `decide_across`), and alone off the apex (`pn_conic_type`); the apex gap with its own rounding, \|δ̂\| + 2.5·EPSILON·Σ\|(apex − origin)ᵢ·nᵢ\| (m), over \|D\| (`apex_start`), the off-apex ellipse's farthest point from the apex (`pn_apex_point_reach`) and where the hyperbola's far branch starts (`pn_apex_pair_reach`, the lesser of that and a sum of lengths over the reach's window along the axis, `pair_bound`: a nappe's start less the window's least distance from the apex, clamped at zero, plus twice the apex gap over σ + √max(σ² − 2s\|δ\|/(ρ·sin α), 0), plus the served lines' rounding, EPSILON/2·((3 cos α + 4 sin α + 6s·sin α)/σ + 5 sin α/s + 12 sin α + 3) levered by the window's farthest distance from the apex), and over sin α·s + cos α·\|c\|, where the section starts nearest the apex (`pn_apex_tangent_reach`); sin×rim r | m | OK |
| aperture.rs `decided_open`, a cone's aperture, read before any pose trilean at six sites: intersect.rs `plane_cone_section`, `coaxial_cone_sphere`, `coaxial_cone_torus`, `cone_cylinder_section`; pair_section/cones.rs `carrier`; pair_section/cone_torus.rs `ConeTorusPose::decide` | `SectionPoseRead::{PlaneConeSin, PlaneConeCos, ConeSphereSin, ConeSphereCos, ConeTorusSin, ConeTorusCos, ConeCylinderSin, ConeCylinderCos}`, `ConeDecision::{ApertureSin, ApertureCos}`, `ConeTorusRead::{ApertureSin, ApertureCos}` | `sin α` and `cos α`, each levered from the apex: over the reach (`Reach::lever_from`), the caller's lever from below (the two coaxial forms), the region (`ExtentBall::lever_from`; the cylinder and `carrier`), or twice the torus's own ball (`pair_section::torus::lever`) | m | OK (levered door; a division guard and a convention clause, not conditioning questions) |
| intersect/conic_arc.rs (`OpenConicSection::branch_at`) | pn_conic_branch | the seed's signed distance from the hyperbola's conjugate axis in the plane, `((P − F)·û − cδs/K)·sign(δσ)` | m | OK (new in OFFSET conic arc) |
| intersect/conic_arc.rs (`ConicBranch::arc`) | pn_conic_window_on | a window end's distance from the branch's point at its height | m | OK (new in OFFSET conic arc) |
| intersect/conic_arc.rs (`ConicBranch::arc`) | pn_conic_window_span | the distance between the window's two minted ends | m | OK (new in OFFSET conic arc) |
| intersect.rs `plane_torus_section` | pt_axis_in_plane / pt_axis_plane_gap (and `pt_axis_plane_gap_floor`) / pt_axis_normal / pt_cap_gap (and `pt_cap_gap_floor`) | sin×extent; the stand-off `n·(q − c)`, summed with the meridian circles' lean `r·(a·n)` (`decide_across`): each circle stands at most that sum off the plane, at any extent; sin×(R + r); r − the depth `d/(a·n)` of the plane's crossing of the axis (independent of where its origin is stored), summed with sin×(R + r) (`decide_across`): each circle is minted at that crossing and stands at most sin×(R + r) off the plane | m | OK |
| intersect.rs `cone_cylinder_section` | coc_axes_parallel / coc_coaxial / coc_coaxial_floor | sin×extent (extent the region's far side from the apex); the apex's distance from the cylinder's axis plus the swing, and less it for the floor (`decide_across`), the swing the most that distance moves over the region's window along the cone's axis, run out to each listed circle's station (`separation_swing`), plus R·sin² of the axes' angle | m | OK — the family prefix is `coc_`, not `cc_`: `cc_*` is cylinder×cylinder's glob two rows above and would over-match. Its aperture clauses are `decided_open`'s row. Which circles are listed is no decision (flagged row F72) |
| edge_nurbs.rs (`plane_nurbs_limbs`, `spline_crossing`'s `foot_transversality`, a plane's arm, at the image's feet at the interior stations of the edge's own interval; through `dihedral::decide_reported`) | plane_nurbs_transversality | `sin θ` of the plane's normal against the wall's `du × dv` (`normal_angle_sine`, both normalised), levered by `ssi::point_arm`'s `extent / max(1, κ·extent)` = min(extent, 1/κ), κ the wall's largest principal curvature at the foot (1/m) | m | OK (levered door; `ssi_transversality`'s comparand at the plane × NURBS lane's own samples. The reported minimum is `plane_nurbs_transversality_reported`, a `gate_measured` name outside this table) |
| edge_nurbs.rs (`spline_crossing`'s `foot_transversality`, a curved partner's arm; through `dihedral::decide_reported`) | curved_nurbs_transversality | `sin θ` of the partner's gradient at the wall's foot (a sphere's, cylinder's or torus's `implicit_gradient`) against the wall's `du × dv` (`normal_angle_sine`, both normalised), levered by `ssi::point_arm`'s `extent / max(1, κ·extent)` = min(extent, 1/κ), κ the larger of the partner's largest normal curvature and the wall's largest principal curvature at the foot (1/m) | m | OK (levered door; `ssi_transversality`'s comparand, as the 1×2 trace reads it, at the curved-partner × NURBS lane's own samples. The reported minimum is `curved_nurbs_transversality_reported`, a `gate_measured` name outside this table) |
| dihedral_side.rs (`spline_normal`, a spline face's foot of a shared edge's point; through `dihedral::decide_magnitude_reported`) | dihedral_side_foot | `‖S(u*, v*) − p‖`, the projection's own distance at `T` | m | OK (a nonnegative length on the magnitude door: zero puts the point on the spline face, positive refuses it off the face. The side itself is decided by `enters_material` over the folded arm) |
| dihedral_side.rs (`spline_normal` through `near`, a spline face's foot against the chart's irregular points; through `dihedral::decide_magnitude_reported`) | dihedral_side_regular | `‖m‖·‖S_x‖/‖∂_x m‖` for `m = S_u × S_v`, least over the two directions and folded with the reach: the arc along `x` to where `m` vanishes (twice it at a kink) | m | OK (a nonnegative length on the magnitude door: positive reads the foot as regular; zero, in band or poison (`m` and its change both zero) escalates `Crease`) |
| dihedral_side.rs (`creases_near`, a spline face's foot against each line its normal may not be continuous across, through `dihedral::decide_magnitude_reported`; and `chart_station_jets`, a station of check 4's whole-edge fold against each such line it does not lie on in the chart, through `dihedral::decide_positive`) | dihedral_side_crease | `‖S(c, v*) − S(u*, v*)‖` (or the `v` twin), the point's distance from a crease run or a chart's end along the iso line through it (at a station, the farther of the two ends; in `pinched`, from the middle of each span of that line, one of them positive where the ends meet as a seam and not a pinch) | m | OK (a nonnegative length. On the magnitude door, positive reads the foot's span, zero or in band escalates `Crease`, but at a closed chart's smooth seam, `dihedral_side_crease_fold`'s to say. On the positive door at a station, positive reads the station's own sheet; zero or in band is another sheet of the chart beside the station in space, and escalates the fold at `WedgeRung::Normal`) |
| dihedral_side.rs (`side_of_line`, a corner's bounding edge's pcurve box against each crease line it lies on: how far the box reaches past the line on either side; through `dihedral::decide`) | dihedral_side_crease_side | `(hi − c)` or `(c − lo)` (the seam twin `(lo − first)`, `(last − hi)`), signed, metered by `Margin::metered` at `InfSpeed(‖S_x‖)` read on that side's span: the box's reach past the line in meters | m | OK (a signed parameter difference times the chart's speed across the line on the side it reaches into, on the sign door: positive is past; zero or negative is not, so a box ending a hair on the line's far side reads as not past at any speed; in band refuses `Crease` with the decision's own reading) |
| dihedral_side.rs (`one_normal`, a corner that may hold both sides of a crease, and a foot on a closed chart's seam: whether the one-sided normals there are one; through `dihedral::decide_magnitude_reported`) | dihedral_side_crease_fold | `‖nᵢ − nⱼ‖` for every two sides, two unit normals' chord (dimensionless, the angle between them to first order), by `Margin::levered` at the reader's reach, or in `classify_seam` at the longer of the chart's and the farther face's | m | OK (an angle times its lever arm, a displacement over the face's extent: zero reads the normals one; positive refuses `Crease` with the line's reading; in band refuses with its own) |
| collapsed_normal.rs (`at_corner`, a spline face's corner against each collapsed side of its chart; through `dihedral::decide_magnitude_reported`) | dihedral_side_regular | the greater of `‖S(u, v) − pole‖` and the corner's parameter off the side times `‖S_x‖` across it | m | OK (a nonnegative length on the magnitude door: zero reads the corner at the pole; positive or in band leaves it to the jet's own readings, which refuse a corner in band of the pole) |
| collapsed_normal.rs (`one_way`, the rays a chart leaves its collapsed side along, span by span of the side; through `dihedral::decide_magnitude_reported`) | dihedral_side_pole_opens | `max ‖dᵢ × dⱼ‖ / max(‖dᵢ‖, ‖dⱼ‖)`, `dᵢ` the second control row less the pole: the shorter ray's end off the longer ray | m | OK (a nonnegative length on the magnitude door: positive lets the products say a direction; zero reads none, and the corner refuses `Crease`; in band refuses with its own reading) |
| collapsed_normal.rs (`one_way`, whether the normal turns along a collapsed side; through `dihedral::decide_magnitude_reported`) | dihedral_side_pole_turn | `‖nᵢⱼ − n‖`, the chord between a product's unit direction and their sum's (dimensionless), by `Margin::levered` at the reader's reach | m | OK (an angle times its lever arm: zero at every product reads one normal of the whole side; positive cuts the side finer, and in the end refuses `Crease`; in band refuses with its own) |
| dihedral_side.rs (`conditioned`, a spline face's jet at a station of check 4's whole-edge fold, or beside a line there, against the chart's irregular points; through `dihedral::decide_positive`) | dihedral_side_regular | `‖m‖·‖S_x‖/‖∂_x m‖` for `m = S_u × S_v`, least over the two directions and folded with the reach (`irregular_reach`, the foot gate's length at the station's parameters) | m | OK (a nonnegative length on the positive door: positive reads the jet's normal; zero or in band escalates the fold at `WedgeRung::Normal`. A one-point estimate, not a bound on the distance to an irregular point) |
| dihedral_side.rs (`conditioned`, the same jet's tangents against each other; through `dihedral::decide_positive`) | wedge_chart_conditioning | `‖S_u × S_v‖ / (‖S_u‖·‖S_v‖) · reach`, the sine of the tangents' angle levered at the reach | m | OK (an angle times its lever arm on the positive door: positive reads the normal off the two tangents; zero or in band escalates at `WedgeRung::Normal`) |
| dihedral_side.rs (`chart_station_jets`, a station's chart parameter against each crease run's and each domain end's; and `CreaseLine::is_beside`, a corner's chart parameter against a line near it in space; through `dihedral::decide_magnitude_reported`) | wedge_chart_line | `\|p − c\| · ‖S_x‖`, the parameter gap metered at the chart's speed across the line | m | OK (a nonnegative length on the magnitude door: zero or in band puts the station on the line, read on its sides; positive is off it. Two lines of one direction at a station escalate under the same name) |
| dihedral_side.rs (`chart_station_jets`, a station near a domain end whose walk reads a side past it: whether the chart closes there; through `dihedral::decide_magnitude_reported`) | wedge_chart_closed | `max(‖S(c₀) − S(c₁)‖, maxⱼ ‖P₀ⱼ − Pₙⱼ‖)`: the two ends' distance along the iso line through the station, and between their control rows (a clamped chart's end curves), the farther | m | OK (a nonnegative length on the magnitude door: zero is a closed chart's seam, read on both its sides; positive is an open end, the face's one side; in band escalates at `WedgeRung::Normal`) |
| dihedral_side.rs (`chart_station_jets`, an edge's image at a line: whether it crosses it; through `dihedral::decide`) | wedge_chart_crossing | `a · ‖S_x‖ · reach/‖τ‖` for `τ = a·S_u + b·S_v`, the tangent's component across the line, metered at the chart's speed and levered at the reach per unit of the station's tangent | m | OK (a signed length: positive or negative crosses the line that way, read before and after on the spans it leaves and enters; zero or in band runs along it, read on its loop's side) |
| dihedral_side.rs (`chart_station_jets`, an edge running along a line: which side its loop's material lies on; through `dihedral::decide_nonzero`) | wedge_chart_loop_side | `±b · ‖S_y‖ · reach/‖τ‖`, the loop's left across the line (the tangent's along-line component rotated, signed by the half-edge's walk), metered and levered as the crossing | m | OK (a signed length on the nonzero door: its sign and the face's sense pick the span the face lies in; zero, in band, or a walk whose half-edge is unknown escalates at `WedgeRung::Normal`) |
| edge_wedge.rs (`StationStop::escalation`, a spline face given no image of a station on its chart) | wedge_chart_image | none: the kernel holds no value, so an unreadable margin goes through `dihedral::decide_positive` (`dihedral_side::unread`), which logs it and never classifies it positive | — | OK (nothing is decided: the fold escalates at `WedgeRung::Image`, which check 4 reports as a limit of the kernel) |
| edge_wedge.rs (`WedgeWalk::covers`, a crease every station beside a spline face agrees on, its sign carried across each span) | wedge_chart_span | `Margin::levered(max over the span's stations s of (x_s·(1 − Θ²/2) − w⊥_s·Θ) − (Δn₊ + Δn₋), arm)`: one station at an edge's end span, two between stations; `x_s` the station's `|(n̂₊ × n̂₋)·τ̂|` and `w⊥_s` the part of `n̂₊ × n̂₋` square to `τ̂`, the least and greatest over its reads, dimensionless; `Θ = κ·L` the carrier's curvature bound (1/m) times its length bound over the span (m), the angle its tangent turns, dimensionless; `Δn` how far each face's unit normal turns over the span in radians (a spline chart's shape-operator norm in 1/m times the path its image's boxes carry in m; an analytic face's `L/(ρ − ε)`), dimensionless; levered at the stations' least folded arm, metres. Unreadable where a face has no bound over the span (`dihedral_side::unread`), and for a seam or a wedge end beside a spline face, which no span carries | m | OK (decided positive through `dihedral::decide_positive`: the crease's sign carries over the span; otherwise the fold escalates at `WedgeRung::Span` with this margin, which check 4 reads as an unmarked edge with no class and no finding) |
| contact.rs (`touch`) | ContactRead::Touch / ContactRead::TouchStraddle | the reader door's question (`geom_core::k_stats::asked_bare`), under the first name alone: whether a sine's magnitude over a stretch is zero at the reach, Zero yes and Positive no, answered by its bound at the reach's two bounds (`decide_at_reach`, which decides under the same name) or by its form's identity (F84). The margin is the attempt's: the sine, dimensionless, levered at a bound of the reach, metres. An escalation keeps the attempt's margin and finality; one whose two bounds disagree goes to the caller as `TouchStraddle` | m | OK (an angle times its lever arm) |
| contact.rs (`PosedRow::of`, which way an edge runs along the row of a spline wall it shares; through `dihedral::decide_nonzero`) | contact_row_way | `Σⱼ (clampⱼ(u₁) − clampⱼ(u₀)) · sⱼ` over the row's knot spans `j`: `u₀`, `u₁` the row's parameters at the edge's two ends, `clampⱼ` to the span, `sⱼ` the row's greatest speed over it (`span_speed_upper_bounds`, metres a parameter) | m | OK (a signed length, a bound from above on the length the edge runs: its sign is the way along the row; zero or in band escalates) |
| contact.rs (`EdgeSpans::place`, two breakpoints' places on an edge, of the edge's curve, of either wall's row, or an end of the edge; through `dihedral::decide`) | contact_row_span | `Σⱼ (clampⱼ(b) − clampⱼ(a)) · sⱼ` over the edge's knot spans `j`, `a` and `b` the two parameters, `sⱼ` the edge's greatest speed over the span (metres a parameter) | m | OK (a signed length, bounded from above: positive puts them apart, zero makes them one place, and in band the cut between them is open and is read in every order) |
| contact.rs (`spans_within`, that the edge runs past the band along its spline carrier; through `dihedral::decide`) | contact_row_span | the same stretches summed over every span; which of the stretches at its ends are read is a choice, flag F68 | m | OK (a length no less than zero, bounded from above: positive reads the carrier; zero or in band escalates) |
| contact.rs (`settle_open`, a pairing over an open cut that reads otherwise than the pieces beside it) | contact_row_order | none: the kernel holds no value (`dihedral_side::unread`) | — | OK (nothing is decided: the edge has no class) |
| contact.rs (`stretches`, an open cut with more pairings than are read) | contact_row_pairings | none: a bound on the work, no value (`dihedral_side::unread`) | — | OK (nothing is decided: the edge has no class) |
| edge_nurbs.rs (`probe_pick` through `first_within`; the label is `pick_arc_rim`'s) | pcurve_iso_arc_row_direction | the largest of the carrier's three 3-D distances from the chart's point at a candidate image's own parameter — at the edge's two ends and a quarter span in — over the four closed-form arc-rim images (two rows × two `u` directions), then the measured ones | m | OK (`Margin::of` a distance; as `pcurve_iso_line_rim`: only a decided `Zero` selects, an escalation is deferred, and the arc-rim certification follows the selection) |
| pcurve_cache.rs (`Placement::turns`) | pcurve_chart_placement | (angle − mark)×the angle's lever through `Margin::metered` (the lever an `InfSpeed`: for the azimuth, the farthest of three sampled reaches, a floor on the span's largest azimuth rate and not on the rate everywhere, which the placement needs since every outcome of its marks is a placement of the same curve (`Levers`); the tube angle's minor radius and the latitude's sphere radius, each the exact rate), the half-period marks about the window's centre (`Period::decide`); one expression, the read's one cut being the window's (`pcurve_chart_cut_side`) | m | OK (metric door, clause (iii)) |
| pcurve_cache.rs:1268 | pcurve_map_residual | mapped point distance | m | OK |
| pcurve_cache.rs:1964 | pcurve_interval_forward (harmonic) | span × param_rate | m | OK |
| pcurve_cache.rs:1894 | pcurve_interval_meter (fitted/iso gate) | carrier parameter extent × param_rate (a NURBS net's knot domain × its certified speed lower bound) | m | OK (metered door; the collapsed-arm gate) |
| pcurve_cache.rs:2382 / :2868 | pcurve_interval_forward (fitted / iso) | span × param_rate — a NURBS carrier's rate IS its certified speed lower bound | m | OK (metered door; the meter gated at :1894) |
| pcurve_cache/projected.rs (`run_projected_checks`, check 2) | pcurve_azimuth_period / pcurve_azimuth_period_straddle (projected; its only site, the closed-form lanes' gone with the edge certificate's `interval_span_winding`, PCERT B2a) | each channel's sweep over the swept box against one turn through the turn rule (`Period::turn`'s row): a cylinder's azimuth at `Exact(r)`; the sphere's, torus's and cone's at `Bounded(azimuth_lever_inf, chart_sup_arms_at)` — `r·cos v` at the box's widest latitude, `R − r`, the cone's least `|v|·sin α` below, `r`, `R + r`, the cone's `v_sup·sin α` above; the tube's at `Exact(minor)` | m | OK (asked "not over", `Period::not_over`: `Short` and `Whole` admit, `Over` refuses; an undecided reading the sup reads definitely positive is short and its escalation superseded (`TurnUndecided::not_over_at_sup`); any other escalates, an overshoot only the sup reads past the band included) |
| pcurve_cache.rs (cylinder arm; `ruling_miss`, `radial_amplitude`) | pcurve_chart_radial_moving | a line: the meridian form's own miss, check 4's two terms for it: its greatest distance over the span from the ruling through its origin, where the form places it (`‖dir × axis‖`, m per parameter unit and exact, × the span's reach from the origin `max(\|t0\|, \|t1\|)`, through `Margin::metered`), plus that ruling's radial standoff from the wall (`norm_gap(R, w_r)`, metres), the form imaging it at the chart's radius; a conic: its radial pair's exact sup (metres) | m | OK (metric door for the line, clause (iii); one home with props and the boolean, `ruling_miss`. The exact rate makes the product the distance itself, read on either side. The per-unit-parameter reading it replaced was FIXED in M6-3 for conics and left a line's radial speed; PCERT one-ruling-reading) |
| pcurve_cache.rs:1680/1772/1791 | pcurve_chart_orientation / sphere meridian | m² ÷ radius | m | OK |
| pcurve_cache.rs:1752 | pcurve_sphere_chart_frame | m at :1770, dimensionless at :1836 (tie-break) | mixed | FLAG (note N5) |
| pcurve_cache.rs:1759–1829 | pcurve_sphere_chart_* | m-scaled coefficients / rooted | m | OK |
| pcurve_cache.rs (iso lane, M7) | pcurve_iso_boundary / iso_axis_u/v / iso_domain | chart-param values/extents/overhangs × stretch bounds (m per chart unit); two `pcurve_iso_boundary` verdicts that are not zero, or one in band (a lane choice, D3), route the seam class through a `pcurve_iso_domain` decide of the fixed channel's overshoot (× `stretch_u`; a column outside the domain refuses typed) to the collapsed-row hull (an interior column, `nurbs_iso::interior_iso_u`), which carries no drift slack (the held channel is the image's line, by structure) and no snap term; `pcurve_iso_axis_u`/`_v` decides the MOVING channel's extent `|rate| · span` alone (× its own stretch), the held channel being a variant and not a decision | m | OK (**`metered_sup_between` door**: `stretch_ends` answers the chart's sup stretch by its two ends over the box, and every row here meters an overshoot, a snap slack or a travel by both) |
| pcurve_cache.rs (iso lane, seam class) | pcurve_iso_seam_sense | the image's travel along its line `rate · span`, `metered_sup_between` by the moving channel's stretch | m | OK (which way a seam-class image runs its column: a wrap edge laid against the column is compared against the column run back) |
| pcurve_cache.rs (ARC-RIM iso class, M8-3) | pcurve_interval_forward / pcurve_iso_boundary | span × `param_rate` = arc LENGTH (the class's carrier is a `Curve3::Circle` by construction, so the rate is the radius); the sub-arc weight residual `w − cos(h/2)` metered at the radius | m | OK (metered door, so an `InfSpeed`: the class's rate is a circle radius, an exact rate and therefore an inf bound, and it cannot be poison — which is why it carries no meter gate. The arc rim's chart-column knot deviation, metred through `stretch_u`, takes `metered_sup_between` with the rest of the iso lane) |
| pcurve_cache.rs (every lane's check 4, `envelope_verdict`) | pcurve_envelope | certified sup bound (m), decided as a `Held` number (`Margin::held`): a net's and a fit's is computed from its hull's `f64` bounds, a closed form's from readings alone; on the seam class the traversed row's control-difference hull, a boundary row's copy or an interior column's de Boor collapse (each collapsed control point encloses the exact one at the interval scalar, so the hull's upper end still bounds the sup) | m | OK (added by the clause-(i) migration). An upper bound on a magnitude, on every lane that decides it: Zero certifies (`Margin::upper_bound`). Where it does not, the largest miss measured at a point of the pair (m) is read in the same decision (`k_stats::decide_measured`): Positive is that miss shown, and anything else is undecided between the two |
| pcurve_cache/projected.rs (`net_incidence`, `apex_reading`, `projected_envelope`) | pcurve_projected_lever and the envelope's terms | a part's lever and the Lipschitz floors `r − incidence − d`, `ρ_lo − d` (m), and the terms they divide (m), each a `Held` number that a span's `f64` bounds go into; decided positive or left undecided (`Margin::lower_bound`: every bound in one pulls it down) against the band, or against the enclosure's sign band for an image with an apex end | m | OK (a sign band holds no length against the number, as `Positivity::positive` says) |
| pcurve_cache.rs (fitted lane, `MapResidualHermite` statement) | pcurve_envelope_hermite | the sphere general-circle image's Hermite sup bound, re-derived by the lane's door (`admit_fit`, which admits a fit; `certify_fitted` is gone) (m); refined to `ε/4` by `sphere_circle_image_lane`, so ε-coupled by construction and judged by `tools/k-lint`'s `CONSTRUCTION_COUPLED` | m | OK |
| pcurve_cache.rs (chart derivation, M6-3) | pcurve_cone/sphere/torus_chart_axial / _centered | axial displacement sums; radial-offset norms | m | OK (added by the clause-(i) migration; `pcurve_chart_radial_moving` has its own row) |
| pcurve_cache.rs (chart derivation) | pcurve_chart_orientation / sphere/torus_chart_meridian | oriented area a×b·n̂ over its radius lever (m²/m) | m | OK (over_lever door; added by the clause-(i) migration) |
| pcurve_cache.rs (chart derivation, CAVITYDIAG, `cylinder_rim_axial`) | pcurve_cylinder_chart_axial | a moving carrier's axial `cos t` and `sin t` terms on a cylinder's chart, `√(a² + b²)` (`harmonic_sup_scalar`; the terms are displacement components along the unit axis, metres) | m | OK (new in CAVITYDIAG; the cylinder's twin of the cone arm's `pcurve_cone_chart_axial`). Asked only where both terms are enclosures holding zero and not both exactly zero, so `f64` never reaches it; only a definite `Zero` writes them as zero, the rim's height then a constant; anything else keeps them as computed |
| pcurve_cache.rs (chart derivation) | pcurve_cone_chart_nappe (h0/h data) | axial heights (m) | m | OK; the hs COSINE fallback is FLAG F13 |
| pcurve_cache.rs (cone arm, line; `ruling_miss`) | pcurve_cone_chart_ruling | the line's greatest distance over the span from the generator its anchor names (through the apex along the unit `ĝ`): `max(‖(p(t0) − apex) × ĝ‖, ‖(p(t1) − apex) × ĝ‖)`, exact since a distance from a line is convex along a line; it is the generator closed form's own miss | m | OK (norm door on point differences; D3 lane choice: Zero the closed form, in band or definite the general lane. An anchor on the axis names no generator and takes the general lane unread) |
| pcurve_cache.rs (`spiric_chart_pcurve`, torus arm) | pcurve_spiric_chart_axis | `chart.axis · carrier.axis`, a cosine of unit vectors, levered at the chart's `major_radius` | m | OK (**`levered` door** — a dimensionless cosine is metered by MULTIPLYING an arm; `over_lever` divides a measure by one and is for an oriented area over a radius. Zero refuses — a torus whose axis is perpendicular to the carrier's is not the torus this spiric sections) |
| pcurve_cache.rs (`spiric_chart_pcurve`, torus arm) | pcurve_spiric_mint_center | `‖chart.center − carrier.center‖`, bare (metres) | m | OK (decides the image's `WallTorus` tag: Zero is the carrier's own torus, either sign the mirror through the cutting plane. Not a certificate — check 1's `pcurve_spiric_chart_center` then gates the chart against the tagged torus, so a chart that is neither refuses there) |
| pcurve_cache.rs (`run_spiric_checks`, check 1) | pcurve_spiric_chart_center / _chart_major / _chart_minor | the CHART torus's centre, `R` and `r` against the torus the image's `WallTorus` tag names (the carrier's own, or its mirror through the cutting plane, centre `WallTorus::center`), bare (all three are metres) | m | OK; Zero required. The identity is a statement about the map, so the chart being that torus is its premise — and what the band admits is priced into check 4 rather than discarded |
| pcurve_cache.rs (`run_spiric_checks`, check 1) | pcurve_spiric_chart_other | `‖chart.center − c_other‖`, the chart's centre against the OTHER of the two tori that hold the oval, bare (metres) | m | OK (read only after `pcurve_spiric_chart_center` fails and the radii and tilt gates hold: Zero is a chart that is the other torus, refused as a mismatched image rather than as off the chart; anything else refuses off the chart) |
| pcurve_cache.rs (`run_spiric_checks`, check 1) | pcurve_spiric_chart_tilt | `\|chart.axis × carrier.axis\|`, a sine of unit vectors, levered at the chart's `R + r` | m | OK (levered door; PARALLELISM only — which of the two directions the frame takes is `pcurve_spiric_chart_axis`'s decision at the mint, and a wrong sign is a whole-span displacement the schedule sees at every sample) |
| pcurve_cache.rs (`run_spiric_checks`, check 1) | pcurve_spiric_major / _minor / _offset | the image's stored scalar minus the CARRIER's own, bare (all three are metres) | m | OK; Zero required, and whatever the band admits is carried into check 4's envelope through the `f` drift bound rather than discarded |
| pcurve_cache.rs (`run_spiric_checks`, check 1) | pcurve_spiric_sense | `\|sense\| − 1`, dimensionless, levered at `azimuth_lever` | m | OK (**`levered` door**, so the Zero window is `\|η\| ≤ ε/(R + r)`; Zero required, and the residue is metered into the envelope on BOTH channels — `v` at the chart's minor radius over the parameter reach, `u` at `R + r` over `atan2`'s own `π` range) |
| pcurve_cache.rs (chart derivation, through `geom::Azimuth`: the decision itself is `stable_azimuth`'s, in `crates/geom/src/azimuth.rs`) | pcurve_chart_cut_side (the direction's signed distance across the principal window's cut line, `y·cos s − x·sin s` with `s` the window's start: which `atan2` formula keeps its cut off the direction; it was `pcurve_chart_azimuth_frame`, decided on `x`'s sign, a second cut at the landmark −π/2) / sphere_chart_pole_frame / polar & meridional rates | metres where the caller passes a radial at its length; dimensionless where it passes a unit direction (the Villarceau `t0`, the sphere meridian's `α`, the cylinder ruling, its radial offset over the chart's radius (`ruling_direction`), the cone ruling, whose F13 fallback is a UNIT radial's projection). Tie-break-only either way (N5: the trilean picks between two formulas identical mod τ — verdict-neutral), and that lane is F13-flagged one decision earlier. **Logged at the caller's band, not F31, because a window read rests on it:** the two formulas are equal modulo a turn, but `principal`'s answer is one copy in its window, and the decision fixes which. A direction within the band of the cut reads the window's closed end, the copy placement's tie-break takes (`placement_rows::a_direction_on_the_windows_cut_reads_its_closed_end_at_every_scalar`). Decided at `Band::least()`, such a direction reads either end by its rounding (measured 2026-11-06: that row reds at f64, reading `−1` for `τ − 1`, and nothing else in the workspace `ci` set moves at ε = 1e-9 or 1e-12). Which directions ask it, and what one of no length and a box about it read, is `principal`'s doc. `Azimuth::near` asks no such question, since it renames onto the reference, and is F31's | m (mixed on the F13 lane) | OK as tie-break (N5; row corrected at the clause-(i) fix pass, review MIN-1) |
| props/curved.rs (`require_rim_incidence`; the iso parses) | props_rim_axis_parallel / props_rim_center_on_axis | sin×r_c; perpendicular offset | m | OK (the circle's deviation from the iso rim, not its distance from the surface, so a miss is the inventory's, `NotIsoRectangle`, on every kind: each parse decides incidence at the true distance first, the cylinder under `props_cylinder_circle_*` and the cone under `props_cone_circle_*`. Pinned in `tests/iso_parse_incidence.rs`) |
| props/curved/spheroid.rs (`Stretch::edge`, a parallel; `Stretch::edges`) | props_rim_fit / props_sphere_loop_closed | a parallel's distance from its spheroid to first order: its image's stand-off from the sphere of radius `a` it is carried to, over the rate that grows at along the spheroid's normal (`Stretch::stand_off`); the gap between two edges as stored. The sphere's own reading of a loop's closure on the images (`props_sphere_loop_closed`) is times `min(1, c/a)`, the least a carried length is of the face's own (`SphereMetre`); its readings of a circle are of one that lies on it, and the shape parse's of an exact iso circle (`IsoEdge`) | m | OK (the first in the spheroid's own metres, the second no longer than it) |
| props/curved/spheroid.rs (`Stretch::edge`, a meridian) | props_meridian_great | the largest of four: its centre's distance from the spheroid's, its extent along the axis less `c`, its extent across less `a`, and `(up·across)/(high + wide)`, the most a section turned in its own plane stands off (`(c − a)·φ` at a turn of `φ`) | m | OK (each zero on a meridian and a distance off it) |
| props/curved/spheroid.rs (`IsoFace::latitudes`) | props_rim_level | the chord between two latitudes on the spheroid's own meridian, `√((c·Δsin)² + (a·Δcos)²)`, signed by `Δsin` | m | OK |
| props/curved/spheroid.rs (`IsoFace::measure`) | props_sphere_face_area | `2·A·min(1, w) / min(P, 2a)`, `A` its sphere face's area, `P` its carried loops' length and `w` the area element's stretch at the mean of the face's sines (the middle one on an iso rectangle) | m | OK (from below: `A·w` is at most an oblate face's area and its loops are no longer than `P`; a prolate stretch shortens nothing) |
| props/curved/spheroid.rs (`Stretch::side`, any plane section) | props_rim_fit | a bound from above on the section's distance over its whole turn: the most that its image's `\|Dξ\|² − a²` reaches (`implicit::conic_form_sup`), over `a`, times `max(1, c/a)`, the most that the stretch lengthens a length | m | OK (never less than the distance; its zero alone is read, and any other reading refuses the side) |
| props/curved/spheroid/aslant.rs (`Stretch::distance`, any plane section; at a dual on its value, `rule.rs`'s `face`) | props_rim_fit | the section's farthest stand from the spheroid, enclosed: `\|x\|² − 1` along its image on the unit sphere, times `a/2`, over the rate it grows at along the spheroid's normal, `√(1 − s² + (a·s/c)²)`; from below at the middles of the arcs it is read over, from above over each whole arc, the farthest halved until the two are within a thirty-second of each other, or 512 arcs | m | OK (to first order the distance, its upper side within a twentieth, held in `aslant.rs`'s `a_conics_distance_is_its_farthest_points`) |
| props/curved/spheroid/aslant.rs (`spheroid_face_rounds`) | props_quad_face_extent | the enclosed area over the boundary's length at most, the quadrature lanes' own (`quad::run::face_extent`) | m | OK |
| props/curved/spheroid/apart.rs (`Stretch::along`: two edges of a face that share no vertex, by the planes that part them, and two that share one, by how far short of the other's plane an end stops) | props_sphere_edges_apart | the height of an arc, or of its end, over a plane, read on the unit sphere, times `a` over the rate at which that height grows along the spheroid square to the plane's section: the distance from the plane along the spheroid, to first order, and at most `a` where the spheroid is level with the plane | m | OK |
| props/curved/spheroid/apart.rs (`Stretch::far_apart`; `Stretch::part_once`, two arcs of one circle) | props_sphere_edges_apart | on the sphere, the distance between two arcs' middles less each one's reach, or the length of the circle that the two leave, times `min(1, c/a)`, the least that a length is stretched by | m | OK (from below) |
| props/curved.rs (`cylinder_boundary`) | props_cylinder_circle_tilt / props_cylinder_circle_off_axis | the circle's TRUE distance from the cylinder, `props_rim_fit` and the definite axis class held: tilted by `θ` (`cos θ = \|n_c·â\|`), `r_c·(1 − cos θ)`; centre `o` off the axis, `o`. Both attained | m | OK (the cone's pair at `α = 0`. Refused as `OffSurface`; pinned in `tests/iso_parse_incidence.rs`) |
| props/curved.rs (`require_on_cone`: the cone's flux lane and material sign, on every circle of every loop; the iso parse `cone_boundary`, before the iso pair) | props_cone_circle_tilt / props_cone_circle_off_axis | the circle's TRUE distance from the cone, the other two circle premises (`props_rim_fit`, the definite axis class) held: tilted by `θ` (`sin θ = ‖n_c × â‖`, `cos θ = \|n_c·â\|`), `r_c·(sin θ·sin α + (1 − cos θ)·cos α)`; centre `o` off the axis line, `o·cos α`. Both attained, by the point opposite the tilt and the point on the offset's side | m | OK (the lane reads a circle by its vector area alone, so it asks incidence, not whether the circle is the iso rim the iso parses' `props_rim_axis_parallel` / `props_rim_center_on_axis` read a level off. Those meter the deviation from that rim, `r·sin θ` and `o`, which the distance from the cone undershoots by `1/sin α` toward a needle and `1/cos α` toward the flat, and by the second-order `r·(1 − cos θ)` alone at the needle's limit, which a first-order `r·θ·sin α` would drop, admitting any tilt there. Refused as `OffSurface`; pinned at both ends of the half-angle range in `tests/props_cone_incidence.rs`) |
| props/curved.rs (`require_cone_ellipse`, from `require_on_cone`, on every ellipse of every loop) | props_cone_ellipse_nappe | a lower bound on the arc's axial height `|h|` above the apex over its span, in 128 equal pieces: on each, the larger of the midpoint's `|h_m|` less what the turned axis vectors can move it (`|A·axis|·X + |B·axis|·Y`) and the whole carrier's least `|h_m − A·axis| − ‖(A·axis, B·axis)‖`; the least over the pieces | m | OK (decided `Positive` before the incidence bound divides by it: an ellipse on the cone lies on one nappe clear of the apex, so a carrier that reaches the apex's plane is off the cone, refused `OffSurface`) |
| props/curved.rs (`require_cone_ellipse`, as above) | props_cone_ellipse_on_cone | an upper bound on the arc's distance from the cone over its whole span: on each of 128 equal pieces, `|Q|` bounded through its five coefficients about the piece's midpoint, over a lower bound on the second factor `ρ·cos α + |h|·sin α` of `Q = (ρ·cos α − |h|·sin α)(ρ·cos α + |h|·sin α)`; the largest over the pieces | m | OK (`Q = ρ²·cos²α − h²·sin²α` along a conic carrier is a trigonometric polynomial of degree 2; about a midpoint, in `x = cos δ − 1`, `y = sin δ` with `x² + 2x + y² = 0`, it has the unique form `k₀ + k_x·x + k_y·y + k_xx·x² + k_xy·x·y`, every coefficient zero on the cone, and `|x| ≤ 1 − cos δ_max`, `|y| ≤ sin δ_max` bound it — a bound over the span, not samples of it: the five-sample decide this replaced read the elevation at five span points and passed rings up to 584 bands off the cone between them on eccentric sections (PR 4744 review). `k₀` is the midpoint's own elevation times the second factor, and the quadratic form is taken from radial and axial parts apart, so the coefficients carry the rounding of points near the face — not of a carrier reaching far past it, nor of `cos²α·|w|² − h²`'s cancellation toward a needle. Pieces are many because an eccentric section's parameter is slow where it is sharp. Over-reads by the spread of `ρ`, `|h|` across a piece and the triangle inequality. On genuine sections the interval bound escalates only where `64·u·reach` is within about an order of magnitude of the band, and where it starts depends on where the pieces fall: at ε = 1e-12 a whole section at α = 0.5, far/near 1000, reach 570 m (`64·u·reach/zero` ≈ 8, u = 2⁻⁵²) answers stored over `[0, τ]` and escalates over `[π, π + τ]` (PR 4744 verifier); the review's sweep first escalated at ≈ 81 (1e-12) and ≈ 4 (1e-9), and a span starting elsewhere can escalate lower, as that ring does. At rest, tier 2 samples an `Intersection` or cone-`Chart` edge onto the cone over its span; an ellipse whose `Chart` description names the plane is placed on the cone by nothing at rest, the curved-face containment `validate_geometric` lists as unchecked. Refused as `OffSurface`) |
| props/curved.rs (`level_coincides`, `props_rim_level_group` call) | props_rim_level_group (Length) | level difference BARE (v is arc length) | m | RETIRED — the site is gone: the grouping lived in `du_of_rims`, deleted when its last caller, the cone's iso premise, retired (FLUX `cone-face-closed-form-runs-an-iso-premise-its-formula-does-not-need`). FIXED by #89's unit while it stood |
| props/curved.rs (`level_coincides`, `props_rim_level_group` call) | props_rim_level_group (Unit) | rooted (sin,cos) CHORD × `RimArms::level` (sphere ×R, torus ×minor) | m | RETIRED — the site is gone with `du_of_rims` (above). **N1 RETIRED** by S81 while it stood |
| props/curved.rs (`du_of_rims`) | props_du_consistent | Δu (rad) × `RimArms::azimuth` | m | RETIRED — the site is gone with `du_of_rims` (above) |
| props/curved.rs (`cone_apex_level`) | props_rim_only_extent | per kind, `require_extent`'s OWN comparand asked one step earlier: `sphere_extent_margin` — `(hi − lo)·R` — on the sphere, from the one helper both read; the bare slant difference `hi − lo` on the cone, as `require_extent`'s cone call reads it | m | OK (note N9: ONE comparand under TWO names, so a meridian-free rim-bearing sphere face records both; note N8 applies verbatim — the sine extent shrinks by `cos v̄` near the poles, in the FOLDING direction here, which is the direction that serves the cap) |
| props/curved.rs (`require_rim_only_closed`) | props_rim_only_closed | the rim spans' sum (an `Extent` sum) against one turn through the turn rule (`Period::turn`'s row) at `Exact(RimArms::azimuth)`, a whole turn admitted — the headroom `(τ − Δu)`, the arc a rim whose face folded a missing extreme fails to close by; the sphere's pole and the cone's apex share it, at each kind's own azimuthal arm (`R`, and the cone's first rim radius) | m | OK (the shape door's apex-fold guard, `require_iso_rectangle`; the flux arms read a closed loop by `props_loop_closed` and, on the cone, `props_cone_loop_winding`) |
| props/curved.rs (`require_rim_only_closed`) | props_rim_only_join | `‖p_end(i) − p_start(i+1)‖` over the group's arcs, cyclically — a point deviation, bare (metres already), the comparand `require_rim_incidence` meters an incidence with | m | OK (the tiling half of the closure guard: the sum says the spans total a turn, this says the arcs actually chain, and a sum without a chain covered half a circle and answered a whole cap) |
| props/curved.rs (`rim_side`, through `unanimous_rim_side` — the shape door's, `require_iso_rectangle`) | props_rim_side | per-kind: bare (Length) / × `RimArms::level` (Unit) | m | FIXED (#89's unit); note N8 open — the sphere margin reads the PRIMARY component (`lo + hi − 2·sin v`), an axial quantity that shrinks by `cos v̄` near the poles, refusing direction |
| props/curved.rs (`cylinder_windings`, `torus_chart_loop`: the closed forms' input to `closure::require_joints_closed`; `cone_loops`, through `closure::require_gap_closed`) | props_chart_junction_closed | `max(G − S, 0)` per junction, one value read once — `G = Σ lever·\|turn\| + \|flat\|`, the turn about each periodic direction from one edge's traversal end to the next's start the short way round (rad: about the axis, levered at the radius on the cylinder and at the after-point's distance from the axis on the torus; about the tube, levered at the minor radius), and the level gap on the cylinder (m); on the cone the gap in space, `‖end − start‖`, which has no period to take off and reads the apex with every other point (m); `S = 3ε`, the two carriers' ends about their vertex | m | OK (the periodic-chart closure decision on the closed forms' carriers: closed Zero, `ChartLoopOpen` on a definite Positive, escalated in band — the quadrature's rule below, with no end slack because a closed form's carrier ends where it is evaluated) |
| props/closure.rs (`loop_turns`, every closed-form loop on a cylinder, torus or cone chart; on the cone every loop off the apex) | props_chart_loop_turns / props_chart_loop_sense | `π·h − \|W\|` for `h = 1, 3`, `W` the loop's total turn (its edges' sweep plus its junctions' short turns, rad), levered at the loop's largest junction radius; then `W` itself | m | OK (whole-number structure read at half-turn thresholds a closed loop's `W = 2πk` is clear of by `π·lever`: `0`, `±1`, or `±2` standing for any more. `\|k\| ≤ 1` and `Σk = 0` over the face, per direction, and at most two winding loops on one connected face, are then integer facts, refused `LoopsWindChart`; a ring is a cylinder hole iff its `k` is `0`. A `W` in band of a half turn is no whole number, `ChartLoopOpen`) |
| props/closure.rs (`closed_loop_turns`, every closed-form loop on a cylinder, torus or cone chart with `\|k\| ≤ 1`) | props_chart_loop_whole | `excess(Σ_e lever_e·\|miss_e\|, 3ε)` — each edge's miss, the principal angle from its start's direction turned by its sweep to its end's (`EdgeTurn::new`, `EdgeTurn::carried`, off the two ends' dot and cross arms, so read clear of the branch cut whatever the sweep), metered at the least radius the edge is read at, summed over the loop, against the vertex slack once for the loop | m | OK (every sweep is its edge's turn about the surface's axis (core circle) between its own ends — a rim's (a meridian's) stored turn about its own centre, carried to the axis at each end, an ellipse's thirds about the cone's axis, and a ruling's, a generator's, a meridian's azimuth and a parallel's tube angle as the short turn itself — so each term is rounding alone, charged at its own radius. What `W` holds beyond the terms is the short turns through the loop's vertices, a whole number of turns by construction. The loop-level `\|W − k·τ\|` at the largest junction radius it replaced charged an azimuth read within `ρ` of the axis, which rounds by `≈ u·\|p\|/ρ`, at millimetres, and escalated spindle and horn tori with a parallel within `10⁻⁸` m of the axis at the interval scalar (`circles_just_past_the_axis_class_threshold_measure`). Pinned also by `rims_in_many_arcs_off_the_axis_measure`, `a_seam_cut_wall_with_arcs_off_the_axis_measures` and `a_cone_rim_in_many_arcs_off_the_axis_measures`, arcs centred within `ε` of the axis. Positive refuses `LoopsWindChart`, a sweep that disagrees with its edge's ends; in band escalates. Pinned by `tests/periodic_chart_closure.rs::a_loop_of_many_rulings_turns_by_their_own_turns`, `a_window_from_near_the_apex_measures_its_closed_form` and `a_metre_spindle_torus_near_its_axis_measures_its_closed_form` (each edge charged at its own radius; the torus meridians carried in their own plane), and `props::closure`'s unit rows. A miss is stated where it is exact, on all three carriers: none for a short turn — a cylinder ruling's and a torus meridian's azimuth (`EdgeTurn::short`), a cone generator's and a torus parallel's tube turn (`EdgeTurn::exact` on the short turn of their own ends' arms) — or a cone ellipse's thirds (`EdgeTurn::exact`), which agree with their ends by construction; a rim's or a parallel's read about its own centre, the carry cancelling (`EdgeTurn::carried`, which forms the sweep and the miss from one recipe). Read back about the axis against its own ends, a sweep charged the interval scalar's width of those points as a miss and escalated cone faces, the full-turn bead's bore and far cylinder and torus walls at `ε = 1e-12`. A carried arc is still charged a width of order its ends' enclosures at the interval scalar (`work/nearpoint/a-carried-arcs-miss-is-charged-its-ends-enclosure-width-at-the-interval-scalar.md`)) |
| props/closure.rs (`require_axis_inside`: the cylinder once at its least rim's radius; the torus once at its minor radius and at each parallel's own) | props_chart_axis_inside | `radius`, bare (metres) | m | OK (the premise `curved::about_axis` and the tube's analogue are read under: a circle whose centre the parse holds within `ε` of the axis has the axis inside it once its radius is definite, at least `Kε` — the least radius the parse's axis class admits a rim at — so the turn carrying its stored turn to the axis stays under a quarter turn, clear of the branch cut. Positive passes; Zero or Negative refuses `NotIsoRectangle`, a circle within its own band; in band escalates. Each call reads a circle's own radius, so the axis class subsumes it on every face the parse admits; the cylinder's read the surface radius until `flux/e-bundle-lane-honesty` and escalated a cylinder narrower than `Kε` with rims the class admits (`tests/periodic_chart_closure.rs::a_cylinder_under_k_eps_with_admitted_rims_measures`)) |
| props/curved.rs (`cylinder_material_sign`) | props_chart_area_side | `2·R·A_chart / P` — the chart area in m² over the boundary length, the mean width (F4) | m | OK (`over_lever`; the planar loop-winding comparand on the wall's chart) |
| props/curved.rs (`torus_lift`, per rim of a torus loop) | props_torus_lift_turns | `Margin::metered(g − (k ± ½)·τ, InfSpeed(minor))` at the half-turn marks (`Period::decide`), `g` the running tube angle less the rim's own | m | OK (a branch decided as structure, an integer: every junction is decided closed and every edge's turn whole first (`closure::closed_form_windings`), so `g` is a whole number of turns to within `≈ Kε/minor`, half a turn clear of each mark, and the marks decide; the lift's shift `k·τ` is a literal at every scalar. Replaces `(at − angle).periodic_branch(τ)`, a floor opaque at `Sym`. Zero (on a mark) refuses `NotIsoRectangle`; in band escalates. Pinned by `props::curved::torus_lift_rows` at `Sym<Interval>` over a box, `k ∈ {−1, 0, 1, 2}`, red under a floor-restoring and a constant-branch mutant) |
| props/curved.rs (`torus_chart`, `TorusChart::is_the_rest`, `TorusChart::require_a_rest`) | props_chart_area_side / props_ring_winding | `2·A / P` — the torus chart area (m², `−Σ∮ G(v) du`) over the boundary length | m | OK (`over_lever`; the cylinder's comparand on the torus chart) |
| props/curved.rs (`cone_loops`) | props_loop_closed | — | m | RETIRED — the cone's junctions are the periodic-chart closure's (`props_chart_junction_closed`, against its `3ε` slack), on every loop of every cone face, at the flux arm and the gate (FLUX `the-cone-closure-decide-is-a-fifth-spelling-of-the-periodic-chart-question`) |
| props/curved.rs (`cone_loops`, signed by the nappe — the flux arm and the gate; `require_holes_against` for rings) | props_cone_area_side / props_ring_winding | `2·A / P` — the cone area `−ν·axis·A⃗ / sin α` (m², signed by the traversal and the nappe) over an upper bound on the boundary length | m | OK (`over_lever`; the hole meter the cylinder and torus share. A face of no width encodes no side and is degenerate) |
| props/curved.rs (`cone_loop_winding`, a ring's) | props_cone_ring_off_apex | the radial distance from the axis of an edge's nearer end, bare | m | OK (where the azimuth is defined) |
| props/curved.rs (`cone_loop_winding`, an outer loop's) | props_cone_loop_off_apex | the radial distance from the axis of each edge end, bare | m | OK (an end not decided off the axis is on the apex: a generator's azimuth there is read off its other end, any other edge refuses) |
| props/curved.rs (`cone_loop_winding`) | props_cone_arc_sense / props_cone_arc_turn | `n·axis` (a cosine), levered by the arc's smallest radial distance; and, on an ELLIPSE only, each third of its principal turn (rad) times its sense, levered by the smallest radial distance of its ends and third-points | m | OK (a rim's parameter is its azimuth, so it turns through its stored span with no turn decided — no margin read off an arc's length, which escalated rims a few `K·ε` long. An ellipse's thirds: a whole turn closed by one edge is no principal angle of zero, and the long-way arm is reachable, a third of a tilted section's parameter near the vertex the axis pierces closest to subtending more than half a turn) |
| props/curved.rs (`require_cone_ring_contractible`) | props_cone_ring_contractible | — | m | RETIRED — a ring's winding is the periodic-chart closure's (`props_chart_loop_turns`); a ring that winds is a band's rim, which measures beside the other, and the face's windings are held to a boundary's, the apex winding back the balance of a face that holds it |
| props/curved.rs (`cone_face_contribution`) | props_cone_loop_winding | — | m | RETIRED — an outer loop off the apex winds as the periodic charts' do (`props_chart_loop_turns`, `props_chart_loop_whole`); one that winds twice is `LoopsWindChart` |
| props/curved.rs (`cone_face_contribution`) | props_cone_apex_loop_net / props_cone_apex_loop_sweep | the loop's net sweep, decided nonzero at its widest radius (`Extent::decide_signed`; none refuses `ConeLoop`), then against one turn through the turn rule (`Period::turn`'s row) at `Exact(widest radius)` — a loop through the apex sums its edges' turn, the sector it sweeps | m | OK (a whole turn ADMITS: the slit cap sweeps exactly a turn. Past a turn the loop covers part of the nappe twice; no whole-turn quantisation here, so the bound is the turn itself and not a half-turn margin) |
| props/curved.rs (`require_cone_loop_vertices_distinct`) | props_cone_loop_vertex | `‖v_i − v_j‖` over a loop's non-adjacent traversal starts, bare | m | OK (Positive = distinct; a coincidence is a pinch or a restatement unless the sheet decide says the loop went round between them) |
| props/curved.rs (`require_cone_loop_vertices_distinct`) | props_cone_loop_vertex_sheet | `\|Δθ\| − π` (rad), the azimuth the loop turns between two coincident vertices, levered by their radius | m | OK (a whole number of turns: a seam's two copies of one vertex are a turn apart, a pinch none) |
| props/curved.rs (`require_cone_holes`) | props_cone_outer_side | `2·A / P` of the outer loop alone, the cone's area meter | m | OK (`over_lever`; the side holes are wound against, and the face's side must keep it — else `HolesExceedFace`) |
| props/curved.rs (`cylinder_boundary`'s line arm / `cone_boundary`'s line arm / `require_on_cone`) | props_meridian_axial / props_meridian_generator | the mint's ruling reading (`ruling_miss`) with the line anchored at its span's start: the cylinder, `‖dir × axis‖` metered over the span; the cone (`cone_generator_miss`), the edge's greatest distance from the line through the apex and its farther end, chosen by `select_le_zero` and decided nowhere | m | OK (the line's deviation from a ruling or generator, not its distance from the surface, so a miss is the inventory's, `NotIsoRectangle`, after `props_meridian_on_surface` has decided incidence: a line tipped in the tangent plane leaves the ruling, and misses the apex, to first order while it leaves the surface to second. With the edge on the cone, a line through the apex is a generator, so one reading replaces the angle off the generator levered by the reach and the apex-line distance, which both read `‖dir‖` and so read a line with `dir` scaled apart; `ruling_scale_rows`. The tangential tips are pinned in `tests/iso_parse_incidence.rs`) |
| props/curved.rs (`cylinder_boundary`'s line arm; `require_cone_generator`, from `cone_boundary` and `require_on_cone`) | props_meridian_on_surface | an upper bound on the segment's distance from the surface: its ends' residuals (`ρ − R`; `ρ·cos α − \|h\|·sin α`), and how far it sags inside their chord, the radial sag `N / (√ρ0 + √ρ1)²` with `N = ‖q1 − q0‖² − (ρ1 − ρ0)²` (times `cos α` on the cone); on the cone the segment is split where it crosses the apex's plane, whose point is a piece end at `ρ·cos α` | m | OK (`ρ` is convex along a line and `h` affine, so the residual is convex on each piece: exact at the ends and the crossing, and the sag within a factor 2 of the greatest, read as `min(N/(√ρ0 + √ρ1)², 2N/(ℓ + δ))` (`ℓ = ‖q1 − q0‖`, `δ = |ρ1 − ρ0|`) with each denominator floored at the least positive `f64`, and `N` formed without the cancellation `ℓ − δ` carries: `2·(ρ0ρ1 − q0·q1)`, or `2·‖q0 × q1‖²/(ρ0ρ1 + q0·q1)` where `q0·q1 ≥ 0`, so a generator's (radially parallel ends) is rounding squared rather than two norms' width — at the interval scalar that width escalated `reach_cone_split`'s 410 m steep frustum at `ε = 1e-12` (`tests/periodic_chart_closure.rs::a_steep_wide_frustum_wall_off_the_origin_measures_at_every_eps`), so the piece of a generator ending at the apex — both ends on the axis, an enclosure of zero at the interval scalar — reads its sag, not poison. Decided before the line is asked to be a ruling or generator, so a line within band that is neither is the inventory's; it was the ruling's or generator's deviation, which a line tipped in the tangent plane reaches to first order and the surface to second, refused `OffSurface` within band. Pinned in `tests/iso_parse_incidence.rs` (tangential and normal tips, a chord, a line through both nappes off the apex) and `tests/props_cone_incidence.rs`; the apex-crossing generator of `tests/mesh11_arc_branch.rs` reads zero)
| props/curved.rs (the four `*_boundary` parses; `require_on_cone`) | props_rim_fit (all kinds) | residuals; sphere/torus fits ROOTED before compare; the cone's rim fit is the rim's distance from the cone in its meridian plane, `r·cos α − \|h\|·sin α` with `h` the centre's axial height | m | OK (the cone's was `r − \|v\|·sin α` with `v = h / cos α`, the distance over `cos α`: a near-flat cone at `α = π/2 − 10⁻⁶` read a rim stored to the last bit as 10⁻⁹ m off and escalated every such face) |
| props/curved.rs (the four `*_boundary` parses; `require_on_cone`, where Zero is `OffSurface`) | props_circle_axis_class | cos × r_c | m | OK (note N3) |
| props/curved.rs (`require_extent`, called from all four flux lanes) | props_face_extent | m levels; sin-levels ×R; dt×minor | m | OK (note N8 open on the sphere arm — `(hi − lo)·R` is the AXIAL extent, which shrinks by `cos v̄` for a near-polar band, refusing direction) |
| props/curved.rs (`require_one_chart_branch`'s cone arm) | props_meridian_apex | `cone_generator_miss` (the row above), the generator filter: Zero on a line through the apex | m | OK (decides which lines the apex question below is asked of; a line that misses the apex has no apex in its span) |
| props/curved.rs (`cone_loops`) | props_cone_nappe | slant levels (m) bare | m | OK |
| props/curved.rs (`sphere_boundary`'s meridian arm, `torus_boundary`, `torus_meridian_orient`) | props_meridian_great / props_meridian_orient | lengths / cos×minor | m | OK |
| props/curved.rs (`sphere_loop`) | props_sphere_circle_on / props_sphere_circle_fit / props_loop_closed | `‖(C − c) × n_c‖`; `√(‖C − c‖² + ρ²) − R`; the gap between one arc's end and the next's start (m) | m | OK (`props_loop_closed` is the cylinder's and cone's closure decide on the same gap; the sphere refuses it as `SphereLoop`) |
| props/curved.rs (`require_circle_span`, run by `sphere_loop` on every arc) | props_sphere_arc_span_forward / props_sphere_arc_span_winding | `Δt·ρ` through `Extent::forward` / the span against one turn through the turn rule (`Period::turn`'s row) at `Exact(ρ)`, the arc's own circle radius: certification's `interval_span_forward` / `interval_span_winding` re-decided at the flux lane | m | OK (the doors' `props_meridian_span_*` pair, two rows down, under the flux lane's names and lever, since Gauss–Bonnet integrates every arc's span and the lever is the arc's; refused as `SphereLoop`) |
| props/curved.rs (`require_cusps_free`) | props_sphere_loop_cusp_reach / props_sphere_loop_cusp / props_sphere_loop_turn | the larger of two arcs' farthest samples from each other's ends (m); the census number for two arcs sharing a vertex, read from below on `span_gap_from_below` (m); the chord between a departing and a reversed arriving unit tangent, levered by the lesser of the two arcs' reaches from the junction | m | OK (each a distance, decided at the band) |
| props/curved.rs (`sphere_face`) | props_sphere_loop_area / props_sphere_hole_area | `2·A / min(P, 2R)` — the smaller of the outer region's and its complement's area, or a hole's (m²), over the loop's length or `2R`, the shorter | m | OK (`mean_width_side`, the mean width that the cylinder's and torus's holes are read by, held to the width of a region that runs far round the sphere. The area is the one the face is measured by, from `loop_areas`: about the loop's own anchor, so no radius levers it, or `R²` times `solid_angle` where the loop is as wide as the radius) |
| props/curved.rs (`side_of_sphere_loops`) | props_sphere_face_area | `2·A / min(P, 2R)` — a face with holes: its area under each reading of its loops (`claimed_area`, m²), `P` all its loops' length | m | OK (the one home of "the face's area is positive": at most one reading is, `4π(1 − r)R²` less the other; neither is when holes overlap, refused as `SphereLoop`) |
| props/curved.rs (`pole_side`) | props_sphere_pole_circle / props_sphere_pole_off_axis / props_sphere_pole_on_arc | a pole's signed distance to an arc's carrier circle along the sphere, bare (m); the pole's distance from the circle's axis, an exact sign (the axis pose, where the foot is undefined); the chord from the pole's foot on the circle to the arc's nearer span end, membership-signed, levered by the circle radius | m | OK (`arc_point_margin` is `sphere_meridian_pole_margins`' direction arithmetic on any circle) |
| props/curved.rs (`pole_side`) | props_sphere_pole_arc_full / props_sphere_pole_winding | the arc's extent against one turn through the turn rule (`Period::turn`'s row) at `Exact(radius)`, a whole turn (`Period::whole_turn`) read as a full circle; the stereographic image's total turning (rad, ±2π up to rounding) levered by R | m | OK (the turning's two values sit 4π apart, so its sign is decided far from the band) |
| props/curved.rs (`torus_meridian_orient`: `UnitVec3::levered`, then `RigidMotion::from_aim_and_reference`) | props_torus_axis / props_meridian_radial | the torus axis's norm (a unit-at-rest carrier field, a pure number) levered by the anchor meridian's reach from the torus centre, `\|c − centre\| + r` / `Margin::norm3` of the anchor meridian centre's offset from the axis (m) | m / m | FIXED (was the axis's bare norm against the length band, which reads differently at every model scale) |
| boolean/join.rs (germ-plane read: `UnitVec3::levered` of a plane germ's carrier normal) | bool_germ_plane_normal | the normal's norm (a unit-at-rest carrier field, a pure number) levered by a lower bound on the reach the section consumes it over: the ball through the two joined germ sites, from the plane's origin (`ExtentBall::lever_from`) | m | FIXED (was the bare norm against the length band; `sweep`'s `ray_wall_margin_twins` pins it on a plane × cylinder bore) |
| props/curved.rs (`sphere_meridian_pole_margins`, decided by `sphere_meridian_span_levels` AND by `require_one_chart_branch`) | props_meridian_pole | chord from the pole's span-relative direction to the nearer span endpoint, carrying the membership sign (`copysign` of a midpoint dot test) × R — the point deviation of moving the pole onto the span boundary | m | OK (added with the span-derived sphere extent, issue 723 / S-CERT. ONE margin, TWO dispositions since issue 1571, which is why the arithmetic has its own home: the EXTENT FOLD takes everything but a definite Negative — **Positive, Zero and the indeterminate band alike fold the pole latitude** — while the BRANCH DOOR refuses only a definite Positive, so the gap between them is exactly the arc that ENDS at the pole, which both admit. Neither disposition escalates, so the note below holds for both. Near a span end the endpoint latitude is within band² of the pole's, so the fold choices agree far inside tolerance, the folded extent is continuous across the decision, and an in-band margin carries no information a refusal could report — refusing there flipped certify-exactly into an import escalation for a split vertex 1e-6 rad off the pole. The site still RECORDS through `decide` like any classify site; it just never escalates, so its in-band population is expected (issue 1251 schedules the K-baseline fold-in). **Stated for a span of at most one period, and decided so first** (issue 1601): the membership edge is the unclamped `cos(dt/2)`, whose zero set is the two span endpoints only while `dt ≤ 2π`; the helper itself decides `props_meridian_span_forward` and `props_meridian_span_winding` (next two rows) before this margin is formed, so an admitted span is forward and exceeds τ by at most `zero/R`, where the edge cosine is within `(zero/2R)²/2` of its half-turn value and can reclassify only a pole within `zero/2R` of the span endpoint — in-band on both dispositions. The retired half-turn clamp had a zero set at the direction antipodal to the span midpoint, an interior point of any longer span, where a rounding residual folded 36 of 400 `2π + 2δ` spans short. Direction arithmetic throughout — no `atan2`, no mod-2π `floor`: either is wide at its cut/step for an interval enclosure of an arc anchored at a pole, forcing an escalation the scalar lane does not have, live on the die-fillet corpus) |
| props/curved.rs (`require_meridian_span`, via `require_span_within_period`, run by `sphere_meridian_pole_margins` before it forms a margin — so by `sphere_boundary`'s fold AND by `require_one_chart_branch`'s sphere arm — and by `torus_classify` on every torus meridian edge, at the minor radius) | props_meridian_span_forward | `Δt·R` — the stored span itself at the sphere radius (the minor radius on the torus), through `Extent::forward`: certification's `interval_span_forward` re-decided at the parse | m | OK (added with the reversed-span refusal, issue 1601 / S-MESH fix pass. Same margin, band and lever as certification's, hence the same dispositions: only a definite `Positive` span admits; `Zero` refuses `NotIsoRectangle { what: "props_meridian_span_forward" }` as certification's `IntervalNotForward` does, definitely negative (a span stored reversed, `t1 < t0`) refuses the same way, the ambiguity band escalates. Decided before the winding headroom (next row), which cannot see a reversed span — its headroom `τ − Δt` is Positive for any `Δt < 0`. The torus decides it per meridian edge at classification (so its chart's lift, its fold and every consumer of its parse) and the same half for a span reconstructed across pieces as `props_meridian_pieces_forward`. Reachable only from hand-built `LoopEdge`s, as the winding half is) |
| props/curved.rs (`require_meridian_span`, via `require_span_within_period`, run by `sphere_meridian_pole_margins` before it forms a margin — so by `sphere_boundary`'s fold AND by `require_one_chart_branch`'s sphere arm — and by `torus_classify` on every torus meridian edge, at the minor radius) | props_meridian_span_winding | `(τ − Δt)·R` — the stored span's headroom to one period, through the turn rule (`Period::turn`'s row) at `Exact(R)` (`Exact(minor)` on the torus): certification's `interval_span_winding` re-decided at the parse | m | OK (added with the saturated-span refusal, issue 1601 / S-MESH. Same margin, band and lever as certification's, hence the same dispositions: Zero and Positive headroom admit — a span inside the coincidence band above τ is one certification admits too — the ambiguity band escalates, definitely negative headroom refuses `NotIsoRectangle { what: "props_meridian_span_winding" }` on every consumer of the sphere parse and at the branch door, which does not run the parse but reaches the pole helper, where the decide lives. The torus decides it per meridian edge at classification, before its chart lifts `v` through the span and before the fold reads it through `sin`/`cos` (a one-edge chain re-decides nothing), and decides the same invariant for a span reconstructed across pieces as `props_meridian_pieces_winding`. Reachable only from hand-built `LoopEdge`s: every certified door hands the parse a span within the bound, and the import door normalises into `(0, τ]`) |
| props/curved.rs (`require_rim_span`, via `require_span_within_period` — asked by `Rim::decided`, the one door every rim of every kind is minted through (`cylinder_boundary`, `cone_boundary`, `sphere_boundary`, `torus_classify`), and by `require_cone_conic_spans` on every circle of every loop the cone's flux lane and material sign integrate) | props_rim_span_forward | `Δt·r_c` — the rim's stored span itself at the rim circle's own radius, through `Extent::forward`: certification's `interval_span_forward` re-decided at the parse | m | OK (same margin, band and lever as certification's, hence the same dispositions: only a definite `Positive` span admits; `Zero` or a span stored reversed refuses `NotIsoRectangle { what: "props_rim_span_forward" }`; the ambiguity band escalates. Decided before the winding headroom (next row), which cannot see a reversed span. What rests on it: every reader of a minted rim's `dt` (the cylinder chart's and the torus chart's `Δu` sums, `span_sum`), and the cone's `loop_vector_area`, `cone_edge_length` and `cone_loop_winding` reads of a circle's span on every loop, rims and rings alike — a circle on a cone is a coaxial section, so its span is a rim's. The cone's flux lane and material sign mint no rim, so each decides a circle's span once, in `cone_loops`. An ellipse arc's span on a cone is decided beside it under its own pair (`props_cone_ellipse_span_*`, below). A distinct key from the meridian pair: a rim's span is the face's `Δu`, not its level extent. On the sphere's flux lane and material sign the arc pair `props_sphere_arc_span_*` fires first on the same span. Reachable only from hand-built `LoopEdge`s; pinned in `tests/stored_span_winding_bound.rs`) |
| props/curved.rs (`require_rim_span`, as the row above) | props_rim_span_winding | `(τ − Δt)·r_c` — the rim's stored span's headroom to one period, through the turn rule (`Period::turn`'s row) at `Exact(r_c)`: certification's `interval_span_winding` re-decided at the parse | m | OK (Zero and Positive headroom admit — a full-period rim, the scaffolding every revolve mints, sits AT the bound and is admitted, and so is a span inside the coincidence band above τ; the ambiguity band escalates; definitely negative headroom refuses `NotIsoRectangle { what: "props_rim_span_winding" }` at every consumer of every kind's parse. Unrelated to the meridian pair's decide, which never reads a rim. Reachable only from hand-built `LoopEdge`s: every certified door bounds the span at τ + zero/r) |
| props/curved.rs (`require_cone_conic_spans`, via `require_span_within_period`, on every ellipse of every loop the cone's flux lane and material sign read, before `loop_vector_area`, `cone_edge_length` and `cone_loop_winding` take its span) | props_cone_ellipse_span_forward / props_cone_ellipse_span_winding / props_cone_ellipse_span_winding_straddle | `Δt·m` with `m = min(\|major\|, minor)`, certification's speed floor (`geom::carrier_speed::speed_floor`), through `Extent::forward` / the span against one turn through the turn rule (`Period::turn`'s row) at `Bounded(turn_defect_speed_lo, turn_defect_speed_hi)`: `interval_span_forward` / `interval_span_winding` re-decided at the flux lane | m | OK (certification's rates and band, hence its dispositions: only a definite `Positive` span admits forward; `Short` and `Whole` admit, `Over` refuses, a straddle of the two readings escalates. Refused as `ConeLoop`: an ellipse arc is no rim, so not under the rim's pair. Before it, an arc stored over `τ + θ` closed a band with a rim and two generators, turned once round the axis, and counted the whole section twice in the vector area. Reachable only from hand-built `LoopEdge`s; pinned in `tests/props_cone_incidence.rs`) |
| props/curved.rs (`require_one_chart_branch`'s cone arm) | props_cone_apex | the apex's own line parameter `(apex − o)·dir/‖dir‖²` against the nearer span end, metered at the line's speed `‖dir‖` | m | OK (added with the arc-branch door, issue 1571. Positive = the apex strictly inside the generator's stored span, where the chart `u` jumps to the mirror nappe and a walk reading one `u` per edge cannot read the edge; Zero and the indeterminate band ADMIT, so a generator ENDING at the apex — every `revolve` cone cap — passes. Signed as `min(t_apex − t0, t1 − t_apex)`: positive exactly on interior membership, and its magnitude is the metres to the nearer end, i.e. the point deviation of moving the apex onto the span boundary) |
| props/curved.rs (`require_rims_at_extremes`, through `level_coincides_as`) | props_rim_level | per-kind: bare level difference (cylinder/cone `LengthLevel`) / rooted (sin,cos) chord × `RimArms::level` (sphere ×R, torus ×minor) | m | **FIXED — N7 RETIRED** (N1 RETIRED earlier. Generalised from the torus-only site to all four kinds by S58/#649, and unified with its former sibling `props_rim_level_group` by S81 — ONE rule (`level_coincides_as`), one metric (the chord), one arm (`RimArms::level`); the sibling went with `du_of_rims`, so `level_coincides_as` now records under this one name, the shape door's (`require_iso_rectangle`), and the metering is carried by the `RimLevel` level types (`LengthLevel`, `UnitLevel`), which hold a rim and its extremes in one representation. N7's near-polar sphere understatement — an axial-only `(sin v, 0)` pair whose chord collapsed by `cos v̄`, merging distinct near-polar rims in the ACCEPTING direction on both names, this refusing one included — is retired by the full `(sin v, cos v)` pair (issue 893 / S-CERT; this verdict column previously said `OK` while N7's own prose recorded the collapse). Pinned as scale twins by `geom-brep/tests/rim_dim_scale_twins.rs` and, in suites CI runs, by `geom-brep/tests/s81_one_rim_level_rule.rs` and the near-polar rows of `geom-brep/tests/cert1_sphere_polar.rs`.) |
| props/quad/ (every quadrature lane's round, the spiric lane's too, each read through `quad::converged`) | props_quad_converged | ε·F − flux-width(m³)/(3·area(m²)) | m | **RETIRED** (QUAD measure door units B and C: a face's width is compared with the caller's stated resolution, `Settle::Resolution`, and not decided, so this mint is gone; the reporting target `QUAD_TARGET_LEN_FACTOR·ε` it read and `QuadratureBudget` are gone with it. The row is kept for the committed eras' samples, `k_lint::ERA_EPS_COUPLED_PREDICATES`.) |
| props/quad/run.rs | props_quad_face_extent | area/perimeter (mean width), the area enclosure's two ends in one decision (`Margin::between`) | m | OK |
| props/quad/rotational.rs (`loop_windings`, per junction of every loop of a rotational quadrature face, through `closure::interval_loop_turns`) | props_chart_junction_closed | `[excess(lo(G), S), excess(hi(G), S)]`, one decision over both ends (`Margin::between`) — `G = R·\|Δu − 2πm\| + \|Δv\|`, the chart gap between one edge's end and the next edge's start (each read through its own vertex's trig bracket), a whole number `m` of azimuth turns taken off, its two bounds in excess of the slack `S` (the two ends' `end_slack`: `3/2·env` plus the parameter bracket's half-width times the edge's speed bound; and `3ε` for the two carriers' ends about their vertex); `0` within it | m | OK (Zero, an excess under ε: every gap the enclosure admits is within `S + ε`, and the junction closes. Positive, both ends past the band, refuses `ChartLoopOpen`: no gap the enclosure admits is within `S + Kε`. Anything else escalates over the two ends. The `3ε` vertex term is measured necessary: at ε = 1e-12 on the geom-brep, topo and sweep suites, 3428 real junctions read up to 1.99ε beyond their end slack alone, and none reads beyond `S + ε`. The loop's turns are then the integer `Σm`; `\|turns\| ≤ 1` and `Σ turns = 0` over the face are integer facts that decide nothing, refused `LoopsWindChart`) |
| props/quad/rotational.rs (`loop_windings`, a junction whose upper excess is definitely positive) | props_chart_junction_open | — | m | RETIRED — the gap's lower bound is the other end of `props_chart_junction_closed` above, decided with it |
| props/quad/trimmed.rs (`piece_monotone`, once per trim piece by `trim_cells`) | props_trim_piece_monotone (Length) | `Margin::metered(span, rate)`: the control polygon's least advance along the chord, levered by the chart's rate along it | m | RETIRED — the trimmed lane decides nothing here against ε. The question the row asked (is this piece a graph over its chord, so the lune it leaves with its chord winds at most once) is a premise of the lune pad, a bound about the lane's own stored polynomial, and `[tolerance.measure]` has a reading that only builds a bound keep or drop what it reads on certified error and ask no band of its own. The span carried the round's lever, not the image's: it halved with every cut and scaled with the face, so a straight image escalated where a uniform cut fell just past an image knot (the teapot's wall 3 at ε 1e-6), on a short image span, at late rounds and on small faces, and refused as a cusp on a 10 µm face. Now every piece's lune is padded by the winding its degree allows, `⌈p/2⌉` (2 for a cubic image; a generic line meets the arc at most `p` times and the chord once), and a certified positive advance of every control leg along the chord tightens the factor to 1. No piece is refused or escalated on its shape: the lane never certified a loop simple (a fold between two pieces passed it), and the envelope pad, built on the polygon's total variation, stays sound under a fold. The bisection ladder this row drove goes with it; the refinement it did unpriced on rational charts is the area reading's own, refined against the decision it serves and charged. |
| props/quad/cover.rs (`trim_in_cover`, once per edge of a trimmed spline face by topo's `quad_lane::trimmed_face`, asked only where the image left the net's domain in a channel the net closes in) | props_trim_past_seam (Length) | a certified upper bound on how far the image runs past the seam: its coordinates' escape past the knot domain × the net's stretch sups | m | RETIRED — a face past its chart's seam is read on the net repeated over the laps it touches, which holds it wherever its boundary runs, so nothing is refused here. A boundary past the seam by no more than ε is still read on the chart's own net, each edge's envelope padded by twice its run: which of two sound readings builds the bound is a choice of cost, and asks no band |
| ssi/certify.rs (`analytic_limbs`, `nurbs_limbs`) | ssi_on_locus / hull_sup / foot / chart | residuals, /2R linearizations, foot distances | m | OK (a sup, over the hull or the chart's knot rectangle, is an upper bound and passes or is undecided, `Margin::at_most`; a break's or a sample's floor shows a miss or does not, `k_stats::decide_apart`) |
| ssi/certify.rs (`tube_transversality`) | ssi_tube_transversality | sin (unit triple product) × arm | m | OK |
| ssi/march.rs (`march`) | ssi_transversality_arm / ssi_transversality | arm (m); sin × arm | m | OK |
| ssi/section.rs (`boundary_section`, `implicit_section`) | ssi_boundary_on_partner | sup over a boundary curve of `|n·(C − p₀)|`, from its control net (the rational hull); on a curved partner a ceiling in metres on the curve's distance, from the ring composite `f∘C`'s hull through the form's divisor | m | OK |
| ssi/section.rs (`decide_crossing`) | ssi_boundary_crossing | `|dφ/ds|` at a root (a sine: metres of plane distance per metre along the curve) × arm | m | OK |
| ssi/boundary.rs (`Pass::run`) | ssi_boundary_corner | `|n·(P_corner − p₀)|`, the corner control point's plane distance; on a curved partner a floor in metres on its distance, `|f|` over the form's divisor's upper bound there | m | OK |
| ssi/boundary.rs (`side_region`) | ssi_boundary_strip | inf of the wall's slope across a side (metres per chart unit) over the sup chart speed (a sine) × arm; on a curved partner the slope `∇f·S⊥` over the sup speed times `sup‖∇f‖` | m | OK |
| ssi/boundary.rs (`side_region`) | ssi_boundary_side_coincidence | the strip's cover distance beside a side decided Zero, `sup·s⊥/inf|φ⊥|` read piecewise (`side_cover`), a zero set's distance from the side | m | OK |
| ssi/pair.rs (`PairLane::on_the_shared`) | BoundaryRead::ApartReach | the band's zero less the farthest a solution beside a shared row or corner stands from it (`apart::row_reach`, `apart::corner_reach`): the two sides' gap over the least sine the walls open by, each coordinate in metres by its own column | m | OK |
| ssi/pair.rs (`PairLane::side_ends`) | BoundaryRead::RowEnd | the band's zero less how far a shared row's end stands from its side's end along the chart, at the chart's sup speed | m | OK |
| ssi/refine.rs (`halve`) | ssi_refine_halving | half a sample gap's chord, the step a halving would leave; where it falls in the band before a polyline has the fit's samples (`fit_minimum`), the sized `ShortBranchUncertified` | m | OK |
| ssi/ends.rs (`neither`) | ssi_short_branch | the distance between a branch's known ends over `SHORT_BRANCH_STEPS`, the step it would be marched at, where the march refused for want of step | m | OK |
| ssi/march.rs (`meeting`) | MarchRead::ClosureReturn | the distance in space from the seed to where the trace crosses its plane, less what the two states' residuals over `sin θ` leave them apart | m | OK |
| ssi/march.rs (`march`) | ssi_step_progress / MarchRead::ClosureSample | state × (m/state) | m | OK |
| ssi/march.rs (`march`) | ssi_closure_tangent | cos(unit tangents) × whole-branch arc length | m | FLAG F9 |
| locus.rs (M9-2 PR-2) | pc_axis_plane_parallel / cc_axes_parallel (the witness lane's reads of intersect.rs's rows) | sin(axis, plane / axis, axis) × the declared pair's consumed extent read from the foot of its centre on the cylinder's axis, where the gap row is read (`ExtentBall::lever_from`); for the cylinder pair, the lesser of the two feet's levers (`ExtentBall::lever_between`, through `cylinder_axes_parallel`) | m | FIXED (TANG; was a 1 m `T::one()` arm, which bridged a tilt standing more than Kε off across a face longer than a metre; the lane's own `tangent_locus_axis_parallel` row retired into the section's) |
| locus.rs (M9-2 PR-2) | pc_parallel_gap / cc_parallel_gap / tangent_locus_internal_gap (each with its `_floor`) / tangent_locus_side | r − axis-to-plane distance at the foot; r1 + r2 − axis-to-axis distance; \|r1 − r2\| − axis-to-axis distance — each summed with its tilt row's sin×lever (`decide_across`); axis offset / radius difference — all metre data of the carriers | m | OK (the plane×cylinder and external-cylinder gaps are the section classifiers' rows; the internal gap and side rows are the lane's own) |
| locus.rs (`elliptic_walls_locus`, two walls on parallel axes, one of them elliptic) | geom_brep::LocusRead::WallsCross | the sine between the two walls' normals at a place their sections meet, levered at the lesser of the two sections' radii of curvature there: Zero is a touch along the ruling through it, and definite a crossing | m | OK |
| locus.rs (`touches_as_placed`, the same two walls beside a printed edge) | geom_brep::LocusRead::WallsTouchBeside | how far the ruling that the two are read to touch along stands, along the wall and square to it, from the one placed beside the print (the whole distance where the wall faces the other way there): Zero is the same touch, and definite another one | m | OK |
| locus.rs (`Section`) | tangent_locus_across / tangent_locus_face_clear | the cross-section's direction: `r·\|a × n\|` (plane×cylinder) or the axes' offset `\|d_vec\|` (parallel cylinders); a face's least distance to the other carrier across the locus, from its padded extent along that direction, less the tilt's displacement across the reach — metre data of the carriers and the faces | m | OK |

## topo

| site | predicate | comparand | dim | status |
|---|---|---|---|---|
| vertex_section.rs (`read_sections`, `posed_apart`) | vertex_section_sine / vertex_section_sine_straddle | an entered face's section sine `sin ψ` at the vertex (dimensionless), levered at the face's reach from the vertex from below (its boundary's) and from above (its cover's), decided past the band before the offset is divided by it: Zero is the plane tangent to the face there, which refuses | m | OK |
| vertex_section.rs (`read_sections`) | vertex_section_side / vertex_section_side_straddle | the vertex's offset over the least entered sine, at the offset less and plus `skew` (the door's normal against the table's, levered at the vertex's reach from the plane's origin) | m | OK |
| contact_verify.rs (`touching`, `span_witness`) | contact_tangent_gap / contact_tangent_touch | the pair's separation `ε₁r₁ + ε₂r₂` (each implicit residual, /2r-normalized, read as the witness's height above its face); between samples a certified enclosure of `ε₁d₁ + ε₂d₂` on one shared partition, as `tangent_gap_hull_sup` | m | OK |
| contain.rs (`boundary_pre_pass`) | bool_contact_vertex / bool_contact_edge_length / bool_contact_edge | point distance; a straight edge's own length (the degeneracy gate) and the distance from the point to its closed segment, through `ray_walk::on_segment` | m | OK (CONTACT-4) |
| contain.rs (`boundary_pre_pass`, a conic's `End`) | bool_contact_arc_end_vertex | the distance from a conic edge's carrier end to a stored vertex, a norm (`decide_magnitude_reported`) — any in-band value escalates; with all four decided, the point at the end is the finding `ContainError::ArcEndClearOfCorners`, carrying them. The ends are read through `Curve3::eval`, as certification reads them, so at the run's band the finding is the band's own parting (`K < 2`); an end off both corners is read at a caller's band finer than the run's, or where the certifier's distance and this reading part by rounding across a band narrower than it (`K` near one), which the census reports as a defect (`ValidationError::ArcEndOffCorner`) | m | OK (CONTACT-4) |
| contain.rs (`boundary_pre_pass`, through `splitting::containment::LoopEdge::contact`) | bool_contact_arc_span | `(τ − w)` through the turn rule (`Period::turn`), as `ConicArc::of` reads it (`point_in_arc_loop_conic_span`'s row). Where the point sits against the arc is `ConicArc::hit`: `geom`'s on-carrier reading at the point's foot (`curve_carrier_gap`, the gap at the foot, for ON; `curve_carrier_clear` for OFF, a lower bound on the distance from the whole conic, exact on a circle and the Hessian-bounded root `2|F|/(g + √(g² + 4|F|/b²))` on an ellipse, the two straddling on `curve_carrier_straddle`), and the span's reading of its ends (`curve_pair_span_end_chord`, the raw chord to an end's point; `_side`, the foot's parameter distance from the end metered by the greatest speed) | m | OK (CONTACT-4) |
| sphere_region.rs (`SphereFaceRegion::contains`'s boundary pass, through `splitting::containment::ConicArc::hit` on the arc's circle) | bool_sphere_region_arc_span | `(τ − w)` through the turn rule (`Period::turn`), as `ConicArc::of` reads it (`point_in_arc_loop_conic_span`'s row); where the point sits against the arc is `ConicArc::hit`'s two readings (the row above) | m | OK |
| spheroid_region.rs (`SpheroidFaceRegion::images_are_the_edges`) and chord_join.rs (`quadric_loop_arc`, a spheroid's) | topo::SphereRegionRead::ImageRound / topo::RingPathRead::ImageRound | the most that the circle read for a conic edge's image misses the image by, over the edges: the distance between the circle's radius a quarter turn on and the image of the conic's other semi-diameter (`spheroid_region::ConicImage::miss`), in the metres of the sphere of the lesser radius | m | OK |
| sphere_region.rs (the rays) | bool_sphere_region_arm / bool_sphere_region_component / bool_sphere_region_at / bool_sphere_region_order / bool_sphere_region_cross | a ray direction's tangential fraction `\|raw\|/\|toward\|` × the sphere's radius; an arc's offset from a leg's plane it is parallel to (`region::meetings`, the plane door's `Parallel` offset); a parallel's distance from a parallel leg (`region::circles_apart`), on the band padded by its own top; a crossing's angle along the great circle × the sphere's radius (geodesic length), and two such lengths' difference; the heading's sine against the face side × the sphere's radius | m | OK |
| torus_region.rs (`TorusFaceRegion::contains`'s boundary pass, through `splitting::containment::ConicArc::hit` on a circle edge and `PiecedArc::contact` on an oval arc) | bool_torus_region_arc_span / bool_torus_region_spiric_end / _clear / _on / _leaf | `(τ − w)` through the turn rule (`Period::turn`), as `ConicArc::of` reads it (`point_in_arc_loop_conic_span`'s row); an oval arc's end distance, a piece ball's clearance, a point distance and a ball radius, or a multiple of it | m | OK |
| torus_region.rs (the paths) | bool_torus_frame_radius / bool_torus_region_component / bool_torus_region_at / bool_torus_region_corner / bool_torus_region_order / bool_torus_region_cross / on_surface_leg_clear_of_plane / on_surface_end_clear_of_reach | the point's distance from the axis; a root's separation from its plane's other curve, through the chart's channels (`region::on_leg_section`: a meridian plane's azimuth direction along the leg's, `ρ·cos Δu`; a parallel plane's tube direction along the leg's tube side, `ρ − R` with its sign), how much nearer a root is to a circle or ellipse edge than to its mirror, `(y − c)·m` on an oval's plane, and an edge's offset from a leg's plane it is parallel to; a parallel's distance from a parallel leg (`region::circles_apart`), on the band padded by its own top; a crossing's angle along its leg × the leg's radius, against the leg's start, its corner, a spindle sheet's apex, or another crossing; the heading's sine against the face side × the tube's radius; a leg's nearer extreme over an edge's plane less how far the edge stands off its torus; an edge's end's turn from a crossing × the carrier's greatest speed, less the turn the crossing's reach over the edge's arm makes, metered alike (`Margin::less_reach`) | m | OK |
| star/order.rs (`before`; the Boolean's `insert::strut_order`, the pierce ring's and the split's orders through `germ_order`) | germ_side | `n̂·(ĝ × ê)`: the sine of a germ's angle from the direction the order is read from (a corner's arrival bound, a line's chord or a curved edge's tangent at the vertex; or the order's first germ), × that direction's reach (a line's length, a curved edge's extent from below; a germ's arm), × the smaller lean of the two — its distance at that reach from the direction's line; a decided zero is placed by `germ_sense`, and zeros that disagree (two germs along the first and opposite each other) refuse as the germs' coincidence (`ĝ·ê` × the reach: along, angle 0; against, π) | m | OK (JOIN reflex corner; one door since ONEHOME stage 3, which retired `bool_strut_side`, `split_germ_side`, `split_germ_sense`) |
| star/order.rs (`before`) | germ_order | `n̂·(ĝ₀ × ĝ₁)`: the sine of the angle between two germs in one half-turn, × their arm and the smaller lean; a decided zero is the caller's tie, read one order down where the caller can (`geom_brep::tied_germ_turn`, rows `tangent_sector_order2{,_arm}`) and refused (`decide_nonzero`'s reading) where it cannot or they curve alike | m | FIXED (JOIN reflex corner: was the cosine difference `(ĝ₀ − ĝ₁)·ê` × arm, second order in the spacing beside 0 and π, with a decided zero read as an order; before that, dimensionless; `bool_strut_order` and `split_germ_order` until ONEHOME stage 3) |
| star/order.rs (`germ_order`; the pierce ring's `vtxfac::germ_order`, the split's `section_chords`) | germ_side | `n̂·(ĝ × ĝ₀)`: a germ's side of the order's first germ, read at every arm a reading of it uses (its own pair's, the shorter of the two arms, and every comparison's, the shortest of three); in band with its sense along (`germ_sense`) at any of them, the two germs coincide and the order refuses (the Boolean: a `Coincide::Sectors` coincidence; the split: `SectionGermsEscalated { Order }`), and decided along, the caller's tie places it: the pierce ring's two germs of one pierce, and the split's two germs of different sectors, one order down by their sections' bends (`geom_brep::implicit_section_acceleration`, `implicit_graph_acceleration`, `tied_germ_turn`), and the ring's two of different pierces by their chords' nesting; the order itself is `before`'s rows above | m | OK |
| boolean/insert.rs (`walks_after`, through `star::turn` in a tangent plane; a fan's turn at a cone's apex keeps `bool_shared_cut_order`) | germ_order / bool_shared_cut_order | (unit cut dir × cut dir)·(unit sector normal) × sector arm × the smaller lean, the second direction unit or, from `beside_order`, the difference `oj − oi` of two unit flanker directions (magnitude up to 2, so the reading is the first-order term of `d + δ oi` against `d + δ oj`, up to that bounded factor) — two crossing pairs' cuts in one corner of a vertex both cut, ordered along the corner; a decided zero (the cuts along one direction, checked one ray by `germ_sense`) is placed by the runs: held only when the other pair's run leaves the direction the same way and is the same arc (`tied_held`), and not when the two runs are struts one of which holds the other whole (`holds_whole`); and an in-band reading refuses as a `Coincide::Sectors` coincidence, as `germ_order` does | m | OK |
| boolean/spline_known.rs (`one_run`) | SplineKnownRead::SharedRow | the band's zero less the gap of two edges' ends along one side of a chart | m | OK |
| boolean/spline_known.rs (`shared`) | SplineKnownRead::StandsOn | the band's zero less how far a vertex that landed on an edge, and its wall's corner, stand from that edge's side of the other wall | m | OK |
| boolean/spline_known.rs (`stretches`) | SplineKnownRead::StretchEnd / StretchInside | the band's zero less the gap of one face's edge end from its place on the other's edge; that place's run from each end of the edge, the parameter step × the carrier's speed there, less the band's escalate | m | OK |
| boolean/insert.rs (`beside_order`) | bool_beside_flush | `n̂·b̂`: the sine of a unit flanker direction's tilt out of the sector's plane, × the sector arm — the flanker's far bound's distance at that arm from the plane; a decided zero is the flanker flush with the sector, the side a germ along the other solid's edge lies on, and two germs along one direction are then ordered by `bool_shared_cut_order` of `d` against the difference of their sides; an in-band reading refuses as a `Coincide::Sectors` coincidence | m | OK |
| star/cut.rs (`germ_line`; the split's `section_chords`, the pierce's `pierce_germ_dir`, the vertex–vertex `insert::germ_dir`) | germ_line | `\|n̂_s × n̂_d\|`, the sine between a cut sector's tangent plane and the datum's, × the sector's farther reach (`Star::span`, `BoolSector::span`) — a cut sector has a bound read definitely off the datum at that reach, so the gate reads at least `(K − 2)·zero`; Zero is a sector lying in the datum. The line's ray is the cut's codes', not a reading. At the vertex–vertex lane `pair_search` read the same tilt definite at the pair's shorter arm, so a zero or an in-band reading there is the kernel's (`SelfCheck::GermLine`) | m | OK (one rule since ONEHOME stage 3, which retired `split_germ_line` and the crossing germ's membership sign) |
| boolean/join.rs:567/803 | bool_join_chord | germ-site chord LENGTH (the degeneracy gate: Zero ⇒ coincident sites, no polygon edge) | m | OK |
| boolean/join.rs (`along_sign`) | bool_join_chord | the chord LENGTH between two candidate partner sites of one germ (Zero ⇒ one site: the two records take the chord order, not the travel) | m | OK |
| boolean/join.rs (`nearer`) | bool_join_nearest | a DIFFERENCE of two chord lengths (which germ's nearest pair joins first; within one germ, the tie-break of two records at one site) | m | OK |
| boolean/join.rs:743/744 | bool_join_facing | unit germ dir · chord (cos × separation) | m | FIXED (was bare cosine, `/dist`) |
| boolean/node.rs (`wall_sense`, read by `vtxfac::mint_node` and the pierce datum `bisector_datum`) | bool_node_wall_sense | which side of its wall a face's material is where the wall is tangent to its partner: the face's unit outward normal against a unit normal (a node's common normal, or a pierce's radial), levered at an arm (the section's scale, or the wall's radius); tangent there, so `±arm` | m (levered) | OK |
| boolean/node.rs (`node_side`, read by the sweep's `node_at` and `mint_nodes`) | bool_node_side | which of an equal cylinder pair's two nodes a point on both bisector planes stands at: `(p − c)·(n̂₀ × n̂₁)`, its offset from the axes' meeting point along the planes' common line, a radius either way | m | OK |
| boolean/vtxfac.rs (`read_site`) | bool_node_edge_sector | which sector of a node an edge of an operand's vertex there leaves into: the edge's unit direction against each of the node's two tangent lines in the tangent plane, `(d × l₁)·n̂` and `(l₀ × d)·n̂`, levered at the wall's radius | m (levered) | OK |
| boolean/vtxfac.rs (`read_site`) | bool_node_rim_wedge | whether the rim a plane cap ends a wall at through a node is convex: the cap's unit outward normal against the unit direction into the sector the wall reaches opposite the rim's gap, levered at the wall's radius; negative for a rod's end | m (levered) | OK |
| boolean/vtxfac.rs (`mint_node`) | bool_node_cap_line | which way the line two caps at a node cross in leaves it into both: the unit direction `m̂₁ × m̂₂` of the caps' planes against a wall's unit outward normal there, levered at the section's scale; caps square to their axes cross along the node's normal, so `±lever` | m (levered) | OK |
| boolean/node.rs (`mint_nodes`) | bool_node_ray | which ray of a node, as a second face pair of one wall pair lists it, runs along a ray of the lead pair's listing: the two unit rays' dot, levered at the section's scale; the bisector pose's rays are square, so `±lever` or zero | m (levered) | OK |
| chord_join.rs (`section_loop`) | chord_section_loop | which loop of a plane×torus section's two a split-lane chord's sites lie on, by the section's split (`LoopSplit::plane_torus`): `(p − o)·d̂` or `‖(p − o) × â‖ − R`; a boolean chord on the planar lane (a germ along an edge) reads it at its sites the same way, and a germ inside both faces rides the carried lane and reads none | m | OK |
| boolean/join.rs (`along_facing`) | bool_join_foot_heading | unit germ dir · the carrier's unit tangent at the site's foot, levered by the section's own scale (`CarriedSection::lever`, the cylinder's radius for cylinder × sphere), so a germ's heading is its own and read once per operation (`SectionTable::germ_foot`) | m (levered) | OK |
| boolean/join.rs (`edge_foot_of`, for a one-site record) | bool_join_edge_heading | unit germ dir · the derivative of the conic edge's carrier at the site's foot: the cosine metered by the carrier's speed there, metres per unit of parameter (a circle's radius, an ellipse's speed in its eccentric anomaly, from `b` to `a` round it), read once per operation (`SectionTable::germ_foot`). Only the sign is read; the speed sets where it refuses, which `edge_foot_rows::the_heading_is_metered_by_the_carriers_speed_at_the_foot` holds: a lean decided at speed 10 that a bare cosine escalates, and one escalating at speed ¼ that a bare cosine decides | m | OK |
| boolean/join.rs (`foot_travel`, for `along_facing`) | bool_join_foot_ahead | the carrier parameter from one site's foot to the other's, the way the germ leaves, metered by a floor on the carrier's speed between the two feet | m | OK |
| boolean/join.rs (`along_sign`) | bool_join_foot_travel | a DIFFERENCE of two such parameters, metered by that speed: which partner's foot the germ reaches first | m | OK |
| boolean/join.rs (`along_sign`) | bool_join_line_travel | a DIFFERENCE of two partners' foot parameters on a straight germ's line, each the germ's unit direction · the chord to the partner: which partner the germ reaches first | m | OK |
| boolean/join.rs (`ring_run_turn`, through `Body::planar_run_winding`) | LoopTurnRead::Clearance / Winding / Area / Gap, recorded as `LoopTurnRead::Turn` | a clearance less ε, an angle less a half turn, an area less what a movement by ε changes; the gap between two edges | m / rad / m² (sign alone), m | OK (F4) |
| boolean/fate.rs (`chord`, through `Body::planar_run_winding`; `circular`, through `Body::closed_curve_winding`) | LoopTurnRead, as above | the same reading of the ring a kept edge closes, its own curve the closing one | as above | OK (F4) |
| boolean/join.rs (`flat_run_turn`) | GermJoinUnraisedRead::RunExtent | the answer's second part, no comparand: which ends of a run that folds back its segment ends at | sign alone | OK |
| boolean/join.rs (`on_one_segment`) | GermJoinUnraisedRead::RunCornerOnChord | a run's point's distance from the segment between two others of its points, its chord's ends first, asked only where the run's turn is not read | m | OK |
| boolean/ops.rs:1194–1480 | bool_sphere_* | radius/gap differences; sin × radius | m | OK |
| geom-brep/plane_eq.rs | plane_eq_parallel | sin(n̂1,n̂2) × arm | m | OK |
| geom-brep/plane_eq.rs | plane_eq_orient | cos(n̂1,n̂2) × arm | m | FIXED (was bare cosine) |
| geom-brep/plane_eq.rs | plane_eq_offset | the pair's offset (`plane_eq::PairReading`, which states it and what it means at each scalar): the larger magnitude of the two mirror offsets, each a plane's point in the region off the other plane; never negative, the same with the planes exchanged, no decided sign | m | OK |
| geom-brep/carrier_eq.rs (`at_consumed_extent`, the undeclared posture through `rest::carrier_pair_verdict`) | plane_eq_parallel / plane_eq_orient / carrier_cyl_axis_parallel at the carrier-pair door | sin (cos) of the two normals or axes × the farthest reach of a ball enclosing both faces from the pivot the kind's position datum is read at, re-anchored nearest the ball's centre: the centre itself (plane, offsets read there), the foot of the centre on the second axis (cylinder) | m | FIXED (TANG; was a 1 m `T::one()` arm) |
| geom-brep/carrier_eq.rs (`declared_reading`) | carrier_plane_reach / carrier_sphere_reach / carrier_cyl_reach / tt_coincident (the torus pair's bound, `geom_brep::TorusDisplacement`) | the declared pair's displacement over its consumed extent, bounded above at every point of the ball: the position datum read at the pivot + the axes' chord under the nearer sign, `min(\|a₁ − a₂\|, \|a₁ + a₂\|)` (`pair_section::line_tilt`), × the reach from it (a levered value, through `Margin::levered`) + the radius differences, summed; a sum of lengths. A plane pair's is the pair's offset (`plane_eq_offset`'s) + the normals' sine `‖n̂₁ × n̂₂‖` × the ball's radius (`carrier_eq::plane_pair_bound`), a bound from either plane and the same with the planes exchanged | m | OK (TANG; replaces deciding each datum on its own, which bridged nearly twice the band) |
| geom-brep/carrier_eq.rs (`declared_reading`) | carrier_plane_reach_floor / carrier_*_reach_floor / tt_coincident_floor | the larger of the radius difference less the rest of the upper bound (a bound across the whole ball) and each face vertex's distance from the other carrier less its own; floored at zero | m | OK (TANG) |
| geom-brep/src/pair_section/torus_coincidence.rs (`tori_coincide`) | tt_coincident / carrier_torus_axis_parallel / carrier_torus_center / carrier_torus_major_radius / carrier_torus_minor_radius / tt_coincident_straddle | the bound on two ring tori's distance (centre separation + major-radius difference + the larger of the axes' chord and `\|a₁ × a₂\|`, × the larger major radius + minor-radius difference), and each datum alone (the tilt as `\|a₁ × a₂\|` × the larger major radius), read by the torus pose and the carrier ladder | m | OK |
| boolean/recl.rs:224–748 | side_code / bool_ee_collinear | side_code as in the sectors.rs row (`flank_key`); cos/sin × sector arms for the rest. The edge-edge membership reads each solid's line cone through `link::Cone` (the `link_*` rows) | m | OK |
| boolean/recl.rs (`resolve_bisector_graze`) | bool_sector_bisector_side | refusal only: a grazing bisector between keys definitely on one side, reachable only at K ≤ 2 (argument at `vtxfac`'s on-edge resolution); the nonzero gate's rejection (`k_stats::gate_rejection`) of the `On` code's Zero, quoting `±zero` | — | OK (CONTACT-9) |
| boolean/reduce.rs:548–802 | bool_vertex_face_side / circle & line clearances | plane residuals, /2r residual extremes, sagitta dips | m | OK |
| boolean/reduce.rs (`bool_conic_curved_clearance`'s ARC half) | bool_conic_curved_clearance | `geom_brep::conic_arc_residual_range`: a hull of `implicit_residual` samples (m) widened by the chord-dip charge `f2·h²/8`, `f2` in **m/rad²** and `h` in rad — a residual's second derivative with respect to an ANGLE, so the product is a length and the comparand stays a length | m | OK |
| geom-brep/implicit.rs (`circle_residual_curvature_bound`, `circle_arc_residual_range`) | — (no funnel call; the comparand is built here and decided at the row above) | `f2` is `|(d²)″|/2r`: `(d²)″` is m²/rad² over the `2r` linearization, giving **m/rad²**; the returned range is m | m/rad² and m | OK |
| geom-brep curve_face/conic_quadric.rs (`conic_quadric_roots`, the arm switch) | curve_face_pose_second_harmonic | `A₂ = \|(c₂, s₂)\|`, the second harmonic's amplitude of the `/2r` residual (`geom_brep::ConicHarmonics`); on a circle against a wall `(ρ·sin α)²/4r` | m | OK |
| geom-brep curve_face/conic_quadric.rs (first-harmonic arm, through `circle_roots::roots_between_extremes`; not a circle against a sphere) | curve_face_pose_noise / _coaxial / _first_extreme / conic_quadric_sub_side | the harmonics are the `/2r` residual itself (`geom_brep::conic_cylinder_harmonics`, `conic_sphere_harmonics`): noise = rounding of the m² term bound over `2r`, plus the dropped second harmonic `A₂` (m); `A₁`; the extremes `c₀ ∓ A₁`, and a constant residual's `c ∓ s` with its spread `s = A₁ + noise` (`constant_residual_roots`); side: the surface's `implicit_residual` at the placed root (m) | m | OK |
| geom-brep curve_face/conic_quadric.rs (first-harmonic arm, a circle against a sphere, `A₂ ≡ 0`) | curve_face_pose_noise / _coaxial / _first_extreme | the extremes are the `/2r` residual's own (`geom_brep::circle_sphere_harmonic`): noise = the larger of the extremes' error bounds, each a running rounding bound plus the frame's orthonormality charge `(|e|² + ρ²)·‖GᵀG − I‖/2r` (m); `A₁ = (hi − lo)/2`; the factored extremes `(D∓ − r)(D∓ + r)/2r`, and a constant residual's `c ∓ s` with `s = A₁ + noise` | m | OK |
| geom-brep curve_face/conic_quadric.rs (ladder, through `geom_brep::half_angle::half_angle_roots_past`) | conic_quadric_ladder_noise / _pole / _pole_conditioning / _sub_clear / _sub_monotone / _sub_side / _sub_width | `noise / f_per_metre` with `F` the residual itself (`f_per_metre = 1`); the residual at the pole; `b·(\|F(pole)\| − κA)/A`, the semi-minor speed times a ratio of residuals; the subdivision's residual bounds and piece widths at the top speed (m) | m | OK |
| geom-brep curve_face/conic_quadric.rs (ladder's quartic, `geom_brep::quartic::depressed_quartic_roots`) | conic_quadric_disc / _shape / _depth / _odd / _split / _split_lead | the ladder's coefficients in the root variable `τ = 2b·t` (a length; a circle's `2ρ·t`), each over the power of the lever `2b` that makes it a length (`Δ`/lever¹¹, `p`/lever, `D`/lever³, `q̂`/lever², factor discriminants/lever) | m | OK |
| geom-brep curve_face/circle_torus.rs (coaxial arm, through `circle_roots::constant_residual_roots`) | curve_face_pose_torus_constant | the torus `implicit_residual` at `θ = 0`, `(g² − r²)/2r`, `∓` its spread `2δ(g₀ + 2δ)/r` with `δ = offset + √2·tilt` (both m), a length times a ratio of lengths | m | OK |
| geom-brep conic_distance.rs (`walk`, through `geom_brep::half_angle::certified_subdivision_past`; the circle × torus, ellipse × torus and sphere / wall walks) | circle_torus_sub_* / ellipse_torus_sub_* / conic_quadric_sub_* (_clear / _monotone / _side / _width) | on a torus the quartic `F` (m⁴) read at the point from the distance, less its Taylor bounds, over the per-cell ceiling `(\|δ\|_hi + 2r)·Q_hi` on `\|F\|/\|δ\|` (m³ per metre of δ): a lower bound on `\|δ\|` (m); on a sphere or a wall `δ = ρ − r` itself (m); monotone: `speed_hi·\|F′\|_lo/\|F″\|_hi` (m); side: the surface's `implicit_residual` at the point (m) | m | OK (the walk's route: an answer leaves none of these on the record, since what it hands on holds at every member wherever the cuts fell, and a refusal rests on what was undecided on the way to its window; `half_angle::subdivision`) |
| geom-brep curve_face/conic_quadric.rs (the cone arm, both arms through `circle_roots`) | conic_quadric_* (as for a wall) | the cone's quadric form over the carrier's reach from the apex, `F = (cos²α·ρ² − sin²α·h²)/R` (`geom_brep::conic_cone_harmonics`), `\|F\| ≤ \|res\|`: every definite reading is a lower bound on the residual's (m); the ladder's noise meter reads `noise / floor`, `floor = min(sin α, cos α)·d/R` | m | OK |
| geom-brep curve_face/conic_quadric.rs (`geom_brep::half_angle::RootSlack`, the cone arm; `through_the_apex`) | conic_quadric_cone_root_slack | Two meters of one quantity, the arc between a root and the true one, `speed_hi · reach / L` at the top speed (m/rad). The arms' (`RootSlack`): `reach` the cone's residual at the root and its running rounding bound (m, `geom_brep::conic_cone_residual`), the ceiling on `\|F\|` per metre of residual being `1`, `L` `F`'s least slope on a window about the root inside the subdivision (m/rad). `through_the_apex`'s: `reach = \|F(θ)\| + noise` (`F`'s own units, which bound the residual's), `L = \|F′(θ)\| − 2·noise − w(ρ₁ + 4ρ₂)` a lower bound on `\|F′\|` across its bracket `±w`, which holds the root; it has no subdivision to read a window in. | m | OK |
| geom-brep half_angle.rs (`subdivision`'s metered root, through `geom_core::running::Rounded::divisor`; every `RootSlack` door above) | root_slack_slope_room | `F′` at a located root moved toward zero by its own bound (`Rounded::room`: the jet's running bound, or the harmonics' `N·noise`), read at `Band::enclosure_sign()`: it picks which arm of `RootSlack`'s lever `L` is read | `F`'s units per radian (sign only) | OK (the walk's route, off the record: an undecided room picks the piece's slope; nothing refuses) |
| geom-brep half_angle.rs (`certified_subdivision_touching`) | HalfAngleRead::RefusedOffArc | how far a piece that the walk refused lies past either end of the arc asked about, each proved on its sign (`k_stats::proved`): proved past one, the refusal says nothing of the arc, since a piece's own ends read definitely off (`rows.side`); not proved, the walk refuses as before | the conic's angle | OK: a proof, against no band |
| geom-brep curve_face/conic_quadric.rs (the cone arm, an on-surface answer) | curve_face_pose_cone_on_surface | `(max(\|lo\|, \|hi\|) + noise) / floor`: a constant `F`'s reach read through the floor on `\|F\|` per metre of residual, an upper bound on the residual's magnitude (m) | m | OK |
| geom-brep curve_face/conic_quadric.rs (against a spheroid, both arms) | curve_face_pose_* / conic_quadric_* (as for a cone) | the residual of the conic's image, at the conic's own parameter, in the sphere of the lesser radius `m`: `F = (\|⊥q\|² + (a/c)²·(q·â)² − a²)·m/2a²` (`geom_brep::conic_spheroid_form`), and on the walk the image's distance `\|q̂\| − m` (`conic_distance::Surface::Spheroid`). The map lengthens nothing, so both are at most the distance (m), and a definite reading is the distance's; one that says the conic is on the spheroid, or grazes it, is read over the floor `m/max(a, c)` too (`curve_face_pose_cone_on_surface`, `curve_face_pose_cone_graze`) | m | OK |
| geom-brep curve_face/conic_quadric.rs (the cone arm, each certified root) | conic_quadric_cone_apex | `\|C(θ) − apex\|`, the root's distance from the apex (m, `Margin::norm3`) | m | OK |
| geom-brep curve_face/conic_quadric.rs (`through_the_apex`) | curve_face_pose_conic_apex_spread | `(\|ε₁\| + √(ε₁² + 2λ\|ε₀\|))/λ` (rad), `λ = (\|G(0)\| − RΦ)(1 − Φ²/12)` the least of `G` and of `2 sin²(φ/2)/(φ²/2)` on the window `\|φ\| ≤ Φ` (a ratio of `F`'s own units), times the carrier's top speed: a bound on how far along the carrier the apex's double root can split; past the window, or `λ` not positive, it holds nothing and refuses (m, `Margin::of`) | m | OK |
| geom-brep curve_face/conic_quadric.rs (`through_the_apex`) | conic_quadric_cone_deflated_depth | `\|k\| − R − noise` of the deflated first harmonic `G`, in `F`'s units (m: `\|F\| ≤ \|res\|`, `Margin::of`) | m | OK |
| geom-brep curve_face/conic_quadric.rs (`through_the_apex`) | conic_quadric_cone_deflated_side | the cone's residual `ρ cos α − \|h\| sin α` at a bracket end, and its magnitude less its running rounding bound (m, `Margin::of`) | m | OK |
| geom-brep curve_face/conic_quadric.rs (`through_the_apex`) | conic_quadric_cone_deflated_clear | a parameter gap (from the apex's spread, or between the two roots, less the brackets) times the carrier's least speed (m, `Margin::of`) | m | OK |
| geom-brep curve_face/line_quadric.rs (`line_cone_roots`) | curve_face_pose_cone_apex | the run's distance from the apex (an edge's span, or a ray's run inside the ball holding the face): the line's foot on the apex clamped to the run (m, `Margin::norm3`) | m | OK |
| geom-brep curve_face/line_quadric.rs (`line_cone_roots`, `apex_root_spread`) | curve_face_pose_cone_apex_spread | `max \|τ±\|·\|dir\|`: how far along the edge the line's roots lie from the point the double root is placed at (an end, or the foot of an edge through the apex), read from the cone's form about that point itself (m, `Margin::of`) | m | OK |
| geom-brep curve_face/line_quadric.rs (`line_cone_roots`) | curve_face_pose_cone_lead | `A/\|dir\|² = cos²(∠(dir, â)) − cos²α` levered by the run's length (dimensionless × m) | m | OK |
| geom-brep curve_face/line_quadric.rs (`line_cone_roots`) | curve_face_pose_cone_depth | `disc/(\|A\|·R)`: `−disc/A` is the negated quadric form `G` at the vertex (m²), over `R ≥ \|q(t*)\|`, a ceiling on the form's factor `ρ cos α + \|h\| sin α` there: a lower bound on the residual's magnitude at the vertex (m); `disc` held to the rounding the shift brings into `B` and `C` (`ConeCharge::charged`), the rounding of `A` itself and of `cos²α` uncharged (`work/germ/the-line-cone-depth-charge-leaves-the-lead-and-cos2-rounding-uncharged.md`) | m | OK |
| geom-brep curve_face/line_quadric.rs (`line_cone_roots`) | line_quadric_cone_root_slack | `\|dir\|·slack`, `slack` `ConeCharge`'s bound on the root's rounding read at that root (param), less the root's arc distance outside the run: `G`'s rounding (m²) over `\|G′\|` (m²/param) at the line's speed (m/param) | m | OK |
| boolean/fan.rs (`face_side_code`, `nappe_classes`) | bool_fan_side | `nappe_offset`: `ρ cos α − z sin α` at the bound's reach point, its signed distance from the nappe (m, `Margin::of`) | m | OK |
| boolean/fan.rs (`one_cone`: `meeting`, `nappe_classes`, through `geom_brep::ApartAxes::posed`) | bool_fans_coaxial | `‖a₁ × a₂‖` of the two nappes' unit axes, levered by the sectors' arm (dimensionless × m) | m | OK |
| boolean/fan.rs (`meeting`, `nappe_classes`, `fan_within_signs`) | bool_fan_nappe | `a₁ · a₂` of the nappes' unit axes, or the direction's along the nappe's, levered by the arm (dimensionless × m) | m | OK |
| boolean/fan.rs (`meeting`, `nappe_classes`) | bool_fans_one_cone | `sin(α₁ − α₂)`, the half-angles' difference by its sine (off the slopes, `(k₁ − k₂)·cos α₁·cos α₂`), levered by the arm | m | OK |
| boolean/fan.rs (`meeting`, through `geom_brep::cone_cone_apex_meeting`) | bool_fans_meet | `disc = 1 − ‖base‖²`, where the fans' planes' line meets the unit sphere (dimensionless), levered by the arm | m | OK |
| boolean/fan.rs (`plane_fan`) | bool_fan_plane_normal | the partner plane's normal, normalised levered by the fan's arm (`UnitVec3::levered`) | m | OK |
| boolean/fan.rs (`fans_overlap`) | bool_fan_bounds_along | the fan's turn `u × v · â` between two bound directions (dimensionless), levered by the bound's reach | m | OK |
| boolean/sectors.rs (`extreme_directions`) | bool_sector_partner_tilt | `‖v‖`, the part of the partner face's normal or axis square to the fan's axis or in the sector's plane (dimensionless), levered by the sector's arm | m | OK |
| boolean/fan.rs (`cones_share_apex`: the section certificate's cone pair, the join's `segment_arm`, its `pair_section_straight_at` as `topo::GermJoinRead::ConesShareApex`, and its `two_rulings` as `topo::GermJoinRead::ShareApex`) | bool_cones_share_apex | `‖p₁ − p₂‖`, the two cones' apexes' gap (m, `Margin::of`) | m | OK |
| boolean/join.rs (`partners`, two cones through one apex) | bool_join_on_ruling | `‖d̂ × (p₂ − p₁)‖`: the partner site's distance from the germ's own ruling (unit direction × metres, `Margin::of`) | m | OK |
| boolean/join.rs (`on_one_line`, a held-off plane × cone pair's straight partners) | bool_join_on_ruling | `‖l̂ × (p − o)‖`: a site's distance from a line of the line pair the cone face's reach read (unit direction × metres, `Margin::of`) | m | OK |
| boolean/join.rs (`cone_apex_plane`) | bool_join_cone_apex_plane | `base × across` of `geom_brep::cone_cone_apex_meeting`, normalised levered by the germ's reach from the apex (`UnitVec3::levered`) | m | OK |
| boolean/join.rs (`cone_apex_plane`, through `geom_brep::ApartAxes::posed`) | bool_join_apex_coaxial | `‖a₁ × a₂‖` of the two nappes' axes, levered by the germ's reach from the apex: coaxial refuses the frame | m | OK |
| boolean/section_cert.rs (`cone_cone`, through `geom_brep::ApartAxes::posed`) | section_cone_pair_axes | `‖a₁ × a₂‖` of the two cones' axes, levered by the reach: coaxial or undecided is R-tan, before the pairings divide | m | OK |
| boolean/section_cert.rs (`cone_cone`) | section_cone_pair_common_rulings | `disc` of `geom_brep::cone_cone_apex_meeting` per nappe pairing (dimensionless), levered by the reach | m | OK |
| boolean/reduce.rs (`wall_crossing`, a cone face's roots) | bool_cone_root_nappe | the root's elevation off the face's own nappe (`geom_brep::cone_elevation` with that nappe), a length | m | OK |
| boolean/arcs.rs (`arcs_along`) | bool_arc_along / bool_arc_ahead | `\|t̂ × d̂\|` and `t̂ · d̂` of two unit tangents, each levered at the arc's radius (`Margin::levered`): sin and cos of the angle between them × radius, the offset the arc's far side swings by | m | OK |
| boolean/sectors.rs (`on_planar_face`, read by `runs_in`) | bool_germ_tie_plane | a point's signed height over a face's plane, `(p − o) · n̂` with `n̂` unit | m | OK |
| boolean/sectors.rs, fate.rs, slit.rs (`geom_brep::parting`: read by `runs_into`, `crescent`, fate.rs's `corner_holds` and slit.rs's `walls_inside`) | bool_sector_runs_into_bend / bool_sector_crescent / bool_fate_corner_bend / bool_fate_corner_bend_straddle / bool_rider_wall_bend_across | `(κ − κ_b)·û·l²/2`: two curvature vectors at a vertex where their curves leave along one tangent, across it toward the side read, at a length `l` the site sets: `runs_into` an edge against a sector bound, at the shorter of their exact reaches; `crescent` two sectors' bounds, at the shorter bound's reach; `walls_inside` the floor's and the wall's normal sections across the line an edge rides, at the wall's reach; `corner_holds` a kept edge against a dropped face's corner bound, at the lever that bound's first-order side is read at, at both its bounds where a reach is known only from both sides and their straddle under `bool_fate_corner_bend_straddle` | m | OK (one reading, one name per site: each is its own decision with its own lever, and a refusal's diagnosis and `k_stats` name the site) |
| boolean/fate.rs (`corner_holds`, `tip_wraps`, through `sign_at`; `bisector`; `tip_wraps`' half-turn count, through `Period::decide`) | bool_fate_corner / bool_fate_corner_straddle | `n̂ · (a × b)` and `a · b` of two unit directions at a fate cut's corner (the sine and cosine of their angle), levered at the shorter of their reaches (`sectors::reading_lever`), at both bounds where a reach is known only from both sides and their straddle under `bool_fate_corner_straddle`; a sector's bisector sum's length, levered at the nearer of its bounds' reaches; a loop's turning left to its half-turn corners, an angle read against the half-turn's marks (a quarter-turn either side of each whole count), levered at the least of the loop's runs' reaches from below | m | OK |
| boolean/fate.rs (`Run::short_of`, read by `Run::stands` and `lay`; `part`'s order of two stops) | FateRead::RunEnd | `(q − p) · û` along a kept line edge's unit direction: how far `p` stands before the edge's end, or before another point that parts it, Positive short of it | m | OK |
| boolean/fate.rs (`Touched::holds`) | FateRead::OnePlace | the distance between the points of two kept vertices that touch one dropped face, Zero at one place; every two points of a place are asked | m | OK |
| boolean/fate.rs (`Run::stands`) | FateRead::RunOn | a point's distance from a kept line edge's line, Zero on it | m | OK |
| boolean/fate.rs (`Run::stands`, read by `part` and `back_to`) | FateRead::RunStands | the reader door's question (`geom_core::ladder::climb_every`): whether a point is on a kept edge's line and beside its ends as asked, No where one of these is decided against; no margin, the readings' own rows are the attempt's | — | OK |
| boolean/overlap.rs (`overlap`: `sort_params`, `one_sense`) | bool_overlap_cut_order / bool_overlap_senses | two meetings' parameter difference times the carrier's speed at the span's middle; the dot of two unit outward normals, dimensionless, levered at 1 m (`place` decides nothing: its point is held on the face's carrier, `topo::held::Held`) | m | OK |
| boolean/reduce.rs (`sheets_part`) | bool_touch_sheets_part | `û · v̂` of two unit directions into two tangent faces at a touch of their boundaries (`stands::inward`, each about its face's outward normal), a cosine levered at the longer of the two faces' reaches from their edges (`wedge_reach`, m) | m | OK |
| boolean/sectors.rs:342–433 | bool_sector_within / bool_dir_* / bool_faces_parallel | sin/cos × sector arm (arm = shorter bounding chord, m; every caller passes unit dirs — verified); a pair `bool_faces_parallel` reads Zero is a near-coincidence and goes to the carrier ladder with every code On (its arm-setting bound reads On or in band) | m | OK |
| bound_side.rs (`read`, through `boolean::sectors::bound_read` / `given_side` — the edge-sector site, the pierce, recl's line cone (`sheet_side`), `vtxfac::cone_classes` and `partner_side` — and `splitting`'s `read_plane_side`) | bool_chord_side / enters_material / bool_pierce_sector_side_curved | a LINE bound: its far vertex's signed distance from the plane through the base vertex (`link::metric::Distance::of`); a curved bound: cos × its own extent; a bisector: cos × its sector's arm (`Distance::departure`'s rise, `geom_brep::rise`); both decided through `link::metric::settle` on the caller's `Reading` — the band alone, or over the distance between two vertices (`link::metric::Reading::apart`: `link::Cone::given_reading` for a cone's sector, a vertex pair's for `partner_side`), where a definite sign also clears the slack and one that does not is a tie; the curvature charge: the bound's tangent RAY's least separation from the face past the sagitta, `slope·l − l²/lever` at `l = min(slope·lever/2, reach)`, where it peaks within the bound's own reach (a statement about the ray for every reach kind, not a point of a curved edge or a bisector) | m | FIXED (CONTACT-9; every bound was cos × the shorter sector arm, so a long line edge read On while its far end stood hundreds of bands off) |
| bound_side.rs (`Tie::descend`) | tangent_sector_order2 / tangent_sector_order2_arm | a first-order tie's parting: the bound's bend past the face's normal section along it, × arm²/2 at the shortest of the bound's reach, the face's lever and its least radius (`geom_brep::parting`, through `link::metric::Distance::departure`), decided through `link::metric::settle` on the first order's `Reading`, the arm gated by `geom_brep::parting_arm`; over that distance a parting that does not clear the slack is unresolved, and a tie the slack made reads the rise at the arm and the parting together (`Departure::Jet`), its point's displacement to second order | m | OK |
| geom-brep/src/conic_bend.rs (`conic_bend_side`; the one bound-side reading's descent, `topo::bound_side::Tie::descend`, reads it for the boolean's vertex-on-face pass and the splitting lane's `neighborhood` alike) | conic_flat / conic_bend / conic_bend_side | a conic bound tied with a plane at first order: the whole edge's height bound `|t̂·n̂|·reach + |N̂·n̂|·rise` (sines × the carrier's point-set radius from the vertex and its rise off the tangent line there); the bend's certified lift less the first-order residue, `|N̂·n̂|·2·sin²(κ_min·l/2)/κ_min − |t̂·n̂|·l` at `l = min(max(extent, arc), lifts_to)` (`arc` a lower bound on the edge's arc length; `lifts_to` a half turn on a circle, a quarter turn at `κ_max` on an ellipse); and its side, that signed lift | m | OK |
| geom-brep/src/curve_pair/span.rs (`Span::window_near`, off a line, `pieces_near`) | curve_pair_window_clear | a span piece's least distance from a refused member's cover ball's centre (`Cover::nearest_from` over the piece's `Curve3::cover_over`) less the ball's radius and the escalation: the gap between the two covers past the escalation, decided on an exact order (`Band::least`) to clear the piece from the member's window | m | OK |
| solid_contain.rs (`FaceGeo::PartialWall`, `FaceGeo::PartialCone`) | bool_wall_outline_reach / bool_cone_partial_reach | distance to the ball's centre − its radius | m | OK |
| ruled_region.rs (`RuledFaceRegion::contains`'s boundary pass, through `splitting::containment::ConicArc::hit` on a circle or ellipse edge and `ray_walk::on_segment` on a line edge) | bool_ruled_region_arc_span / bool_ruled_region_edge_length / bool_ruled_region_edge | `(τ − w)` through the turn rule (`Period::turn`), as `ConicArc::of` reads it (`point_in_arc_loop_conic_span`'s row); a segment's length; a point's distance from a closed segment | m | OK |
| ruled_region.rs (the paths) | bool_ruled_region_frame / bool_ruled_region_nappe / bool_ruled_region_spline_nappe / bool_ruled_region_component / bool_ruled_region_at / bool_ruled_region_end / bool_ruled_region_corner / bool_ruled_region_order / bool_ruled_region_cross | the point's distance from a cylinder's axis or a cone's apex; a point's height over the apex along the axis; a spline edge's control point's height over the apex on the query's nappe less the band's zero and escalation; which curve of a leg's plane a root lies on, by its separation from the plane's other curves through the chart's channels (`SurfaceCurve::section_of`: a cone root's height for its nappe, then its azimuth direction along the leg's, `ρ·cos Δu`), and an edge's offset from that plane: anywhere on an edge parallel to it, and beside a ruling leg a line edge's at its two ends and at the two ends of its stretch along the leg; a parallel's distance from a parallel leg (`region::circles_apart`), on the band padded by its own top; a crossing's place along its leg (arc length on a parallel, metres on a ruling) against the leg's start, its end, or another crossing; an aimed ruling's run to its corner; the heading's sine against the face side × the face's scale (the radius, or a bound on the cone face's reach from its apex, never under it) | m | OK |
| solid_contain.rs:538/562/587 | bool_point_in_solid_plane | plane residual; /2r linearizations | m | OK |
| solid_contain.rs (both `RayRows`) | bool_point_in_solid_advance/order / side_at_infinity_advance / side_at_infinity_order | an advance (m, unit dir); an order, the lesser shown of two crossings' places, each off the other's carrier (`implicit_residual`, m; `solid_contain/along.rs`), or the gap between two spans (m) where neither has a carrier to ask; and a pair's gap along the ray (m) | m | OK |
| solid_contain.rs (`ray_crossings`, plane arm; both `RayRows`) | bool_point_in_solid_denom / side_at_infinity_denom (plane) | cos(unit,unit) levered by the selection's ball (`selection_ball`): the ray's rise off the plane over every length at which it could meet the face | m | FIXED (F2) |
| geom-brep curve_face/line_quadric.rs (`line_wall_roots`) | curve_face_pose_axis_parallel | `|d⊥|` levered by the run the caller reads (the ray: the selection's reach + 2r; an edge: its own span): the line's drift off its distance from the axis | m | FIXED (F2; was sin²/2r, 1/m) |
| geom-brep curve_face/line_quadric.rs (`line_wall_roots`) | curve_face_pose_disc | disc/|d⊥|² over 2r (over_lever), the sphere arm's form; about the closest approach `b` is `|d⊥|²` times the clamp's excess `shift − free`, zero where the run does not hold the approach back, so there the real disc is `−a·c` with `c` the line's distance from the axis squared less `r²`. At `f64` `b` is the moved offset's `w·d⊥`, a rounding residue; at an enclosure it is met with the clamped form, so it is 0 there | m | FIXED (F2; was disc/(2r)², dimensionless) |
| solid_contain.rs (`cast_ray`, wall arm) | (cylinder hit-outward) | read off the decided discriminant's root order, as the sphere lane reads it: no decision | — | FIXED (F2; was (unit·radial)/radius, dimensionless) |
| solid_contain.rs (`point_in_faces`, `FaceGeo::Sphere` and `FaceGeo::SpherePatch`) | bool_point_in_solid_sphere | `(‖q − c‖² − R²)/2R` | m | OK (the /2r linearization) |
| solid_contain.rs (`root_outward`, cone) | bool_ray_cone_nappe / bool_ray_cone_incidence | the root's axial height above the apex, bare; `d·n̂`, the ray's cosine against the unit chart normal `r̂·cos α ∓ â·sin α`, levered by the root's radius `ρ` off the axis | m | OK (D4's θ·r; the nappe has put `ρ` definitely clear of the apex) |
| solid_contain/torus_ray.rs (`TorusRay::crossings`) | bool_ray_torus_turn | the ray's point's elevation off the tube, `√((ρ − R)² + h²) − r` (`torus_elevation`), at each turn of the quartic | m | OK (the exact signed distance, as `bool_point_in_solid_plane` reads it of a point) |
| geom-brep curve_face/line_quadric.rs (`line_torus_roots`, the `rows::LINE_TORUS` const, through `geom_brep::quartic::depressed_quartic_roots`) | line_quadric_torus_disc / line_quadric_torus_shape / line_quadric_torus_depth / line_quadric_torus_odd / line_quadric_torus_split / line_quadric_torus_split_lead | the ladder's coefficients in `y = t + b` (a length: `d` is unit), each over the power of `ext = R + r` that makes it a length (`Δ`/ext¹¹, `p`/ext, `D`/ext³, `q̂`/ext², the factors' discriminants over ext or ext³, the resolvent root `z`/ext) | m | OK (the conic-quadric ladder's comparand, at the ray's own lever). `z` is `α²`, a squared length over a length, so `line_quadric_torus_split_lead` under-reads where `α ≪ ext`: decidedness, not correctness, and `work/inside/torus-split-lead-escalates-a-legitimately-small-resolvent-root.md`'s |
| solid_contain.rs (`clear_of_carrier`, under the `RayRows` consts `SCHEDULE_ROWS` and `side_reader::AIMED_ROWS`) | bool_point_in_solid_clearance / side_at_infinity_clearance | `\|elev\|`: `q`'s signed distance from a plane, or a cylinder wall's `(ρ² − r²)/2r` (`wall_elevation`) | m | OK |
| solid_contain.rs (`ray_passes_beside`, both `RayRows`) | bool_point_in_solid_beside / side_at_infinity_beside | the larger of the two sides' least signed distances from the plane through the ray spanned by `d` and the face normal, over the loop hull's vertices and its curved edges' balls less their radii (`splitting::containment::loop_hull`) | m | OK |
| solid_contain.rs (`edge_meets`, both `RayRows`) | bool_point_in_solid_edge / bool_point_in_solid_edge_span / side_at_infinity_edge / side_at_infinity_edge_span | the ray line's enclosed distance from a line edge's line where they come closest (`census::LinePass::gap`), asked over its two ends whether it lies past the band (`k_stats::decide_past_between`); that closest point's distance along the edge from each of its ends (`LinePass::reach`) | m | OK |
| solid_contain.rs (`EdgeMeets::vertex`, both `RayRows`) | bool_point_in_solid_vertex / side_at_infinity_vertex | a vertex's distance from the ray segment, less its rounding charge (`geom_core::rounding_charge`), clamped at zero | m | OK |
| solid_contain.rs (`ray_crossings`' met-edge pass, both `RayRows`) | bool_point_in_solid_met_edge_represents / side_at_infinity_met_edge_represents | a crossing's distance from the met edge's carrier, its lower bound (a spline's walk and the gap at its foot), asked whether it is past the band (`k_stats::one_sided`), and, where it is, its advance off the edge's passage along the ray (`t`, `d` unit; `k_stats::decide_past`) | m | OK |
| solid_contain.rs (`reaches_root_in_band`, both `RayRows`) | bool_point_in_solid_met_edge_reaches / side_at_infinity_met_edge_reaches | the ray's climb off a curved carrier from a root to the near end of a met edge's span, `\|f(near) − bend\|` (`implicit_residual`, less `implicit_bend` on the way from the root), less the passage's clearance (`implicit_residual`, metres) | m | OK |
| solid_contain.rs (`crosses_by_turn`, both `RayRows`) | bool_point_in_solid_winding / side_at_infinity_winding | `(\|turn\| − π)·reach`, through `k_stats::check_unlogged(.., "F23")` | m | OK (F23) |
| solid_contain.rs (`at_infinity_side` → `props::role_walk` → `props::read_sign`, through the `AT_INFINITY` const) | bool_point_in_solid_infinity_enclosure | the selection's volume, its certified enclosure's sign alone, in one decision (a closed sum beside a quadrature through `Margin::less_between`, over both its ends): `Margin::sign_of` against `Band::enclosure_sign()` (D10's bandless sign read) | — | OK (no length is held against the band, so there is no dimension to convert; the V/A reading this row's predecessor named is gone from the path) |
| geom-brep curve_face/line_quadric.rs (`line_sphere_roots`) | curve_face_pose_disc | disc/2r (over_lever); about the closest approach the real `b` is zero by construction and disc is `−a·c`. The readings are not: at `f64` `b` is the moved offset's `w·d`, a rounding residue, nonzero in most poses; at an enclosure the met `b` is exactly 0 | m | OK |
| boolean/vtxfac.rs:106/453 | side_code / bool_germ_line | side_code as in the sectors.rs row; `bool_germ_line` (a held pierce point's face line against the pierced plane, unsigned): sin × the pierce's arm; the pierce's run germs read `germ_line` (`star/cut.rs` row). (`bool_sector_coplanar`, the coplanar lump's tilt, retired with SEAL PR 6693: a flat sector of an unglued pair refuses on its steeper bound's tie.) | m | FIXED (CONTACT-9; the germ line was levered at the sector arm) |
| boolean/vtxfac.rs (`faces_holding_pierce`) | bool_held_pierce_curved | the held run's curvature charge, `sectors::sagitta_charge` at the sine `|n × n_p|`, the curved face's bend `ρ` (one face of the two is a plane; both curved refuses) and the pierce's shortest arm: the half above the pierced face's least separation from it past the sagitta | m | OK |
| boolean/vtxfac.rs (on-edge resolution) | bool_sector_bisector_side | refusal only: a bisector reading On between two readings definitely on one side, reachable only at K ≤ 2; the nonzero gate's rejection, as at `recl` | — | OK (CONTACT-9) |
| census.rs:313–599 | pm_census_vv/ve/vf/ef gaps, spans, residuals | point/line/plane distances and spans (unit dirs verified) | m | OK |
| census.rs:614–746 | pm_census_span_* / ee_overlap | span arithmetic (m) | m | OK |
| census.rs (`crossing_run`) | CensusRead::EdgesSpan / CensusRead::EdgesGap / CensusRead::EdgesBeside | an end's distance from the other edge's line; the least such distance over an edge; how far one edge lies past the other's end along it (unit dirs verified) | m | OK |
| census.rs:666 | pm_census_ee_parallel | sin(unit dirs) × min(edge lengths) | m | FIXED (was bare sine) |
| census.rs:812/831 | pm_census_confirm_* | distances / residuals | m | OK |
| census.rs (`edge_vertex_at`, from the edge-on-face and collinear-overlap bound backings) | pm_census_bound_end | `s` and `len − s`: a bound's position along the edge's unit direction from `v0`, and its distance from `v1` (`len` the chord length the direction was normalised by) | m | OK |
| census.rs (`any_boundary_vertex_at`) | pm_census_bound_vertex | `‖p_w − q‖`, a boundary vertex's distance from the bound's point (`Margin::norm3`) | m | OK |
| touch_arc.rs (`faces_as`: `shares` for the census's touches and the overlap door's, and `beside` for those and the census's corners) | TouchArcRead::Normal | `n̂ₓ·n̂ − ½` and `−n̂ₓ·n̂ − ½`, a face's outward normal against the normal of the plane a touch on it is read about, each proved on its sign (`k_stats::prove`): a cosine that is `±1` on a flat carrier, so no length and no lever; neither proved, the touch is not in the face's own plane and is not read | – | OK |
| touch_arc.rs (`holding`: the same readers) | TouchArcRead::InArc | how far inside a touch's arc the point's parameter on either edge is (`Parting::inside_first_by`), proved on its sign (`k_stats::prove`): the arc's ends stand past the band's escalation, so a point read on both edges is well to one side of either | the edge's parameter | OK: a proof, against no band, so its unit is the carrier's own |
| touch_arc.rs (`parts`) | TouchArcRead::StopsInArc | along a carrier, how much further the end of a touch's arc is than the edge's own end, both run from the point, and the other way about (`run_from` round a closed carrier), each proved on its sign (`k_stats::proved`): an edge that runs on out of the arc has parted, and only one proved to stop in it is asked `Parts`; neither proved, the pair is unread | the edge's parameter | OK: a proof, against no band, so its unit is the carrier's own |
| touch_arc.rs (`parts`) | TouchArcRead::Parts | how far the edge that stops first in a touch's arc stands from the other's carrier at its end (the lesser of two where both stop): the most that the two part while both run | m | OK |
| touch_arc.rs (`bend_slowly`) | TouchArcRead::BendsSlowly | `1/16 − (κₓ + κ_y)·ε`, the bounds of two edges' curvatures (`curvature_hi`) by the band's zero, proved on its sign (`k_stats::proved`): two that leave a point far apart by their directions are taken at them only where neither can turn that far within the band | – | OK: a curvature by a length. Near the bound a touch is asked for, and the directions would have said the same |
| census.rs (`RayReader::of`) | CensusRead::RaysNear, CensusRead::RaysRound | `±(c − ½)` and `−½ − c`, `c = d̂ₓ·d̂_y`, and `±s − ½` and `±s`, `s = n̂·(d̂ₓ × d̂_y)`, the unit directions in which two edges leave a point, each proved on its sign (`k_stats::proved`): two within sixty degrees are ordered by what they do as they run, and of two proved further the sine says which way round is the shorter, but within sixty degrees of the opposite way, where neither is said | – | OK: near and far are each proved, so a box over a bound is neither and the ways left are tried; a pair beside a bound is ordered alike on both sides of it |
| merge_faces.rs (`merged_outline_ring`, through `Body::planar_loop_winding`) | LoopTurnRead, as above | the same reading of each loop of the merged face | as above | OK (F4) |
| splitting/section_loops.rs (`loop_sense`) and chord_join.rs (`loop_holds_outer`), through `Body::planar_loop_winding` | LoopTurnRead, as above | the same reading, of a section loop and of a one-site loop's two sides | as above | OK (F4) |
| pcurves/decision.rs (`spline_gap_closes`: `net_stretch`) | pcurve_loop_continuity | a SPLINE chart's (`Nurbs`/`Approx`) joint gap, on the sheet lifted by the joint's `u` and `v` periods where the net closes in each: Δu × `sup \|S_u\|` and Δv × `sup \|S_v\|` (`net_stretch`, `geom_brep::stretch_ends`), the chart's own metre stretch, by its two ends over the box | m | OK (`metered_sup_between` door: an escape metred through a certified upper bound can only refuse) |
| pcurves/decision.rs (`near_pole_gap_closes`: `joint_arm`) | pcurve_loop_pole_gap | at a joint whose orbit marks missed (undecided, or the gap on one) at a band-sized lever (`lever_periods`; a vertex near a pole, or off a narrow cone's apex by more than the band with its lever `|p − apex|·sin α` under it): (gap − m·step) × the vertex's own distance from the axis, for the offsets m of the joint's `Orbit` (`Periods`: 0, ±1 whole periods; `HalfPeriodsWithTwin` where the image has a sphere twin: 0, ±1, ±2 half periods), then the two branches astride the mark the marks' walk stopped on (`Period::decide`), each a lift of the one point. Zero takes m; an offset in band, where none closes, escalates over the marks' decided on-mark miss | m | OK (`metered_sup` door; the rate is the vertex's own distance from the axis, exact there, so an escape it admits is ≤ ε in metres at that vertex) |
| pcurves/decision.rs (`joint_has_room`: `axis_distance`) | loop_windings_joint_room | `loop_windings`' room fence, per joint off the singular set: a quarter of the chord two of the joint's chart ends would span half the orbit's step apart, `sin(step/4)/2` (`sin(π/4)/2` on a sphere, `1/2` on a cylinder, cone or torus) × the ends' least distance from the axis, `d − 2ε` at the vertex's own `d` | m | OK (levered door). It is an escape claim on the conservative side: only a definite `Positive` admits, so the chord `2·(d − 2ε)·sin(step/4)` is past four times the band's escalation, `4·K·ε > 4ε`, the joint bound, at every `K > 1`: no two chart ends of the joint lie half a step apart, and the decided integer is the joint's own. A spline chart is exempt: its joints decided their lifted chart-space gap |
| pcurves/site.rs (`turn_element`) | pcurve_turn_closes | a killed half's two vertex points' 3-D distance: whether its carrier is closed, so the kill crosses it by a turn | m | OK (`Margin::of` a distance; only a decided `Zero` reads the ends as one point, and the turn is then decided at that point by the walk's own joint decision, which takes the coincidence as given) |
| pcurves/decision.rs (`decide_joint`: `joint_arm`) | pcurve_loop_branch | (gap − (m+½)·step) × the joint vertex's distance from the chart axis (analytic; `step` the orbit's: half a period on a sphere, whose twin sits half a period over, a whole one elsewhere) or `chart_u_arm` (spline); the second channel where the chart closes in it: (gap − (k+½)·τ) × its polar radius on a sphere or torus, (gap − (k+½)·p_v) × `v_meter` (the net's `sup \|S_v\|`) on a net closed in `v`, `p_v` its knot domain's length | m | OK (`metered_sup` door, both channels: the analytic charts' exact vertex lever and polar radius serve as both members of the pair, a net's stretch as its sup). NOT by the escape argument: a mark decision is not an escape claim, and a larger arm decides marks more readily. It is sound because the arm is positive, so a decided sign is the sign of `gap − mark` itself, and the cell between two decided marks holds exactly one orbit point; the arm's size only sets how near a mark a gap may sit and still decide. Where the margin `step/2 × lever` exceeds the joint bound (the chart ends `≤ 4ε` apart in metres, `decide_joint`'s docs), the decided integer is the joint's true deck element. It does not everywhere the incidence reads `Off`: `Off` only puts the vertex `K·ε` from the singular set, so near a pole at a small `K` the lever is about `K·ε`, and near a narrow cone's apex it is `p·sin α`, small even at `K = 10`. There a mark may decide a different orbit point, but only one equally near the joint; every orbit point lifts the same 3-D point, so the lift stays continuous in metres to the joint bound. Where a mark misses there, the near-pole read (`pcurve_loop_pole_gap`) tries the orbit's offsets about the image and the two branches astride the mark the walk stopped on, and takes one the gap meets within ε at the lever; one in band escalates; only a gap decided off every offset it tries refuses (on a mark): with both branches astride the mark decided off, `π·lever ≥ escalate` and every other orbit point is at least `3π·lever − ε` off, so none is within the band, at any `K > 1`. No decided integer names a different point |
| pcurves/decision.rs | pcurve_loop_pole_joint | a spline net's `u` reach (`net_reach`): its `u` knot domain's length × `sup \|S_u\|` (`Margin::metered_sup_between`), the metres a whole `u` sweep moves a point at most; the stretch alone is a rate (m per parameter unit) and is not compared with the band. An analytic chart's joint reads `chart_singularity_at_vertex` instead | m | OK |
| chart_singularity.rs (`vertex_at_singular_point`) | chart_singularity_at_vertex | a vertex's stored point's 3-D distance to one singular point of its chart (a sphere's pole, a cone's apex, a spindle sheet's apex or a horn's cusp, a spline net's collapsed side): the one incidence reading, which `locate`'s at-vertex placement, the joint's turn (`singular_at`) and tier 3's wrap-tip rule read | m | OK (`Margin::of` a distance) |
| pcurves/decision.rs (`decide_joint`) | pcurve_loop_v_stretch | a spline net closed in `v`: its `v` reach (`net_reach`), the `v` knot domain's length × `sup \|S_v\|` (`Margin::metered_sup_between`), the `v` companion of `pcurve_loop_pole_joint`'s net-level read; a reach decided past the band reads the `v` marks, one decided under it is `kv = 0` on an ordinary joint, one in band refuses the joint (`PcurveMintError::NetStretchUndecided`) | m | OK |
| pcurves/mint.rs (`iso_schedule`, which names the label) → geom-brep edge_nurbs.rs `probe_pick` for the candidates held in `T`, and pcurve_cache.rs `PcurveCache::admit_line` for the lines that measured feet place | pcurve_iso_line_rim | a straight edge's carrier points at both ends and a quarter span in, against the chart's point at a candidate iso image's own parameter there: the largest of the three 3-D distances, for a `Line` carrier described as a chart image or a scaffold | m | OK (`Margin::of` a distance; only a decided `Zero` selects a candidate, and the full iso certification follows the selection, or for a measured line is asked inside its entry, before it is selected; an escalation is deferred and answered only when no candidate holds) |
| pcurves/mint.rs (`iso_schedule`, which names the label) → geom-brep edge_nurbs.rs `probe_pick` for the candidates held in `T`, and pcurve_cache.rs `PcurveCache::admit_line` for the lines that measured feet place | pcurve_iso_wall_seam | a seam's carrier points at both ends and a quarter span in, against the chart's point at a candidate image's own parameter there: the largest of the three 3-D distances, for a seam stated as an iso line in another chart. The label decides every candidate the wall-seam arm hands the boundary-iso schedule: the stated columns (each chart boundary and the column the start's foot names), the closed-form columns and rows, and the measured maps | m | OK (as `pcurve_iso_line_rim`: `Margin::of` a distance, only a decided `Zero` selects, an escalation is deferred and answered only when no candidate holds, and the full iso certification follows the selection) |
| pcurves/mint.rs (`iso_schedule`, which names the label) → geom-brep edge_nurbs.rs `probe_pick` for the candidates held in `T`, and pcurve_cache.rs `PcurveCache::admit_line` for the lines that measured feet place | pcurve_iso_shared_row | as `pcurve_iso_wall_seam`, for a seam stated as a shared row (D2's structural selector): the largest of the carrier's 3-D distances from the chart at a candidate image's own parameter, at both ends and a quarter span in, over the row's image on this chart, a column's `v` map at each chart boundary and at the column the start's foot names, the closed-form columns and rows, and the measured maps | m | OK (as `pcurve_iso_line_rim`) |
| pcurves/mint.rs (`iso_schedule`, which names the label) → geom-brep edge_nurbs.rs `probe_pick` for the candidates held in `T`, and pcurve_cache.rs `PcurveCache::admit_line` for the lines that measured feet place | pcurve_iso_seam_column | as `pcurve_iso_line_rim`, for an `Intersection` or `OnPair` seam on a spline chart: the largest of the carrier's 3-D distances from the chart at a candidate column's or row's own parameter, at both ends and a quarter span in, over the closed-form columns and rows and the measured maps | m | OK (as `pcurve_iso_line_rim`) |
| pcurves/mint.rs (`net_closes_as`, for `chart_u_period` and `chart_v_period`; the name rides a `(name, pairs)` tuple) | pcurve_chart_u_closed / pcurve_chart_v_closed | `‖P_first − P_last‖`, each control point of the net's first boundary column (row) against the matching one of its last, bare | m | OK (only a decided `Zero` at every pair closes the channel; the weights the test does not compare, and the in-band fold, are `work/pcert/chart-u-period-folds-an-in-band-net-closure-into-no-period.md`'s, neither a dimension question) |
| chart_singularity.rs (`spline_collapsed_row`, read by `spline_side_spans`; the one reading of a collapsed side: `pcurves::chart_side_bounds`, `section_cert`'s W1′, and the plane × spline door) | pcurve_chart_side_spans | `‖P_first − P_k‖`, the first control point of the net's row along a chart side against each other one, bare | m | OK (`Margin::of` a distance; only a decided `Positive` at some pair reads the side as spanning, and spanning is the side's condition to clear: a decided `Zero` or an escalation keeps it collapsed, the refusing side) |
| pair_section/spline_implicit.rs (`SplineImplicitPose::hull` and `door`) and spline_implicit/sweep.rs (the regularity sweep, C5 stage 3) | section_nurbs_plane_coincident / section_nurbs_plane_pole / spline_sweep_excluded / spline_sweep_regular | the net's largest control-point height over the plane (`decide_magnitude`); each point of a collapsed side's row, its height over the plane; the plane's height over a cell on the accounting's first-order box, over the normal's length (a curved partner's form over the cell's box, over the upper bound of its distance divisor); the same floor over a stretch of a side of the wall, on the side's composite with the form (spline_implicit/sides.rs `past_the_band`, through sweep.rs's `floor_metres` and `in_band`; the cut's steering read of it, `steers_past`, is F58); the wall's slope off the partner along `u` or `v` over a cell, `∇f·S_d / (sup‖∇f‖·sup‖S_d‖)` (`n` and its length on the plane), levered by the feature extent | m | OK (heights are lengths; the slope is a sine levered by the extent, as `ssi_transversality` is) |
| pair_section/spline_implicit/pole_lines.rs (a plane through a pole of a spline wall) | section_nurbs_pole_line / section_nurbs_pole_clear | the greatest height over the plane of a chart line's control points, at each knot (`decide_magnitude`); the least sine that a cell with no line leaves its poles at, off the plane, by `Margin::levered` at the net's certified diameter | m | OK (a bound on a length, zero reads the line in the plane; a certified lower bound on a sine times an extent, positive reads the cell clear but for its poles, in band escalates) |
| pair_section/spline_implicit/faces.rs (`Ends::stands` and `Ends::of`, the two faces asked first) | FaceEndRead::Past / FaceEndRead::PastOne | the first is the reader door's question over a face's ends, taken in turn (`geom_core::k_stats::read_in_turn`), and the second each end's own reading: how far past an end of the implicit face the wall stands at least over a cell: the end-coordinate net's hull over the cell, a coordinate along a unit direction of the partner's frame less the face's end there and the slack its edges may stand off by; for a cell at an end, the same with a shortfall stretched to the length along the partner's own coordinate; and at a sphere's, torus's and cone's ends, how far the end stands from the pole, crown or apex, and on a torus how far the angles that hold the face pass its edges' and how far short of a turn they stop, each as a length on a circle (`FaceEndRead::Past`) | m | OK (each is a length along a unit direction) |
| pair_section/spline_implicit/faces/patch.rs (`Patch::of`) | ImplicitPatch::Gap | the angle that a face's window leaves of a whole turn, times the greatest radius the patch turns at, or a torus's tube radius | m | OK (an arc's length) |
| pair_section/spline_implicit/curved.rs (the curved partner's `hull` and `door`, C5 stage 1) | section_nurbs_implicit_hull / section_nurbs_implicit_coincident / section_nurbs_implicit_pole | each Bézier cell's enclosure of the composite `f∘S` (`hull(N)/hull(D)`) over the upper bound of the form's distance divisor over the net's hull in the partner's frame, a floor on the distance; the largest such `|f|` through `Meters::over` at the hull's least radial reach, a ceiling on it (`decide_magnitude`); `f` at a collapsed side's point over the divisor's upper bound there | m | OK (each is a distance bound in metres through the divisor, `|f| ≤ d·divisor`, read in the direction its decision needs) |
| pair_section/spline_implicit/sweep/critical.rs (`decide`, a critical point of `φ`, C5 stage 3) | spline_critical_value | `φ` over the Krawczyk box of `∇φ`'s one zero: on the plane its height, on a curved partner a ceiling in metres on its distance, `Meters::over` at the box's least radial reach (`decide_magnitude`) | m | OK (a distance bound in metres, read on a ceiling, so Zero is a point within the band of the partner) |
| pair_section/spline_implicit/sweep/critical.rs (`decide`, the critical point's kind) | (no funnel: the raw sign of a certified interval) | the determinant `φ_uu·φ_vv − φ_uv²` of `φ`'s Hessian over the Krawczyk box, enclosed: `lo > 0` a touch, `hi < 0` a node, a straddle declines. It is a sign, not a margin against the band: the Krawczyk test's success already makes every Hessian in the box invertible, so the enclosure decides definiteness or declines, and no ε enters | m⁻² (the Hessian of a metre-scaled `φ` over chart units², squared) | OK (a certified sign of an enclosure, which does not funnel through `decide`) |
| split.rs (`split_edge`'s interiority) | (`curve_pair::Span::place_param_read`'s rows) | the split point's chord to each end, then its parameter side at the carrier's sup speed | m | OK (the span's one reading; an inf-metered Zero read an arc up to the speeds' ratio of the band) |
| validate.rs:1662/1847 | planar_face/boundary_residual | plane residuals | m | OK |
| validate.rs:1795 | tangent_second_order | κ_rel × arm²/2 | m | OK |
| validate.rs (check 6's planar arm, through `Body::planar_loop_winding`) | LoopTurnRead, as above | the same reading of each loop of a planar face | as above | OK (F4) |
| validate.rs (check 7, `PLUS_V_SIGN` → `props::role_walk_set` → `props::read_sign`) | positive_volume_exact | the solid's volume, its certified enclosure's sign alone, in one decision (a closed sum beside a quadrature through `Margin::less_between`, over both its ends): `Margin::sign_of` against `Band::enclosure_sign()` (D10's bandless sign read) | — | OK (no length is held against the band, so there is no dimension to convert) |
| props/settle.rs (`Claim::step` → `relation_step`, `Claim::checked`) | the caller's name (`Settle::AtMost`, `AtLeast`, `Contains`; the kernel asks none of itself) | what a claim on a volume leaves: `bound + tolerance` less the closed-form faces' sum at the scalar, less one allowance added outward: the quadrature's end, and what a move of the boundary's points by less than ε changes (`geom_brep::boundary_move`); and, before a volume is read, the tolerance and `hi − lo` themselves. Each is a volume read for its sign alone: `Margin::sign_of` against `Band::enclosure_sign()` | — | OK (no length is held against the band, so there is no dimension to convert; it was `(bound − V)/A`, a mean thickness, against the band) |
| geom-brep sector_shape.rs (the three rungs) | sector_arm / sector_reflex / sector_straight | arm = shorter bounding chord (m); sin/cos × arm | m | OK — ONE implementation since the S5 sector-predicate unit, and since #652 ONE name set: the former `bool_sector_*` / `split_sector_*` pairs were the same computation on the same quantity, which is why this was already one row |
| sector_shape.rs (`apex_shape`) | sector_apex_tilt / sector_apex_window | `sin α·‖n_r‖` levered by the arm (m): how far the plane's side varies round a cone's apex rulings; `2 sin α·sin(Δφ/2)` levered by the arm (m): the chord between two rulings' points a lever out, the window's width and an extremal ruling's distance in from each bound | m | OK (SPLITDOOR) |
| face_normal.rs (`cone_point`) | cone_off_axis / cone_at_apex | a point's distance off a cone's axis, and from its apex (m), through `Margin::norm3` | m | OK (SPLITDOOR; `cone_off_axis` was `bool_cone_off_axis`) |
| face_normal.rs (`face_outward_normal_at_foot`) | foot_off_locus | a point's distance off a cylinder's axis or from a sphere's centre (`Margin::norm3`), and its height over a cone's apex plane along the axis (`Margin::of`), in m | m | OK (CLEAVE) |
| splitting/classify.rs (`split_vertex_side`) | split_vertex_side | plane residual | m | OK |
| geom-brep curve_face/plane_crossing.rs and curve_face/pose.rs, curve_face/cross.rs (the plane arm's pose, `place`) | curve_face_pose_plane_parallel / curve_face_pose_belly_graze / curve_face_pose_graze_side / curve_face_cross_apart / curve_face_cross_order (a span place is `curve_pair::Span::place_param`'s, below) | plane residual; rooted amplitude; the roots' chord (`_roots_apart`), then their parameter gap × the span's sup speed (`_root_order`) | m | OK |
| geom-brep curve_face/stretch.rs (`reach_toward`, `stretch`) | curve_face_stretch_chord / curve_face_stretch_order | a probe's chord to the vertex; the next probe's reach along the span less the run's length at its greatest speed, or two span parameters' difference, each proved on its sign alone (`curve_pair::compare`) | m / m or the span's parameter | OK |
| geom-brep curve_face/carrier_distance.rs (`ends_then` and `between`, for the end rule and `Stored::until`) | curve_face_end_run_at / curve_face_end_run / curve_face_end_run_off_axis / curve_face_end_run_nearest | the distance from the face's surface to a point of the edge, a line's nearest point among them; its range over a piece at the upper end (`piece_range`), a conic's highest and lowest points over a plane, at the band's zero and, scaled by zero over escalation, at its escalation, and the least a line's run with no nearest point can stand at, by its tangent at an end, or on a spheroid by the planes that touch it beside the run's ends and its nearest point; the medial axis's distance past the piece; a run's end from its line's nearest approach, two parameters of a unit-speed line | m | OK |
| geom-brep curve_face/carrier_distance.rs (`recorded_run`, for the end rule, `between` and `run_on_curve`) | geom_brep::EndRunRead::Throughout | whether a run lies on the object throughout: Zero where every piece of it is decided within the zero, Positive where a point of it is decided past it, on either side. A walk's answer (`k_stats::answered`), and no margin of its own: each piece's and each point's is `EndRunRead::Run`'s or `EndRunRead::At`'s, which reach the node only where the run is undecided | – | OK |
| geom-brep curve_face/carrier_distance.rs (`run_on_curve`) | geom_brep::EndRunRead::Run / geom_brep::EndRunRead::Plane | the greater of a line's distances from a line at the two ends of its run; how far a conic goes along the line from end to end, twice the root of the squares of its semi-diameters' parts along it | m | OK |
| splitting/classify.rs `reach_clears` | split_gate_box_side | an unarmed entity's reach, read in the plane's own frame, against the plane: its gap from the plane's offset along the unit normal, less the face's own error, or the sweep pad where that is not derived (metres) | m | OK |
| ray_walk.rs (via `containment.rs`'s `ROWS`) | point_in_loop_segment | a loop segment's own length — the degeneracy gate, through the `Margin::norm3` door | m | OK (split off `point_in_loop_boundary` by #712, which was deciding two questions under one name) |
| ray_walk.rs (via `containment.rs`'s `ROWS`) | point_in_loop boundary/side/advance | distances; m²/m advance | m | OK |
| splitting/containment.rs (`certify_plane`) | point_in_loop_plane / point_in_loop_query | a vertex's, conic centre's or control point's offset `(p − o)·n̂` off the plane, and a conic's or spiric's plane tilt `\|axis × n̂\|` levered by its larger semi-axis (a spiric's by `R + r + \|offset\|`); the query's offset `(q − o)·n̂` | m | OK (CLEAVE) |
| splitting/containment.rs (the frame gate) | point_in_loop_arm | sin(member, plane normal) × loop extent (the member's in-plane fraction) | m | FIXED (was dimensionless schedule norm) |
| ray_walk.rs (via `containment.rs`'s `ARC_LOOP_ROWS`) | point_in_arc_loop_segment/boundary/side/advance | the point_in_loop rows over an arc-bearing loop's STRAIGHT edges (`on_segment` per chord edge, `ray_crossings` masked to chord edges): distances; m²/m advance | m | OK (ATREST-9) |
| splitting/containment.rs (`point_in_loop`) | point_in_arc_loop_arm | the frame gate, as point_in_loop_arm with the curved edges' reach in the extent | m | OK (ATREST-9) |
| splitting/containment.rs (`ConicArc`, `arc_crossings`) | point_in_arc_loop_conic_span / _straddle / _advance | `_span` / `_straddle`: (τ − width) through the turn rule (geom-brep's table, `Period::turn`) at `Exact(radius)` on a circle and `Bounded(turn_defect_speed_lo, turn_defect_speed_hi)` on an ellipse, read for "not over" (an undecided turn is kept as an arc only where `TurnUndecided::not_over_at_sup` admits it; any other escalates); a ray's crossing is the co-surface arm's (`geom_brep::curve_pair::on_surface`, the crossing reading's `curve_face_pose_*` and `curve_face_cross_*` rows, the meeting's place on the arc's span and an arc's offset from the ray's square plane it is parallel to among them): `_advance` the meeting's distance `(y − q)·d` along the unit ray | m | OK (ATREST-9) |
| splitting/spiric_arc.rs (`PiecedArc::contact` on a `SpiricArc`, through `LoopEdge::contact`) | point_in_arc_loop_spiric_end / _clear / _on / _leaf; bool_contact_spiric_end / _clear / bool_contact_spiric / _leaf | the distance from the point to an end of the arc; `|q − P(v_m)| − S·h`, a piece's ball's clearance from the point; `|q − P(v_m)|`; `S·h`, the ball's own radius, or a multiple of it | m | OK (CLEAVE) |
| splitting/spline_arc.rs (`PiecedArc::contact` on a `SplineArc`, through `LoopEdge::contact`) | point_in_arc_loop_spline_end / _clear / _on / _leaf; bool_contact_spline_end / _clear / bool_contact_spline / _leaf | the distance from the point to an end of the arc; `|q − c| − ρ`, a piece's control ball's clearance from the point (`c` its Bézier net's bounding-box centre, `ρ` its farthest control point's distance from `c`); `|q − c_0|`, the distance to the piece's start point; `ρ`, the ball's own radius, or a multiple of it | m | OK (SPLICE) |
| splitting/spline_arc.rs (`PiecedCrossing::crossings` on a `SplineArc`) | point_in_arc_loop_spline_side / _turn / _advance | `(c_k − q)·n`, a control point's offset from the ray line; `s_{k+1} − s_k`, a step of those offsets along the control polygon; `(c_k − q)·d`, a control point's advance along the ray | m | OK (SPLICE) |
| splitting/containment.rs (`LoopEdge::contact`, the boundary pre-pass) | curve_carrier_gap / curve_carrier_clear / curve_carrier_straddle / curve_pair_span_end_chord / curve_pair_span_end_side / curve_pair_span_end_straddle | a conic arc's boundary reading, `geom`'s on-carrier reading and the span's reading of its ends at the point's foot (the `bool_contact_arc_span` row above); every distance in metres, the side metered by the carrier's greatest speed | m | OK (CONTACT-4) |
| splitting/neighborhood.rs (`wide_entries`) | split_bisector_side | bisector·n̂ × arm (a conic edge's departure is the one bound-side reading's, `topo::bound_side`: `enters_material{,_arm}`, then `conic_flat` / `conic_bend` / `conic_bend_side`) | m | OK |
| chord_join.rs (`apex_section_ruling`; the split's `apex_germ`, the Boolean's `vtxfac::pierce_apex_germ`) | germ_apex | the signed chord between two rulings' points a unit out from a cone's apex (`ConeApex::turn`), the lesser from each bound of the cut's sub-sector, levered by its arm (m): a section ruling lies inside it | m | OK (SPLITDOOR) |
| boolean/vtxfac.rs (`pierce_apex_germ`) | bool_pierce_apex_plane | the length of the pierced face's outward unit normal (dimensionless), levered by the apex sub-sector's arm (m) through `UnitVec3::levered`: the normal is a unit direction | m | OK (SPLITDOOR) |
| splitting/order.rs (`sort_along`) | split_join_line_order | how far one of a face's crossings lies past another along its section (m) vs the run's band: a real distance apart or one point. A planar face's is the difference of along-line coordinates; a curved face's is the eccentric-anomaly difference times the conic's speed halfway, the arc length to second order | m | OK (CLEAVE) |
| splitting/order.rs (`group_coincident`), splitting/join.rs (`conic_pairs`), splitting/wall_runs.rs (`pair_along`) | split_join_line_gap | the same gap between successive sorted crossings of one face (m), and across a conic's branch cut, and along a spline wall's section the parameter gap at the carrier's speed halfway, vs the run's band: Zero is one point, Positive two | m | OK (CLEAVE) |
| splitting/join.rs (`line_pairs`) | split_join_face_line / split_join_face_line_floor / split_join_face_line_clear | the plane face's stand-off from the split plane over its region (`geom_brep::claim::all_points_as`: the range of the plane's signed distance over the face's cover, m), and where that range is in band, a point known on the face read past the band (`claim::some_point_as`: its signed distance, m): the face's section line exists | m | OK (CLEAVE; U2a) |
| splitting/join.rs (`ruling_pairs`) | split_join_ruling_side | a crossing's distance from one section ruling less its distance from the other (m): which ruling it lies on, Zero where the rulings meet (a cone's apex) | m | OK (CLEAVE) |
| splitting/join.rs (`ruling_pairs`) | split_join_ruling_germ | a germ's sine from one section ruling less its sine from the other, levered by the face's farthest crossing from the apex (m): which ruling an apex crossing leaves along | m | OK (SPLITDOOR) |
| splitting/join.rs (`conic_pairs`) | split_join_conic_heading | the sine `(n_plane × n_out)·Ĉ′` between the section's heading into the face and the conic's unit tangent, levered by the wall's `curvature_lever_arm` (the cylinder's or sphere's radius) (m): how far the section runs from tangent to the wall, and so which way along the conic enters the face | m | OK (CLEAVE) |
| splitting/wall_runs.rs (`foot`, through `CarriedSection::heading`) | split_join_wall_heading | the germ's component along the carried section's unit tangent at the crossing's foot, levered by the section's `lever` (m): which way the section runs into the wall from the crossing. The boolean's join reads the same quantity under its own name | m | OK |
| splitting/rules.rs (`apply_rule_a`, `neighbours_side`; read through `splitting::parallel_face`) | split_sector_extent / coplanar / coplanar_floor / clear / on_side / enters arm | extent; a face's stand-off from the split plane over its region, of any kind (`geom_brep::claim::all_points_as`, m); a point known on it, its signed distance (`claim::some_point_as`, m); how far its range reaches off one side (`claim::all_points_on_side_as`, m) | m | OK |
| splitting/knife_edge.rs (`knife_edge`) | split_knife_edge_ruling / split_knife_edge_ruling_straddle / split_knife_edge_lean_along / split_knife_edge_lean_known / split_knife_edge_side / split_knife_edge_point / split_knife_edge_from_below / split_knife_edge_straddle, over `classify_dihedral`'s own rows | the wedge between the split plane and a wall, as tier 3 meters an edge's. The plane's lean along the wall's ruling is its normal's cosine to the ruling × the farthest the face reaches along it, and from below × the length of that ruling known to lie in the face; whether the ruling runs in the sector is the sine from it to each bound × the sector's arm; the lean across is the dihedral's, read off the plane with the lean along the ruling taken out, over the face's reach across the ruling and from below over its run on the wedge's side. The side is the cosine of the two normals × the face's reach; a known point is read by its distance off the plane | m | OK |
| chord_join.rs:1114 | split_tangent_chord_forward | dimensionless param diff × ‖dir‖ | m | OK (metered door; a line's ‖dir‖ is its exact speed and so an `InfSpeed`) |
| chord_join.rs (`arc_leaving`) | chord_arc_leave_germ | a boolean germ's unit direction against the conic's unit tangent at the chord's start, `dir·Ĉ′(θ₁)` (the cosine between them), levered by the semi-major axis | m | OK (REACH) |
| chord_join.rs (`arc_leaving`) | chord_arc_leave_section | the split's `±(n_plane × n_out)` against the same unit tangent (the sine between plane and wall times that cosine), levered by the wall's `curvature_lever_arm` at the chord's start: the quantity and the lever `split_join_conic_heading` decides it on | m | OK (REACH) |
| chord_join.rs (`arc_leaving`) | chord_arc_leave_section_aligned | where `chord_arc_leave_section` reads Zero: the split datum's unit direction against the unit tangent (the cosine between them), levered by the semi-major axis, as `chord_arc_leave_germ` is; Zero names the broken invariant, a sign the graze | m | OK (REACH) |
| chord_join.rs:1411 | split_conic_inplane_mid | plane residual at midpoint | m | OK |
| boolean/join.rs (`ring_run_turn` on a cylinder's wall, through `chord_join::chart_island_region` and `Region::turn`) | LoopTurnRead, as above | the same reading on the wall unrolled in metres, laid out at `√(1 − 4ε/R)` of its size round the axis, where a movement in space by less than ε is one by less than ε | as above | OK (F4) |
| chord_join.rs (`path_island_winding_closed_by`) | RingPathRead::Winds | the question's answer, no comparand: which way a ring's run and its chord wind, read by paths to the chord's middle and then to each run edge's | sign alone | OK |
| ring_path.rs (`CarrierPath::lean`, read by `chord_join`'s `path_island_winding`) | split_ring_path_lean | `−a·(N × t)/‖N × t‖` (the cosine between a path's arrival and the left normal of the curve it arrives on, at the middle of the closing chord or of a run edge), levered at `Quadric::lever` (the sphere's radius, the radius of the cone's parallel through that middle, or the smaller of the torus's tube radius and its parallel's there), or on a spline wall the arm the path states (`IsoPiece::reach`: the chord of the iso piece it arrives along, no longer than that curve's radius of curvature where it stops) | m | OK (TANG; SECTARMS) |
| ring_path.rs (`Quadric::off_apex`) | split_ring_path_off_apex | a point's distance from a cone's or a torus's axis, shrunk toward zero by the reading's resolution (its points' spread about its own first point; `ring_path::resolution`) (`charge`, `resolution`) | m | OK (TANG) |
| ring_path.rs (`Quadric::paths`) | split_ring_path_span | `‖â × b̂‖` (the sine between a sphere path's ends), levered at the sphere's radius, shrunk toward zero by the reading's resolution (its points' spread about its own first point; `ring_path::resolution`) (`charge`, `resolution`) | m | OK (TANG) |
| ring_path.rs (`Quadric::paths`) | split_ring_path_nappe | a cone path end's height along the axis from the apex, shrunk toward zero by the reading's resolution (its points' spread about its own first point; `ring_path::resolution`) (`charge`, `resolution`) | m | OK (TANG) |
| ring_path.rs (`Quadric::ruled_paths`) | split_ring_path_rise | the length along the end's ruling from the turn to the end: the difference of a cone path's ends' slant distances from the apex, or of a cylinder path's ends' heights, shrunk toward zero by the reading's resolution (its points' spread about its own first point; `ring_path::resolution`) (`charge`, `resolution`) | m | OK (TANG; SECT) |
| ring_path.rs (`Quadric::ruled_paths`) | split_ring_path_turn | the length of a ruled path's arc round the end's parallel, its sweep times that parallel's radius, shrunk toward zero by the reading's resolution (its points' spread about its own first point; `ring_path::resolution`) (`charge`, `resolution`) | m | OK (SECT) |
| ring_path.rs (`path_parity`) | split_ring_path_rulings_distinct | the distance between a cylinder ruling piece's line and a loop ruling's, shrunk toward zero by the path's resolution (its points' spread, and its conic arcs' far-carrier charge through `carrier_resolution`) (`charge`, `path_resolution`) | m | OK (SECT) |
| ring_path.rs (`certified_crossings`) | topo::RingPathRead::PieceExtent | a path piece's length, shrunk toward zero by the path's resolution (its points' spread, and its conic arcs' far-carrier charge through `carrier_resolution`) (`charge`, `path_resolution`); for a spline wall's iso piece, an upper bound on it, its parameter span metered at the iso curve's greatest speed (`Margin::metered_sup`), uncharged; zero, the piece crosses no certified arc | m | OK (SECT; SECTARMS) |
| ring_path/spline_wall.rs (`SplineWall::paths`) | split_ring_path_wall_foot | the distance between a path's end and the wall's point at its foot's chart parameters, `‖S(u, v) − p‖`; zero, the foot is the end | m | OK (SECTARMS) |
| ring_path/spline_wall.rs (`SplineWall::paths`) | split_ring_path_wall_arrival | the extent from below of the iso piece a wall path arrives along (`geom_brep::edge_extent_inf`: how far apart two of its points stand at least), shrunk toward zero by the reading's resolution (the ends' and the wall's net's spread about the path's start; `ring_path::resolution`) (`charge`, `resolution`); zero, the path is not asked | m | OK (SECTARMS) |
| chord_join.rs (`carried_chord_spec`) | chord_carried_at_seat | a carried chord end's distance from its seated component's start, `‖p − C(t₀)‖` | m | OK (SECT) |
| chord_join.rs (`carried_chord_spec`) | chord_carried_leave | a boolean germ's unit direction against the component's tangent at the chord's start, `dir·Ĉ′(t₁)` (the cosine between them), levered at the section's scale (`CarriedSection::lever`, the cylinder's radius) | m | OK (SECT) |
| chord_join.rs (`carried_chord_spec`) | chord_carried_forward | the parameter travel from the chord's start to its end the way it leaves, metered by the carrier's speed at the start; only its sign is consumed | m | OK (SECT) |
| pair_section.rs (`at_node`, read by `CarriedSection::site` and `CarriedComponent::place`) | section_site_at_node | whether a site stands at a node the section lists: its distance from the node, `‖p − node‖`; Zero is the node, an undecided one escalates, and a site decided off every node yet on two arcs that share one escalates on that distance | m | OK (SECT) |
| pair_section.rs (`SectionNode::ray_running`, read by `topo`'s `boolean::node::apex_arc` and `chord_join`'s `carried_chord_spec`) | section_node_ray | whether a direction leaving a node runs along one of its rays: `‖d̂ × r̂‖` (the sine between them), levered at the caller's arm (a cone apex sector's arm at the pierce, the section's scale in the join); Zero names the ray | m | OK (SECTCONE) |
| pair_section.rs (`SectionNode::ray_running`, on `section_node_ray`'s Zero arm) | section_node_ray_sense | `d̂·r̂` (the cosine between the direction and a ray its sine reads along), levered at the same arm; Positive names the ray, its line's other ray reading Negative | m | OK (SECTCONE) |
| pair_section/ruling.rs (`RuledCone::tangency_azimuth`, a tangency's ruling read by `RuledCone::double_root`, for a cone pair's touch and its crossing's node) | ruling_tangency_ruling | `(â × ŵ)·v(φ)`, `ŵ` the unit part square to the axis of the direction the partner states in the shared tangent plane, `v(φ)` the unit ruling at the sweep's found angle: the sine of the half-angle times that of the azimuth from `ŵ`, levered at the section's lever (`Margin::levered`); its sign picks which of the closed form's two rulings the tangency lies on, Zero refuses `Unordered` | m | OK (SCALAR) |
| pair_section/cones.rs (`whole_ball`, which the offset lane asks through `pair_section::whole_section_ball`) | geom_brep::ConeDecision::RulingsApart | the least angle `δ` between a cone's rulings and its partner's, `max(β − α₁ − α₂, \|α₁ − α₂\| − β)`, levered from the cone's apex over the region (`ExtentBall::lever_from`). It picks what is read first: Positive reads the whole bounded section, and anything else, in the band included, reads near the edge, so it never refuses | m | OK |
| pair_section/cones.rs (`crossing_turn`, a crossing tangency's lines read by `Nodes::read`) | ruling_crossing_turn | `(l̂₀ × l̂₁)·n̂`, the sine of the two unit lines about the node's unit normal, levered at the section's lever (`Margin::levered`); its sign puts `lines[1]` counterclockwise of `lines[0]`, Zero refuses `Unordered` | m | OK (SECTCONE) |
| pair_section/cones.rs (`crossing_side`, on `ruling_crossing_turn`'s reading) | ruling_crossing_side | the partner's relative curvature along the middle of a crossing's sector 0, `h·σ/(‖∇f‖·‖s‖²)` (1/m: the form's value on the chart step `s`, over the gradient's norm and the step's squared length), levered as the sagitta `κ·L²/2` at the section's lever (`Margin::sagitta`); its sign names the surface on the normal's side there, Zero refuses `Unordered` | m | OK (SECTCONE) |
| pair_section.rs (`CarriedComponent::within_span`, read by `CarriedComponent::reads`) | section_site_in_span | whether a foot on an open arc of a circle or an ellipse lies within the arc's span: the span's last parameter less the foot's, read in the turn the span starts, metered by the carrier's speed at the foot; Zero is the arc's end, within the band of the node every reading tests first: a site decided off that node yet there lies in the band of two arcs crossing at it, and escalates. A Negative reading is confirmed by the second reading below before the site is excluded | m (metered) | OK (SECT) |
| pair_section.rs (`CarriedComponent::within_span`, on `section_site_in_span`'s Negative arm) | section_site_in_span_past | whether the reading's witness stands past the span's end by more than any carrier point within the zero of the site could: `section_site_in_span`'s metered margin plus twice the band's zero, the zero an `f64` bound the margin carries (`Margin::less` of its negation). The witness is a parameter where the carrier passes within the zero of the site, not its foot, so a point within the zero of the site lies within twice the zero of the witness's. Negative excludes the site; Positive (a witness read past the span reads inside it nearer by twice the zero) refuses as a desync; undecided escalates. Sound only for a closed-form conic component, which carries no pad; a conic component with a pad refuses as a desync before either reading | m | OK (SECT) |
| pair_section.rs (`CarriedComponent::holds`, the counted section's cross-check) | curve_carrier_gap / curve_carrier_clear / curve_carrier_straddle | a listed component's closed-form witness against a marched branch's fitted carrier, `geom`'s on-carrier reading at the witness's foot, in a band widened by the branch's tube radius (the section lies within it of the carrier) | m | OK (SECT) |
| ring_path.rs (`Quadric::paths`) | split_ring_path_off_core | a torus path end's distance from the core circle, shrunk toward zero by the reading's resolution (its points' spread about its own first point; `ring_path::resolution`) (`charge`, `resolution`) | m | OK (GERM) |
| ring_path.rs (`Quadric::torus_circle_arc`) | split_ring_torus_meridian | `n̂·â` (the cosine between a loop circle's axis and the torus's), levered at the circle's radius | m | OK (GERM) |
| ring_path.rs (`Quadric::torus_circle_arc`) | split_ring_torus_parallel | `‖n̂ × â‖` (the sine between a loop circle's axis and the torus's), levered at the circle's radius | m | OK (GERM) |
| ring_path.rs (`Quadric::torus_circle_arc`) | split_ring_torus_parallel_side | a parallel's radius less the torus's major radius | m | OK (GERM) |
| ring_path.rs (`path_parity`) | split_ring_path_torus_loop | a crossing's side of the split between its plane's two loops on a torus: `(p − c)·ê` for a meridian, `ρ − R` (signed outward) for a parallel, shrunk toward zero by the reading's resolution (its points' spread about its own first point; `ring_path::resolution`) (`charge`, `resolution`) | m | OK (GERM) |
| ring_path.rs (`Quadric::torus_circle_arc`) | split_ring_torus_crest | the height along the axis of the centre of the tube's top or bottom circle (a parallel of radius `R`), `±r` on the torus | m | OK (GERM) |
| ring_path.rs (`path_parity`) | split_ring_path_crest_graze | a parallel piece's radius less `R`: whether it runs along the cylinder `ρ = R` the top and bottom circles are read across, shrunk toward zero by the reading's resolution (its points' spread about its own first point; `ring_path::resolution`) (`charge`, `resolution`) | m | OK (GERM) |
| ring_path.rs (`path_parity`) | split_ring_path_crest_side | `ρ − R` at a segment piece's end: its side of the cylinder `ρ = R`, shrunk toward zero by the reading's resolution (its points' spread about its own first point; `ring_path::resolution`) (`charge`, `resolution`) | m | OK (GERM) |
| ring_path.rs (`path_parity`) | split_ring_path_segment_side | a ruling segment's end's offset from a loop conic's plane, `n̂·(p − c)`, shrunk toward zero by the reading's resolution (its points' spread about its own first point; `ring_path::resolution`) (`charge`, `resolution`) | m | OK (TANG) |
| ring_path.rs (`segment_misses`) | split_ring_path_segment_apart | where a segment's end lies on a loop conic's plane: the segment's midpoint's distance from the arc (from the arc of the circle of radius `b` over the conic's span, less `\|a − b\|`), less half its length, shrunk toward zero by the path's resolution (its points' spread, and its conic arcs' far-carrier charge through `carrier_resolution`) (`charge`, `path_resolution`); decided positive, the segment misses the arc | m | OK (GERM) |
| ring_path.rs (`misses_in_plane`) | split_ring_path_coplanar_apart | where a circle piece's meeting with a loop conic's plane is in the band: the gap between the piece's circle and the annulus `min(a, b)..max(a, b)` about the conic's centre, by the centres' distance (`max(d − r − max, min − r − d, r − max − d)`), shrunk toward zero by the path's resolution (its points' spread, and its conic arcs' far-carrier charge through `carrier_resolution`) (`charge`, `path_resolution`); decided positive, the two miss whatever their planes | m | OK (GERM) |
| ring_path.rs (`misses_in_plane`) | split_ring_path_same_circle | the larger of the piece's and the conic's centres' distance and each of the piece's radius's differences from `a` and `b`: decided zero, the piece runs on the arc's own circle, and the arcs' ends are read against each other's spans (`split_ring_path_in_span`, the angle levered at the radius, each reading charged the reading's resolution (its points' spread about its own first point; `ring_path::resolution`)) | m | OK (GERM) |
| ring_path.rs (`path_parity`) | split_ring_path_line_across | `m̂·d̂` (the cosine between a circle piece's plane normal and a loop ruling), levered at the piece's radius | m | OK (TANG) |
| ring_path.rs (`path_parity`) | split_ring_path_rulings_apart | `‖ê × d̂‖` (the sine between a segment's ruling and a loop ruling), levered at the segment's distance from the apex, shrunk toward zero by each direction's rounding: the reading's resolution (its points' spread about its own first point; `ring_path::resolution`) over that distance and over the loop ruling's length (`charge`, `resolution`) | m | OK (TANG) |
| ring_path.rs (`path_parity`) | split_ring_path_in_span | a crossing's distance inside a span, from its nearer end (a circle's parameter levered at its radius, a conic's at its minor semi-axis, a line's length) times the slope `\|n̂·τ̂\|` the piece crosses the other's plane at: the carrier displacement that moves the root past the end, shrunk toward zero by the reading's resolution (its points' spread about its own first point; `ring_path::resolution`) (`charge`, `resolution`: `slack / arm` in the parameter); a crossing any of whose readings is decided out of span is passed over, even where another escalates | m | OK (TANG) |
| chord_join.rs (`chart_ring_side`, retired) | split_ring_chart_window, split_ring_chart_ray_azimuth, split_ring_chart_ray_height (retired: a cylinder face re-homes its rings by a path, `path_ring_side`, read by the `split_ring_path_*` rows) | — | — | retired |
| chord_join.rs (`run_azimuth_images`' ring re-homing) | split_chart_azimuth_frame (retired: the read goes through `geom_brep::Azimuth::principal`, decided as `pcurve_chart_cut_side`) | — | — | retired |
| pcurves/decision.rs (`singular_turn`) | pcurve_singular_turn | (azimuth gap ± τ/2, against its whole-period marks) × the faces' extent, the shorter of the two edges' wedge reaches (`topo::wedge_reach`, `JointSides::lever`) | m | OK |
| pcurves/decision.rs (`half_turn_off`) | pcurve_singular_sheet | (the unit direction an edge's carrier leaves the singular point along, its chord over an eighth of the span taken across the chart's axis) · (the unit direction of its image's azimuth there) × the faces' extent (`JointSides::lever`) | m | OK |
| pcurves/decision.rs (`apex_nappe`) | pcurve_singular_nappe | an edge's height off the apex's normal plane, at its far end or mid-span | m | OK |
| geom-brep chart_singularity.rs (`sheet_apex_copy`, read by `pcurves/decision.rs`'s `apex_side` and by props' sheet arm) | pcurve_sheet_apex_copy | a chart end's `v` at a spindle sheet's apex (a joint's, or a stored lift's end) × the polar radius (`v_meter`; props: the sheet's minor radius) | m | OK |
| splitting/join.rs (`certify_section_area`, retired) | split_section_area (retired: the join asks topology alone what a section bounds, `section_kind` and `loops_have_extent`, and which way its loops turn is read by `splitting/section_loops.rs`'s `loop_sense`, the `LoopTurnRead` rows) | — | — | retired |
| splitting/join.rs (`spur_tips`, retired) | split_section_spur (retired: a slit is read from topology, by its halves' point keys, `Tree::slit`) | — | — | retired |
| splitting/finish.rs:414 | classify_dihedral arm | edge extents (m) | m | OK |

> **Anchors moved (2026-08-20).** The nine rows above that read
> `splitting/join.rs` now read `chord_join.rs`: the shared chord-join
> core moved to a top-level module, and the two `split_arc_window` /
> `split_arc_chart_orientation` / `split_sphere_section_polar` sites
> per rung became ONE each — the boolean planar-side chord was a
> hand-copy of the split lane's S9 block and now calls it. The
> dimensions and the verdicts are unchanged; only the address and the
> site count are. `splitting/join.rs` is now the split sweep alone.

| ray_walk.rs (via `chart_region.rs`'s `ROWS`) | chart_region_segment | a closed segment's own length — the degeneracy gate, through the `Margin::norm2` door | m | OK (split off `chart_region_boundary` by #712, with the door corrected from `Margin::of` in the same pass) |
| ray_walk.rs (via `chart_region.rs`'s `ROWS`) | chart_region_boundary/side/advance | the point_in_loop rows on METRED chart coordinates (plane 1 and cylinder r exactly; every other kind's certified INF arm, `chart_region_arm_inf`): distances; m²/m advance. Since #712 these decide in the SAME shared walk as the 3-D rows, under their own names. The 3-D `point_in_loop_arm` row is derived away — a fixed 2-D schedule member is in-plane by construction, so no projected-length predicate exists | m | OK (new in M9-2) |
| chart_region.rs (M9-2) | chart_region_parallel / collinear_offset | segment-pair 2×2 determinant / offset determinant over one segment's length — the perpendicular height across that segment's line | m | OK (new in M9-2) |
| chart_region.rs (M9-2) | chart_region_cross_span | crossing fraction (dimensionless) × its own segment's length — the crossing point's clearance from a segment endpoint | m | OK (new in M9-2) |
| chart_region.rs (M9-2) | chart_region_collinear_overlap | shared-span length of collinear segments (difference of metre projections) | m | OK (new in M9-2) |
| chart_region.rs (M9-2) | chart_region_cross_order | same-edge crossing-pair advance-fraction difference (dimensionless) × the edge's own length — the crossing points' separation along the boundary (the clip walk's order certificate, union fix U2) | m | OK (new in M9-2 fix pass) |
| chart_region.rs (M9-2) | chart_region_area | an intersection region's shoelace 2A (m²) / perimeter — its mean width, through the `Margin::over_lever` door | m | OK (new in M9-2) |
| outline_apart.rs (geom-brep; via `chart_region.rs`'s `outlines_area`) | outline_side | the signed distance of one edge's end from the other edge's line, by the line's own home (`Line2::side`) | m | OK |
| outline_apart.rs (geom-brep; via `chart_region.rs`'s `outlines_area`) | outline_along | a distance along an edge: a point from either end, the length two edges run together, a shared run's length signed by whether they walk it one way, or two cuts apart | m | OK |
| chart_region.rs (`matched_area`) | chart_region_match | the distance between one pair of matched vertices of two metred polygons: decided apart, their rotation is left unread; undecided, its attempt is. A rotation whose vertices are each one point is read by `chart_region_area` on the two regions' mean width, less their rings, less the greatest such distance | m | OK |
| ray_walk.rs (`walk`) | bool_point_in_solid_read / point_in_loop_read / point_in_arc_loop_read / chart_region_point_read / bool_sphere_region_read / bool_torus_region_read / bool_ruled_region_read | the reader door's question (`geom_core::k_stats::read_in_turn`), one name for each reader of the walk: whether a point its boundary pre-pass placed off the boundary is inside, inside Negative, answered by the first ray that reads it. It carries no margin of its own; an escalation under it carries the first undecided ray's | — | OK |
| containment.rs (`ConicArc::read`) | LoopRead::ConicWound / ContainRead::ArcWound / TorusRegionRead::ArcWound / SphereRegionRead::ArcWound / RuledRegionRead::ArcWound / CensusRead::CrossArcWound | the reader door's question (`geom_core::k_stats::ask`), one name for each reader: whether a conic edge winds past a whole turn, Positive no edge and Zero an arc, answered by the turn rule's rows (`ArcSpan` / `ArcStraddle` and their like); no margin, those are the attempt's | — | OK |
| census.rs (`parallel_overlap`) | CensusRead::EdgesShareRun / CensusRead::RunStart / CensusRead::RunStop | the reader door's question: whether two straight edges lie along each other over a length, Positive over one and Zero over none, and whose end it starts and stops at (Zero the first edge's own, Negative the second's start, Positive its stop); no margin, whether the two are parallel, the spans' order, the shared length and the lines' gap are the attempt's | — | OK |
| census.rs (`ee_meeting`) | CensusRead::EdgesMeet | the reader door's question: whether two straight edges meet between their ends, Zero nowhere, Positive at a point and Negative along a length, with `CensusRead::RunStart` and `CensusRead::RunStop` where it is a length; no margin, whether the two are parallel, the ends' distances from the other's line, each edge's least distance from it, how far one lies beyond the other, and the run's readings are the attempt's | — | OK |
| census.rs (`shared_interior`, `one_record_overlap`) | CensusRead::SharesInterior | the reader door's question: whether two faces on one carrier share interior, Positive yes and Negative no, answered by the region door in either frame order, the faces' own reading, or the separation reading; no margin, theirs are the attempts' | — | OK |
| census.rs (`pair_verified`) | CensusRead::RestsOverArea | the reader door's question: whether a recorded pair of faces rests over a positive area, Positive yes and Negative no, answered by the rest verdict and the region door in either frame order; no margin, theirs are the attempts' | — | OK |
| census/off_surface.rs (`carriers_part`) | CensusRead::OffSurface | how far a known point of one face stands off the other face's carrier, unsigned: exact on a plane, cylinder, sphere, cone (its nappe's line) and torus | m | OK |
| census/off_surface.rs (`carriers_part`) | CensusRead::OneWay | the least cosine of the two faces' outward normals over one face's boundary points × that face's ball's radius | m | OK |
| `geom` curves/on_carrier.rs (`Foot::on_carrier`) | CarrierRead::On / CarrierRead::OnRestarted | the reader door's question (`geom_core::k_stats::read_in_turn_with`): whether a point lies on a carrier, answered by its foot's gap or by a lower bound on its distance from the whole carrier; `CarrierRead::On` Zero on it, Positive off it, `CarrierRead::OnRestarted` where the foot is the one settled from the walk's kept piece, and `DoorRead::Unanswered` where neither reading answers and no escalation says so (a walk that cannot run); no margin, the readings' own rows are the attempts' | — | OK |
| `geom` curves/on_carrier.rs (`Curve3::settle_foot`) | FootRead::Found | the reader door's question (`geom_core::k_stats::ask`): whether a point's foot on a carrier is found, Zero yes; no margin, the search's and the admission's rows are the attempt's (F55) | — | OK |
| curve_pair/walk.rs (`return_in`) | PairWalkRead::Return / PairWalkRead::ReturnEnd / PairWalkRead::ReturnApart | the reader door's question (`geom_core::k_stats::ask`): whether a run of a part comes back to the point the part was cut at, `PairWalkRead::Return` Zero yes, with `PairWalkRead::ReturnEnd` at which of the part's ends (Negative the start, Positive the stop, Zero inside the run); no margin of their own. `PairWalkRead::ReturnApart` is a refusal's straddle, the run's distance between its pieces' floor and the foot's gap | m | OK |
| offset_derive.rs (`travel`) | OffsetDeriveRead::CornerMove / OffsetDeriveRead::CornerWay | the way a corner travels along a held edge as a plane at it moves. `OffsetDeriveRead::CornerMove` is the signed distance from the old plane to the new one; `OffsetDeriveRead::CornerWay` is the sine between the edge's one-sided tangent at the corner and the old plane, turned toward the new one, levered at the edge's certified extent (`edge_extent_inf`): Positive leads there, Zero grazes and refuses | m | OK |
| offset_derive.rs (`common_line_shift`) | OffsetDeriveRead::CornerLine | whether two planes that both move at a corner cross in a line: the sine between their normals, levered at the certified extent (`edge_extent_inf`) of a new section at the corner. Positive has the line that the corner travels with, and divides by the sine; Zero has none and refuses | m | OK |
| offset_derive.rs (`stays_off_the_old_plane`) | OffsetDeriveRead::CornerReturn | how far a corner's walk along a held edge goes past the old plane, away from the moved one, over each piece of the walk: from above the support of the carrier's cover there, and from below the signed distance of the piece's ends from the old plane. Positive has come back through it and has no root; Zero stands at it or touches it, and the walk goes on | m | OK |
| offset_derive.rs (`nearest`, `continuing_at`) | OffsetDeriveRead::SectionNearer / OffsetDeriveRead::SectionBranch | the reader door's question (`geom_core::k_stats::ask`): which of two branches of a section passes nearer the old edge's middle, or, of a marched section's components, each of its quarter points: the one known to come within a distance that the other's whole run stays past (`CarrierRead::PieceClearBy`). Its own reading, `OffsetDeriveRead::SectionBranch`, is the difference of the two distances they are known to come within | m | OK |
| boolean/edge_join.rs (`joined_spec`) | EdgeJoinRead::FarShortOfATurn | the arc left from the joined edge's far parameter to a whole turn on, metered at the least speed over that arc (`carrier_speed::speed_inf_between`), less how far another candidate for that parameter could lie | m | OK |
| solid_contain.rs (`root_off_the_face`) | SolidPointRead::RootOffFace | how far a root of a ruled face's carrier stands from the centre of the ball that holds the face, less twice the ball's radius | m | OK: a proof (`k_stats::prove_one_sided`) |
| `geom` curves/on_carrier.rs (`Curve3::one_way`) | CarrierRead::OneWay | a quarter of the carrier's speed at the kept piece's middle less the most `C′` can move over the stretch from that piece's start to the foot settled from it (`carrier_speed::accel_hi_over` times the stretch): metres per parameter, both sides | m/param | OK: a proof (`k_stats::prove_one_sided`), against no band, so its unit is the carrier's own |
| curve_pair/walk.rs (`strayed`, of a polished pair whose window bounds no reach) | PairWalkRead::OneStretch | `e − z − g − Σ min(A·w²/8, l/2)`, the band's escalation less the most two curves part between a polished pair with gap `g` and a meeting of its pieces, on each carrier `w` the parameters run between them, `A` the bound on `|C″|` over those and `l` their length; then a lower bound on the distance between the two pieces less the zero. Either proved (`k_stats::prove_one_sided`) and the pair loses no meeting; neither, and the pieces are cut finer, or at the last size the pair of spans refuses | m | OK |
| curve_pair/walk.rs (`crosses`, read by a meeting's kind) | PairWalkRead::Crosses | `g − 2K·r`, the sine between two curves at an in-band pair less twice what they turn over `r = 4(σ + e)/g`, the stretch on which they leave the band; a proof's inequality on a pure number (`k_stats::prove`), so no lever: definite Positive is a crossing, anything else leaves the meeting undecided | – | OK |
| curve_pair/pose.rs (`same_way`) | EdgePairPose::TouchAlike | `d̂ₐ·d̂ᵦ`, the directions of two conics at their touch, proved on its sign (`k_stats::prove_one_sided`): a cosine that is `±1` there, so no length and no lever; not proved, over a box, the meeting is undecided and the reading stands beside it (`OneSided::answers`) | – | OK |
| curve_pair/parted.rs (`RunsBeside::parted`), curve_pair/pose.rs (`coplanar_circles`) | EdgePairPose::Parted | `d − e`, metres: a lower bound on how far a conic stands off the other at the end proposed for its arc about a touch (for two circles, the farthest that it gets), less the band's escalation, proved on its sign (`k_stats::proved`); not proved, the meeting is undecided | – | OK |
| curve_pair/polish.rs (`Along::beside`, read by a meeting's spread) | PolishRead::Placed | `g² − K·ρ·g − 2·G·K`, `g` the sine between two curves at a pair, `K·ρ` what they turn over the box about it and `G·K` its gap against their curvature; a proof's inequality on a pure number (`k_stats::prove`), so no lever: definite Positive places the closest pair within `√2·σ_w·g` over it, zero or Negative places none and refuses, and undecided escalates; read by `own_meeting` its verdict is off the log (F102) | – | OK |
| curve_pair/walk.rs (`own_meeting`) | PolishRead::Closed | `√2·K·off²/g`, how far one step from a meeting's pair can stand from a member's own, `K` the two curves' summed curvature, `off` how far the member's can lie and `g` the sine between them: Zero takes the step's place, and in band it escalates. It bounds that distance from above alone, so past the band, or with no closest pair placed (the region's own reach then), it straddles with nothing at all and the place is left open. Verdicts off the log (F102) | m | OK |
| curve_pair/pose.rs (`spread_held`; read by a coplanar touch, a touch of the other's plane and the walk's undecided meetings) | EdgePairPose::TouchSpread | how far apart two readings of one meeting's point can lie along its carriers: Zero keeps it, in band it escalates, and past the band it refuses; with no such bound at all the refusal is `PolishRead::Placed`'s | m | OK |
| curve_pair/walk.rs (`curvature_near`) | PairWalkRead::SpeedNear | `(v/2)² − A·reach`, half the speed at a parameter less what it can change by over the parameters `2·reach/v` either side, times that half: metres squared per unit of parameter squared; a proof's inequality read by its sign alone (`k_stats::proved`), so no lever: definite Positive bounds the curvature there, and the smaller of this bound and the least speed's stands; with neither, the whole carrier's bound | – | OK |
| curve_pair/span.rs (`Span::read`, `Span::place`) | curve_pair_span_on / curve_pair_span_within / curve_pair_span_at / curve_pair_span_restarted | the reader door's questions: whether a point is on a span (`curve_pair_span_on`) and whether it is past the span (`curve_pair_span_within`), Zero no, Positive yes; `curve_pair_span_at` which end it is at (Negative the start, Positive the stop, Zero neither), and `curve_pair_span_restarted` where the parameter is a restart's; `DoorRead::Unanswered` where the question is refused on a walk that cannot run; no margin, the chords', the sides' and the carrier's rows are the attempt's | — | OK |
| curve_pair/span.rs (`Span::place`) | curve_pair_span_near / curve_pair_span_clear | a point's distance from a span: the band's escalation less it, a proof (`k_stats::prove_one_sided`) that the span is not past the band, on a line and a circle the distance in closed form and on the other kinds the gap at a foot over the span; and on a line and a circle the distance itself, past the band | m | OK |
| curve_pair/span.rs (`place_nearest`) | curve_pair_arc_nearest / curve_pair_arc_no_angle | the reader door's question: where a circle's point nearest a given one lies against an arc's ends, the verdicts `Span::place`'s; and about the axis, where there is no angle to read, the point's distance from the circle, which the refusal states | m | OK |
| curve_pair/pose.rs (`screened`, `route`) | EdgePairPose::StandsApart / EdgePairPose::EndToEnd / EdgePairPose::RunsLevel / EdgePairPose::StandsOff | the reader door's questions (`geom_core::k_stats::ask`), each Positive yes and Zero no, set out in the pose's module docs ("What the router records"); no margin, the readings' own rows (`EdgePairPose::Parallel`, `Gap`, `Tilt`, `Offset`) are the attempts' | — | OK |
| curve_pair/pose.rs (`line_line`, `Laid::lie`) | EdgePairPose::LinesLie | one of the reader door's questions: how two lines lie, Positive along each other for a length, Zero on one line with no run shown, Negative neither, with `EdgePairPose::Sense` beside the first two; no margin, the readings along either line (`EdgePairPose::Overlap`, `Offset`, `Parallel`, `Tilt`) are the attempt's | — | OK |
| chart_region.rs (`shared_area`) | chart_region_shared | the reader door's question (`geom_core::k_stats::read_in_turn`): whether two trims share an area, answered by the first of the matched rotations, the two outlines, the region walk and the interior witness that reads it. It carries no margin of its own; an escalation under it carries the first undecided reading's | — | OK |
| geom-brep curve_pair.rs (`ringed_by`) | MeetRead::Ringed | the reader door's question (`geom_core::k_stats::ask`): whether a point is in the ring of any meeting already found, Positive in one; no margin, the readings' own rows are the attempt's | — | OK |
| offset_nappe.rs (`group_nappe`) | OffsetNappeRead::GroupNappe | the reader door's question (`geom_core::k_stats::asked`): the one side of the apex a chart group's faces lie on, Positive the opening nappe, Negative the mirror; no margin, the readings' own rows are the attempt's | — | OK |
| shell.rs (`sides_turn`, `meets_axis`) | ShellRead::SidesTurn / ShellRead::MeetsAxis | the reader door's questions (`geom_core::k_stats::asked`, `geom_core::ladder::climb_any`): how a slit's two sides turn about the chart's axis, Positive each once, Negative either back, Zero through the axis; and whether any vertex of a cycle is on it; no margin, the readings' own rows are the attempt's | — | OK |
| rim_wedge.rs (`rim_exists`) | RimWedgeRead::RimExists | the reader door's question (`geom_core::ladder::climb_any`): whether two faces end on one circle, whichever pair of circles it is; no margin, the readings' own rows are the attempt's | — | OK |
| ray_walk.rs (`on_boundary`) and region.rs (`Region::on_boundary`) | LoopRead::OnPolygon / ChartRegionRead::OnBoundary / SphereRegionRead::OnBoundary / TorusRegionRead::OnBoundary / RuledRegionRead::OnBoundary | the reader door's question (`geom_core::ladder::climb_any`), one name for each reader: whether a point is on any edge of a boundary, asked ahead of its rays or paths; no margin, the readings' own rows are the attempt's | — | OK |
| boolean/carrier_touch.rs (`off_face`), boolean/face_reading.rs (`ball_clear_at`) and boolean/sectors.rs (`crescent`) | CarrierTouchRead::OffFace / FaceReadingRead::BallClear / SectorPairRead::CrescentOpens | the reader door's questions (`geom_core::ladder::climb_every`, `climb_any`): whether every cluster of a span is off a face, every boundary member clear of a ball, and some pair of bounds opens a crescent; no margin, the readings' own rows are the attempt's | — | OK |
| boolean/sectors.rs (`sector_overlap`), containment.rs (`certify_plane`) and sweep loft/stacking.rs (`rim_pinned`) | SectorPairRead::Overlap / LoopRead::InPlane / LoftRead::RimHeld | the reader door's questions (`geom_core::k_stats::asked`, `ask`): whether two coplanar corners overlap, a loop and a point lie in one plane, and a segment is one curve in two sections; no margin, the readings' own rows are the attempt's | — | OK |
| profile validate.rs (`point_in_loop`) | profile::Gate::PointInLoop | the reader door's question (`geom_core::k_stats::read_in_turn_with`): whether a point lies inside a loop, a yes Positive, answered by the first containment ray that does not graze; an escalation under it carries the first undecided ray's margin | — | OK |
| profile validate.rs (`judge_pair`) | profile::Gate::SegmentsMeet / profile::Gate::SegmentsMeetHow | the reader door's question (`geom_core::k_stats::ask`): whether two segments meet anywhere but at a corner they share, Negative nowhere, Positive at a point, Zero along a length; and beside a point how, Positive crossing, Zero tangent, Negative at an end; no margin, the readings' own rows are the attempt's, and an escalation carries the margin of the reading that refused | — | OK |
| topo validate.rs (`whether_loops_meet`) | topo::AtRestRead::LoopsMeet | the reader door's question (`geom_core::k_stats::ask_of_several`): whether two loops of a face, or one loop with itself, meet, Negative nowhere that an arm reads (check 9's banner lists what none does), Positive somewhere; no margin, the arms' own rows are the attempt's, and an escalation carries the margin of the reading that refused | — | OK |
| profile seg.rs (`segment_clear_of_circle`) | profile::Gate::CircleFootPastSegment | `min(t, L − t)` at the foot of a circle's centre on a segment's line, with the rounding of making it added; a pair's screen (`Screen`): definite Negative, with both ends clear, is no contact, and anything else is read on | m | OK |
| profile seg.rs (`end_clear_of_circle`) | profile::Gate::CircleEndClear | `‖q − c‖ − r` at a segment's end, moved toward zero by its rounding, the end's own carrier's included; a pair's screen, as above | m | OK |
| profile seg.rs (`span_excludes`) | profile::Gate::CircleExtremePastArc | `‖a − apex‖ − ‖q − apex‖`, the chordal defect of the point of an arc's circle nearest or farthest from another carrier, with its rounding added, the arc's own over `cos(Δθ/4)`; a pair's screen, as above | m | OK |
| geom-brep props/curved.rs (`pole_side`) | SphereFaceRead::PoleSide | the reader door's question (`geom_core::k_stats::asked`): where a pole stands to a spherical loop, Positive on its right, Negative on its left, Zero on it, read off the loop's arcs and their winding together; no margin, the readings' own rows are the attempt's | — | OK |
| geom-brep props/curved.rs (`sphere_region_material_sign`) and chart_singularity.rs (`Sides::holds`) | SphereFaceRead::PoleHeld / ChartSingularityRead::InFace | the reader door's questions (`geom_core::ladder::climb_any`, `climb_every`), Positive yes and Negative no: whether some arc of a seam region's members holds a pole, and whether a singular point is on the face's side of every loop; no margin, the readings' own rows are the attempt's | — | OK |
| boolean/insert.rs (`blocked`), boolean/slit.rs (`pieces_hold`), boolean/ops/interior_cuts.rs (`read_loop_tube`), boolean/face_reading.rs (`first_held`), boolean/reduce.rs (`wall_crossing`) and boolean/sectors.rs (`ends_apart`) | InsertRead::CutHeld / SlitRead::EdgeInFace / InteriorCutRead::LoopCrosses / FaceReadingRead::WindowHeld / SectorPairRead::EndsApart | the reader door's questions (`geom_core::ladder::climb_any`, `geom_core::k_stats::asked`): whether some run at a shared corner holds another pair's cut, some piece of an edge is in a face, a loop crosses a meridian, a face may hold some crossing of an edge with its surface, and some end of two edges that share a run is apart; no margin, the readings' own rows are the attempt's | — | OK |
| census.rs (`line_holds_another_edge`, `wedges_overlap`, `shared_edge_run`, `planar_interiors_meet`, `arc_interiors_meet`, `face_interiors_meet`, `shared_interior_witness`, `rest_place`, `probe_vertices`) | CensusRead::LineHeld / CensusRead::WedgesOverlap / CensusRead::RunShared / CensusRead::PlanarShared / CensusRead::PiecesShared / CensusRead::FacesShared / CensusRead::PlaceMeets / CensusRead::PlaceRests / CensusRead::VertexInside / CensusRead::VertexOutside | the reader door's questions (`geom_core::ladder::climb_any`, `geom_core::k_stats::ask`, `asked_bare`, `read_in_turn_with`), Positive yes and Negative no: whether another line edge overlaps one along its line, two edges' wedges overlap, two boundaries share a run, two flat faces share interior, two faces do by their boundaries' pieces, two faces do by a place found or else by those pieces, a search finds a place two faces' interiors meet at, or rest on each other over an area at, a no of either search being no certificate, and a vertex of one solid is inside another, or else outside it; no margin, the readings' own rows are the attempt's | — | OK |
| shell.rs (`cycles_wrap`, `walls_cross`), ring_path.rs (`pairs_parity`), replace_face.rs (`gaps_apart`, `carried_alike`) and link.rs (`place`) | ShellRead::GroupWraps / ShellRead::MovedWallsCross / RingPathRead::Parity / ReplaceFaceRead::GapPast / ReplaceFaceRead::CarriedAlike / LinkRead::InSector | the reader door's questions (`geom_core::k_stats::ask`, `geom_core::ladder::climb_any_found`): whether a group of faces wraps its chart's period, two moved walls cross, some gap of several is past ε, and an edge has one image under both its sides' moves, Positive yes and Negative no; a path's crossings of a loop, Positive odd, Negative even and Zero where the path says nothing; and a direction against a sector, Positive inside, Negative outside and Zero on a bound; no margin, the readings' own rows are the attempt's | — | OK |
| stands.rs (`insides_at`), splitting/finish.rs (`shell_side`), chord_join.rs (`ring_side`) and boolean/fate.rs (`rehome`) | StandsRead::OnShell / StandsRead::InsideShell / SplitFinishRead::ShellSide / ChordJoinRead::RingSide / FateRead::RingSide | the reader door's questions (`geom_core::k_stats::ask`, `asked_bare`): whether a shell's witness lies on any other shell, and where it lies on none, whether it is inside each, Positive yes and Negative no; which side of the splitting plane a shell that no section touches lies on, Positive above, Negative below and Zero in it; and which side of a run, or of a cut, a ring that it does not cross lies on, Positive inside, Negative outside and Zero on it or unplaced; no margin, the readings' own rows are the attempt's | — | OK |
| boolean/overlap.rs (`any_corner_meets`) | OverlapRead::CornerMeets | the reader door's question (`geom_core::ladder::climb_any`): whether any corner of the other face meets a piece of an edge; no margin, the readings' own rows are the attempt's | — | OK |
| boolean/overlap.rs (`any_says_they_meet`) | OverlapRead::PartsMeet | the reader door's question (`geom_core::ladder::climb_any`): whether any stretch of one part's outline meets one of the other's, or lies inside the other; no margin, the readings' own rows are the attempt's | — | OK |
| boolean/overlap/pieces.rs (`Way::between`) | OverlapRead::WayBetween | `\|q − p\|`, the length of the straight way between two points of a held part's outline (m) | length | OK |
| boolean/sectors.rs (`rays_within`) | WithinSectorRead::RayWithin | the reader door's question (`geom_core::ladder::climb_every`): whether a ray lies within every corner it is read against; no margin, the readings' own rows are the attempt's | — | OK |
| boolean/vtxfac.rs (`partner_side`) | PartnerSideRead::Side / PartnerSideRead::Along / PartnerSideRead::AlongHow | the reader door's question (`geom_core::k_stats::asked`), its answer stating all three: which side of a pierced face a paired vertex's link lies on, Positive outside, Negative inside, Zero neither; whether it runs along the face, Negative nowhere, Zero at a bound, Positive so that its side is not read; and how, Positive a curved face, Negative a face on the face, Zero otherwise; no margin, the readings' own rows are the attempt's | — | OK |
| k_stats.rs (`unanswered`) | geom_core::DoorRead::Unanswered | the reader door's own word that a question ended without an answer and on no margin (a limit, a walk that cannot run), Zero; no margin. A refusal that a site says every member of the box shares (`AttemptEnd::Decided`) leaves no word | — | OK |
| boolean/reduce.rs (`piece_held`) | PieceHeldRead::Held | the reader door's question (`geom_core::k_stats::read_in_turn`): whether a face holds a piece of an edge lying in it, answered by a corner the piece leaves or by its midpoint; no margin, the readings' own rows are the attempt's | — | OK |
| chart_region.rs | chart_region_arm_inf | a chart lever arm — metres per chart unit, gated as a length (the collapsed-arm idiom, `pcurve_interval_meter`'s shape) | m | OK. The arm is a certified LOWER stretch bound (`certified_arms`), which is the side a positive-extent claim needs: an over-stated arm would inflate the metred region and certify a sliver, so the sup bounds (`geom_brep::chart_stretch_sup`) are deliberately not reachable from this lane. Definite-positive walks on; a collapsed arm is `ArmUnbounded`; an in-band arm escalates |
| chart_region.rs (M9-2, `seam_span_over`) | chart_region_seam_span | the pair's hull in each channel the chart closes in, against one period through the turn rule (`Period::turn`'s row), at the channel's greatest arm over the pair's window; `Over` refuses (the margin is the headroom, the negation of the excess it was) | m | OK (new in M9-2) |
| chart_region.rs (`wrap_band`, `cyl_wrap_whole`) | chart_region_cyl_wrap_forward / chart_region_cyl_wrap | the rectangle's azimuth span from its least to its greatest corner (ordered by the exact reads) at `r`, through `Extent::forward` (a span not forward is no band); then that span against one turn through the turn rule (`Period::turn`'s row) at `Exact(r)`; `Whole` is a full wrap (the margin is the headroom, the negation of the excess it was) | m | OK |
| cell_region.rs (CHART) | cell_region_vertex_gap | the distance from a ball's centre to one vertex of the face, less the ball's radius: the ball about the cell's centre station that holds the cell's patch enclosure, or the one about a piece's middle that holds the set of the carrier read about the piece (`cell_region::NearPiece::ball`) | m | OK (new in CHART). Only a definite `Positive` clears; `Zero`, in-band and poison keep the cell |
| cell_region.rs (CHART) | cell_region_segment_gap | the distance from the ball's centre to a line edge's closed segment (`geom::Line::foot_within` on the edge's span), less the ball's radius, either ball of `cell_region_vertex_gap` | m | OK (new in CHART). Only a definite `Positive` clears; `Zero`, in-band and poison keep the cell |
| cell_region.rs (CHART) | cell_region_conic_gap | a lower bound on the distance from the ball's centre to a circular or elliptic edge: its middle point's distance less the most the arc lies from there (`containment::conic_floor`), then its cover's nearest distance (the conic's annulus over the arc's sector), then on an elliptic edge each piece of its arc, the piece's middle point's distance less its reach (`splitting::containment::ArcPieces`), each asked under this name, any clearing, less the ball's radius, either ball of `cell_region_vertex_gap` | m | OK (new in CHART). Only a definite `Positive` clears; `Zero`, in-band and poison keep the cell |
| cell_region.rs (CHART) | cell_region_ball_gap | the distance from the ball's centre to the ball a spiric or spline edge's arc lies in (its cover over the span, `geom::Curve3::cover_over`, nearest distance), then each piece of its arc, the piece's middle point's distance less its reach (`splitting::containment::ArcPieces`), each asked under this name, any clearing, less the ball's radius, either ball of `cell_region_vertex_gap` | m | OK (new in CHART). Only a definite `Positive` clears; `Zero`, in-band and poison keep the cell |
| cell_region.rs (CHART) | cell_region_singular_gap | the distance from the station to the carrier's singular set: a cone's apex, a torus's axis, less the radius of the ball about the cell's centre station that holds the cell's patch enclosure | m | OK (new in CHART). Only a definite `Positive` clears; `Zero`, in-band and poison keep the cell. A cone's cell that this keeps is asked again by the certified low end of the same number, on no row, and may then be read `Outside` alone (`off_the_apex`) |
| cell_region.rs (EMBED) | cell_region_near_gap | a lower bound on the distance from a piece (an edge's carrier over a span, or a point) to one stop of the face's trim, the low end of a near run between them (`geom_brep::NearRun`), or the run's high end, the distance between a point of each, asked to end it, less the reach of the set of the carrier read about the piece (`cell_region::Near`'s `within`, or the station's distance from the piece where that is farther), or less the bow of a path of the face's chart from its chord, the piece (`cell_region::FacePath`) | m | OK (new in EMBED). Asked only of a stop that carries no certified error; only a definite `Positive` clears, and `Zero`, in-band and poison leave the set undecided |
| cell_region.rs (EMBED) | cell_region_apex_plane_gap | a lower bound on the distance from a piece (an edge's carrier over a span, or a point) to the plane through a cone's apex square to its axis (`clearance::piece_off_plane`), less the reach of the set of the carrier read about the piece | m | OK (new in EMBED). Only a definite `Positive` clears; `Zero`, in-band and poison leave the set undecided |
| injective.rs (SELFX, `is_zero`, read by `sign_on`) | self_intersection_on_shared | a presented side's (or corner's) separator value, a signed distance (below): for a linear separator on a spline chart (ZEROSIDE, `on_side`), the hull of its values at the side's restricted control points (`NurbsSurface::rect_net`), and elsewhere, or where a restricted weight is not certified positive, its centred form over the side; on a curved side (CURVEDEP), a bound of it along the curve: the linear separator's value in `{1, cos t, sin t}` coefficients, or a quadric carrier's squared form `Q = ψ·D` over a lower bound of `D` (`r`, or `ν·h·sin α` on a cone), either of the two met with `ψ`'s mean value form over the cell (`Trig::psi`), and along a section ellipse's image on its cone read so on that ellipse, with the image's bounded miss of it added (`FocalTrig`); the graph separator's Lipschitz bound times the side's distance from the edge's carrier plus its overhang past the graph's piece; on a spiric's wall image (SPIRIC), the linear separator's value along the torus's image of the chart curve in `{1, f(t), cos t, sin t}` coefficients, the torus's drift from the carrier's radii carried as a closed-form term over `ρ = R + r·cos t` | m | OK (new in SELFX). Only a definite `Zero` reads the side as lying on the separator; anything else fails the arm |
| injective.rs (SELFX, `sign_on`; `lens_parts`) | self_intersection_departure | the height of a horn's far end over its straight side, from its tied end, toward the face (`lens_parts`: `n̂·(F − W)`, `W` on the side within ε, so what is past the band is the height over `W`, and the gap to the side may be ε less); and, where no side of a face is shared: the separator over it, a signed distance in metres (`n̂·(p − q)` with `n̂` a unit normal; a cylinder's `ρ − r`; a sphere's `\|p − c\| − r`; a cone's `ρ·cos α − h·sin α`; the graph arm's `h − γ̃(s)`). A face leaving across a shared side is read by its side alone (`self_intersection_departure_side`), at a tied vertex too (`tied_parted`): no sine is levered at a tie's arm | m | OK. A face's distance certifies by a definite sign; `Zero`, in-band and poison fail the arm and the pair splits. A horn's height clears by a definite `Positive` alone; anything else leaves the horn unread and says nothing of a crossing. No length gates a cell's certificate (`crates/topo/README.md`, "The embedding question") |
| injective.rs (CURVEDEP, `present_curved`; `column_advance`) | self_intersection_column | a curved edge's chart curve's rate along the column axis over one piece of its parameters, or a straight other edge's chart step along it (`line_onward`), read for its sign alone | sign (`Margin::sign_of` under `Band::enclosure_sign`) | OK. A sign that is not a side: one strict sign over every piece of the run reads the curve as a graph over that axis; anything else leaves the cell unpresented and the pair splits |
| injective.rs (CORNER, `leaves_graph`, `leaves_curve`, `leaves_line`, `rise_from_vertex`) | self_intersection_corner_departs | a corner's other edge leaving the edge read through the vertex, toward that edge's face side: off a curve read as a graph, the rate of the edge's height over the graph along it, `(d_b·τ_a − d_a·τ_b)·sign τ_a`; off a coordinate line, the other curve's rate on the held axis over one of its pieces; for a plane corner's wedge, the other curve's rate along the line away from the vertex over one of its pieces; read for its sign alone | sign (`Margin::sign_of` under `Band::enclosure_sign`) | OK. A side: the edge touches the line or graph at the vertex alone and is read at order one; the vertex's gap is conceded within ε at `self_intersection_corner_vertex`. Only a definite `Positive` reads the corner convex; a definite `Negative` at the vertex is a reflex corner (`Structural`); anything else leaves the cell unpresented and the pair splits |
| injective.rs (CORNER, `on_vertex`, `chord_on`, through `one_vertex`) | self_intersection_corner_vertex | an upper bound on the metres between two points read at one vertex. `on_vertex`: the image's travel along the chart segment `Δ` between a corner's other edge's end and the read edge's point, `‖Φ_u·Δu + Φ_v·Δv‖` with the partials enclosed over the rectangle (`rect_jet`), `√(ΔᵀGΔ)` for the first fundamental form `G` and its upper end decided (exact on a plane's chart; on a curved chart the partials' box over-reads their length and the bound tends to the true length as the rectangle narrows). `chord_on`: the distance between two vertices' stored points, `‖p_F − p_V‖`, and each end of the line edge `W` off `E`'s line, a frame coordinate in metres | m | OK (new in CORNER). Only a definite `Zero` reads the two as one point — the presentation's vertex ε concession, stated at the site and listed in `injective.rs`'s module docs; anything else leaves the cell unpresented and the pair splits. Where the other edge's end lies past the rectangle's side the rectangle's partials are carried over the gap, which nothing bounds on a spline net creased there (`work/embed/a-corners-vertex-gap-past-its-rectangles-side-is-read-with-the-rectangles-partials.md`) |
| injective.rs (CORNER, `depth_within` in `order_two.rs`, read by `bends_onto_face`) | self_intersection_corner_depth | the depth a corner's other edge, tangent to the separator at the vertex, could stand on the side its bend turns away from beside the vertex, `r²/(2b)` in the units of its height `η` (`r` its rate at the vertex, `b` the least of its bend), times `metres_per_unit`, an upper bound on the chart's speed along `η` over the reach | m | OK. Only a definite `Zero` reads the edge on its bend's side — an ε concession beside the vertex's, listed in `injective.rs`'s module docs |
| injective.rs (CORNER, `bends_onto_face`) | self_intersection_corner_bend | the second derivative of a corner's other edge's height off the separator over the piece at the vertex, oriented so the face's side is positive; read for its sign alone | sign (`enclosure_sign_as`) | OK. Only a definite `Positive` reads the bend onto the face's side |
| injective.rs (CORNER, `straight_angle`; `present_line_corner`'s `line_away`) | self_intersection_corner_straight | an edge's advance from a corner's vertex along the axis the read edge runs on: the other edge's, whether it leaves along the read edge's continuation, and the read line's own; read for its sign alone | sign (`enclosure_sign_as`) | OK |
| injective.rs (SELFX, `graph_slope`: `graphs_of`'s `graph_pieces`, `graph_run`; `Psi::corner_value`) | self_intersection_graph | `t̂·C′` over the graph's edge's piece, and over a run's other edge's reach from the vertex turned by the way its parameter runs from it: the rate the edge advances along the projection's first axis, read for its sign alone; and, at a run's junction, `t̂·(p − q)` turned onto the run, for a corner `p` against each of the junction's two roots `q`: which side of both the corner lies on | sign (`Margin::sign_of` under `Band::enclosure_sign`) | OK. A premise of the graph's construction from the stored carrier: a strict sign makes the edge monotone over the axis, so the graph is a function. No band is held against it: the advance's magnitude enters each edge's slope `m·C′ / t̂·C′` (the own edge's and the run's other edge's), hulled into the separator's gradient, which divides the departure's rate and weights its banded sum (`graph_slope`'s docs). Where `m·C′` is zero the slope does not carry the magnitude, and needs not: `ψ` is then `m·p`, independent of the graph. A length held at the band (its earlier reading) was undecided over a piece shorter than the band, or a reach that is the vertex alone, at every depth. The junction's side is a choice between readings, each sound on its side (the corner read off that side's root): an enclosure that holds zero, or does not certify, reads both, by their hull |
| injective.rs (`one_sphere_meets_on_shared`; `pole_band` and `meets_on_shared`) | self_intersection_chart_concession | an angle of a sphere's chart levered at the sphere's radius, for two quantities. At a pole, how far from it the reading of the two faces stops: twice a boundary box's angle where `pole_band` ends the band at it, and in `meets_on_shared` the band's end's angle plus the farthest shared joint's. Beside a shared meridian, the width in `u` of the cluster its rows merge into, on the equator, where a longitude is longest | m | OK. Only a definite `Zero` concedes; anything else ends no band there and grants no cluster, so the pair is declined |
| injective.rs (SELFX, `present_plane`) | self_intersection_span | how far inside a line edge's two ends the cell's extent stays: the fraction's distance from the ends (dimensionless) times the edge's length | m | OK (new in SELFX). Only a definite `Positive` presents the rectangle |
| injective.rs (SELFX, `present_plane`, `present_vertex_corner`; CORNER, `curves_lean`'s readers `corner_lean`, `alone_run`, `curves_corner_in` and `present_curves_corner`, `join_smooth`, `chord_on`, `straight_through`) | self_intersection_corner | a plane corner's sides, read for their signs alone: an edge's far end off the other edge's line, `n·w/\|n\|`; the ray into the face off each edge's line; a line-and-curve corner's second axis off the line; at a lens (`chord_on`), the far end of `W` and the other end of `E` either side of `V` along the line, a product of their two frame coordinates. And, at the band in metres, the distances of pieces clear of a separator: the base's points off a cap's line (`capped`), a strip middle's cap height over its base; and `pieces`' `in_quadrant`. Two curves' lean at a vertex (`curves_lean`): the sine between their tangents in the surface's metric times the shorter of their chords, read for its sign at the band. A closed edge's join (`join_smooth`): the sine between its end tangents times the chord to its half point, a `Zero` reading it G1. Two plane lines' turn (`straight_through`): `\|d_l × d_m\|` of their unit directions | sign (`Margin::sign_of` under `Band::enclosure_sign`); m for the distances, `in_quadrant`, the lean and the join; 1 for the turn | OK (new in SELFX), but the turn: it is a sine, decided at the band with no lever (FINDING, `work/embed/straight-through-decides-two-lines-turn-a-sine-at-the-linear-band-with-no-lever.md`). A side reads the corner convex, or the ray strictly inside it, only where definite `Positive`; a distance only where past the band; a lean within the band admits a run |
| injective.rs (`departing`, `turn_read`, `opening`, `lens_parts`, `present_vertex_corner`) | self_intersection_departure_side | one face's sine off the separator (as `self_intersection_departure` reads it), a carrier's gradient against its face's outward normal, or a tie's parting against the face's side of its straight edge (a lens's or a horn's end); at a tied vertex whose two faces stand on one side of the tie's plane (`opening`), the second face's lean along the tie's parting less the first's, each the cosine of its leaving direction square to the tie's ray against the parting, less each face's `\|f·r̂\|/\|f\|·max\|g′\|/σ` (dimensionless): each read for its sign alone, no rate multiplied by a length | sign (`Margin::sign_of` under `Band::enclosure_sign`) | OK. The side a face leaves the separator to, which is all a certified pair of cells proves (`crates/topo/README.md`, "The embedding question": no length gates that proof); whether a face stands within the band of the other is the two asks' (`clearance::part_distance`). An enclosure that holds zero has no side and the arm fails |
| injective.rs (SELFX, `nappe`) | self_intersection_nappe | a vertex's signed height along the cone's axis from its apex | m | OK (new in SELFX's fix pass, split off `self_intersection_apex`, which decided this and the distance under one name). Every decided sign must agree, and one must be decided; the sign is the face's nappe |
| injective.rs (SELFX, `cusp`) | self_intersection_cusp | on a pair tier 3 classed nothing on: each component of `n̂_x + n̂_y`, one face's unit outward normal and the other's, at the middle point of the side or curve each presents on the shared edge (an enclosure of that point's, a rounding wide: over the whole side a spline chart's jet wraps the normal to every direction), read for its sign alone | sign (`Margin::sign_of` under `Band::enclosure_sign`) | OK. An enclosure whose every component holds zero is "the two faces' normals may be opposed at a point of the shared edge": the pair splits to `CUSP_DEPTH` and then refuses naming the second-order arm; it never certifies. No reach and no band: a sign of an enclosure has no unit |
| injective.rs (`one_pencil`: LENS, `pencil`; `arc_pencil`) | self_intersection_pencil | at a lens's node: the residual `R = Q_sep − λ·Q_other − μ·P_e·P_f` of one quadric carrier against the other's and the product of the two arcs' planes, a quadratic in space about the node enclosed over each one-arc presentation's image, over the separating carrier's radius `r` (no less than that carrier in metres, `Q = ψ·(ρ + r)`) | m | OK (new in LENS). The residual must read a definite `Zero` (the carriers one pencil within the band): it is the zeroth-order distance that holds the crossing beside the node within ε, so no depth is read there; anything else refuses `SecondOrder` at the node. The relative curvature along the arcs' bisector `t`, `κ = 2·\|μ\|·\|n_e·t\|·\|n_f·t\| / 3r` from below, is decided one sign at `self_intersection_second_order` (`curves_off`); its lower bound sets only the ball `√(2·band/κ)` that routes an unparted cell to refuse at once or to split. At a node of one shared arc (`arc_pencil`) the second plane is no edge's: `P_2 = m·(p − c)` through the node, `m` the quotient of `Q_sep − λ·Q_other` by `P_e` (dimensionless; `μ` is 1 there), so `R` keeps its dimension; a residual that is no `Zero` splits while the cell reaches past the ball `√(2ε/κ)` and refuses inside it; the tie's parting along the walls' normal is `tied_vertex_normal`'s |
| tied_vertex.rs (`parting_along`; decided by injective.rs, `arc_pencil`) | tied_vertex_normal | a kept tie's whole parting, the second side's curvature vector less the first's (1/m), along the unit common normal of the two walls at the vertex: their relative curvature along the tied ray, as its sagitta at the tie's own arm, `κ_n·s²/2` through `Margin::sagitta` | m | OK (new in PR 9903). It must read definite, on the side the pencil proves; anything else refuses `SecondOrder` at the node. A stopgap for tier 3's own fact of the two faces (`work/embedcorner/tier-3-keeps-no-tie-at-a-lens-node.md`) |
| tied_vertex.rs (`CornerFace::side_of`) | tied_vertex_into_corner_rise | the sine of a side's unit tangent off a face's outward unit normal at a vertex, levered at the side's edge extent from below | m | OK (new in line-arc-tangent). Only a definite `Zero` reads the side as leaving in the face's tangent plane; anything else is no edge into the corner, and keeps no fact |
| tied_vertex.rs (`bend_off`) | tied_vertex_into_corner_bend, tied_vertex_into_corner_bend_straddle | the side's curvature vector along the face's outward unit normal less the face's normal section along the side's ray (1/m), as its sagitta `k·s²/2` through `Margin::sagitta` at the shortest of the side's and the corner's two sides' extents from below and their reaches from above, one sign at both | m | OK (new in line-arc-tangent). The decided sign is the side tier 3 keeps (`IntoCorner`); a `Zero` at both reads the edge as lying along the face, keeping no fact and refusing nothing; in band, or the two apart, refuses `InBand` |
| tied_vertex.rs (`crossed_by`) | tied_vertex_into_corner_off | a face of the edge: its outward unit normal across the unit direction its loop runs the edge, along the corner face's outward unit normal, levered at the edge's extent from below | m | OK (new in line-arc-tangent). A definite sign against the kept side is a crossing, a finding; `Zero` or in band crosses nothing |
| tied_vertex.rs (`CornerFace::side_of`, through `validate::wedge_holds_named` under `rows::INTO_CORNER`) | tied_vertex_into_corner_after_leaving, tied_vertex_into_corner_before_arriving, tied_vertex_into_corner_turn, tied_vertex_into_corner_straight, tied_vertex_into_corner_straddle, tied_vertex_into_corner_wedge_bend, tied_vertex_into_corner_wedge_bend_straddle | as the pinch corner's wedge reading, about the corner face's outward normal: each sine between two unit sides, levered at a side's reach | m | OK (new in line-arc-tangent). Only `Ok(true)` reads the side inside the corner; anything else keeps no fact. The bend rows are not reached: no tied pair is handed in |
| injective.rs (`curves_off`, `contact_depth`, `tied_parted`, `tangent_sheets`) | self_intersection_second_order | beside a contact two faces leave along one tangent ray, two readings: the relative curvature across it, read for its sign alone (`Margin::sign_of` under `Band::enclosure_sign`) — across a wedge-0/2π edge `(ψ∘Φ)_ww / (\|∇ψ\|·\|Φ_w\|²)` over the presented rectangle, `ψ` the other face's carrier (1/m); at a vertex shared alone, the two tied sides' heights along the tie's parting as graphs over its ray, their second derivatives' difference, signed toward tier 3's side; and the depth the two could cross beside it, `r²/(2·κ_least)` (`order_two::depth_within`), `r` the first order's rate on the contact — along a wedge-0/2π edge the sine `∇ψ·Φ_w / (\|∇ψ\|·\|Φ_w\|)` enclosed along the zero side by a mean-value form anchored on it, at a tied vertex the two sides' slopes' difference there, at an end's corner point `\|∇ψ·Φ_a\| + \|∇ψ·Φ_b\|` there (`corner_depth`) — and `κ_least` the curvature's least magnitude over the cell | m | OK. Only a definite sign of the curvature and a depth decided `Zero` (within ε, on its own, never summed with the edge's error) certify. Both are read at a point of the contact first, on every chart kind at the point itself (a spline chart's jet over a box a few ulps wide, `Presented::jet_on`): a failure there refuses at once (`EngineRefusal::TangentContact`, its radius the curvature's reciprocal there); elsewhere the cell splits. The depth is blind to the rate's sign (filed). No length of the faces enters. `tangent_sheets` reads the same depth at a tied vertex off the difference of the two faces' leans, a cosine, and a depth decided `Zero` there refuses the pair at once; it certifies nothing |
| injective/quadric.rs (`Quadric::parts`, over `depth` in `order_two.rs`) | self_intersection_end_depth | across a wedge-0/2π edge between two spline faces, or a crease of theirs beside the vertex it closes to a cusp at, how far the two faces' first derivatives off the quadric on the edge could carry them past it, each to its other side, before their bends overtake: the sum over the two faces of `r²/(2m)`, `r` the greatest rate on the edge against the bend and `m` the least bend over the rectangle, both of `ψ` per chart unit across the edge, `ψ` a height in metres | m | OK. Only a definite `Zero` parts the pair, an ε concession listed in `quadric.rs`'s module docs: one for the pair, not one for each face |
| injective.rs (SELFX, `monotone`) | self_intersection_monotone | the least eigenvalue of the symmetric part of `L·J`, `L` the orthogonal polar factor of the centre Jacobian and `J`'s columns taken over the rectangle mapped to the unit square, read for its sign alone | sign (`Margin::sign_of` under `Band::enclosure_sign`) | OK. A sign that is not a side: only a definite `Positive` certifies the strongly monotone projection |
| injective.rs (`parted_at_collapse`) | self_intersection_collapse_side | at a spline face's collapsed side, each of two cells' blow-up `D` (the hull of `S_t` over the cell grown to the side, `S − x = t·D`) against a plane through the side's point, `D·n`: the order-one rate at which the cell leaves the plane from the vertex | sign (`Margin::sign_of` under `Band::enclosure_sign`) | OK. A sign that is not a distance: `(S − x)·n = t·(D·n)` with `t ≥ 0`, so the two definite signs part the cells but at the side, whose image is the one point `x`; the vertex is on the plane within its offset, decided at the band by `chart_singularity_at_vertex` |
| injective.rs (`monotone_blown`) | self_intersection_collapse_monotone | at a spline face's collapsed side, the turn: the determinant of the hulls of `S_t` and `S_tr` over the cell grown to the side, projected on a plane `(c, e)`, `(S_t·c)(S_tr·e) − (S_t·e)(S_tr·c)` | sign (`Margin::sign_of` under `Band::enclosure_sign`) | OK. A sign, not a side: for two points of the grown rectangle `S(p) − S(q)` projected is that matrix, at averages in the two hulls, times `(Δt, t·Δr)`, so a definite `Positive` makes the face one-to-one off the side, across knots too |
| census.rs (M9-2 PR-2 fix pass) | census_backstop_gap | per-axis gap between two faces' SOUND reach boxes (plane hull ⊕ boundary-arc radius; cylinder axial span ⊕ radius; sphere ball — coordinate differences and radii, metres), less both faces' own error where it is derived; only a DEFINITE positive clears the pair | m | OK (new in the union fix; boxes tightened to the face_box construction in the delta) |
| census/depth_gap.rs (RESTREAD) | census_backstop_depth_gap | one face's least depth (distance from an axis line, a centre or a circle) less the other's greatest, less both faces' own error or pads, as the reader allows: closed-form norms and radii of the faces' covering rings and segments (metres); only a DEFINITE positive clears the pair | m | OK (new) |
| cover.rs `face_nearest` (RESTREAD) | cover_face_nearest_foot | the depth's least point on a planar face's plane (an axis's pierce, a centre's foot) against the plane, `(q − o)·n̂`, the point placement's on-plane read before it places the point; only a placement `Out` gives the face a least depth | m | OK (new) |
| census/depth_gap.rs (RESTREAD) | census_backstop_depth_toward | the offset from a depth's axis (its component off the axis) or centre to the other face's nearest boundary segment point, read as a unit direction for arm 1's turned-direction gap; it proposes the direction and decides nothing (the gap along it is `bool_pair_gap`) | m | OK (new) |
| census/depth_gap.rs (RESTREAD) | census_backstop_depth_across | an arc's chord normal (its conic's unit normal crossed with the chord between the arc's ends, in the conic's plane), or an offset between two carriers' axes or centres (an origin off the other's axis, a centre off an axis, two centres' difference), read as a unit direction for arm 1's turned-direction gap; it proposes the direction and decides nothing (the gap along it is `bool_pair_gap`) | m | OK (new) |
| census/one_carrier.rs (`stand`) | `OneCarrierRead::Apart` | the reader door's question (`geom_core::k_stats::read_in_turn`): whether two faces decided on one carrier are apart, Positive apart and Zero meeting, answered by the first of a direction, a vertex of either placed in the other, an edge of each meeting, and the two boundaries that reads it. It carries no margin of its own; an escalation under it carries the first undecided reading's, and no margin where the readings stopped on a limit alone | — | OK |
| census/one_carrier.rs (`stand_along`) | `OneCarrierRead::ApartAlong` | the reader door's question: whether two faces whose carriers touch along a curve are apart, Positive apart and Zero meeting, answered by the first of a point of the curve placed in both faces and a direction that parts them. It carries no margin of its own; an escalation under it is as `Apart`'s | — | OK |
| census/in_plane.rs (RESTREAD) | census_backstop_region_on_plane | a vertex's offset from the other face's plane, `(q − o)·n̂`, the point placement's on-plane read before it places the vertex; only a placement `Out` counts | m | OK (new) |
| census/in_plane.rs (RESTREAD) | census_backstop_region_side | a vertex's signed offset from the other face's plane, `(q − o)·n̂` with `n̂` the face's levered outward normal (`separating::planar_axis`, `bool_pair_normal`); its sign is the side, a Zero the plane, and in band refuses | m | OK (new) |
| census/in_plane.rs (RESTREAD) | census_backstop_region_arc_side | an arc's reach along the other face's normal (the first coordinate of its reach in the aimed frame) less that face's plane level, `o·n̂`; only a definite Positive puts the arc off the plane | m | OK (new) |
| census/in_plane.rs (RESTREAD) | census_backstop_region_slope | the sine of the angle a planar face meets the other's plane at, `‖n̂_A × n̂_B‖` of the two levered outward normals, less ½, times the face's reach diagonal: a pure number metered by the length it is consumed over; only a definite Positive admits the standing reading, whose section bound is `z / sin θ` | m | OK (new) |
| census.rs (M9-2 PR-2 fix pass) | census_backstop_containment | per-axis extent margin between two solids' vertex hulls (coordinate differences — metres); clearance = any definitely negative; anything else sends the pair to the material test, which decides through `point_in_solid`'s own predicates (the invariant the clear rests on is stated at `census.rs` arm 2) | m | OK (new in the union fix) |
| census/curved.rs (FUSE curved join) | pm_census_curved_speed_floor / pm_census_curved_speed_hi | the span's own length metered by the carrier's least speed (`Margin::metered`, `carrier_speed::speed_range`), and its reach by its greatest (`Margin::metered_sup`); a point against the span is `geom_brep::curve_pair::Span::contact`'s rows (`curve_pair_span_*`) | m | OK |
| census/curved.rs (FUSE curved join) | pm_census_ve_curved_clear / pm_census_ve_curved_piece | the foot search's bisection (`geom_core::bisect`): a piece's middle point's distance from a point less the piece's reach (half its span metered by the carrier's greatest speed, `Margin::metered_sup`), and a piece's reach alone, the piece stopped when it decides negative or zero (`stops`); two edges' meetings are `geom_brep::curve_pair::meet`'s rows | m | OK |
| census.rs (FUSE pass 2′) | pm_census_ve_curved_sweep_end | the vertex-on-curved-edge sweep's skip of a pair pass 1 owns: a vertex's distance from each end of the edge (`Margin::norm3`); only a definite Positive or Negative reads on, a Zero or an in-band reading leaves the pair to pass 1. Its walk shares the curved lane's own rows (`pm_census_ve_curved_clear` / `pm_census_ve_curved_piece`, `census::curved::near_pieces`) | m | OK (new) |
| census/curved.rs (FUSE curved join) | pm_census_curved_polish_step | a Gauss–Newton step's length in metres against its `16·slack` bound, decided on the exact-order band (`Band::least`): a heuristic's step kept or dropped, no verdict on geometry; a poison (singular) step escalates and is dropped | m | OK (exact band) |
| census/point.rs (CONTACTHOLD point touch) | pm_census_point_kappa / pm_census_point_gap / pm_census_point_centre / pm_census_point_plane / pm_census_point_radii / pm_census_point_on_plane | a point touch's relative curvature through the sagitta door (`κ_rel` levered by the curved carrier's radius squared, halved); a carrier's nearest distance less the other's reach (`|s| − r·sin θ` for a circle on a plane, `d − r` for a sphere, centre distance less the radii's sum or difference); a foot's or two centres' distance; a centre's signed offset from a plane (`n̂·(c − o)`); two radii's difference; the touch point's offset from a planar face's plane (the containment door's own) | m | OK (new) |
| boolean/edge_join.rs (FUSE curved join) | join_regular_point | a valence-2 vertex's distance from its chart's singular set: a cone's apex, a sphere's or torus's axis | m | OK (new) |
| link.rs (RESTREAD link; the boolean's gathered cone, ONEREAD) | link_plane (was `census_touch_plane`) | `n·(q − p)`: a point's signed distance from the plane of a link's face through the touch point `p` (`n` the face's unit outward normal) — a piece's end, a probe inside a piece, `Link::lowest_on`'s candidate against a nearest face's plane (which side its offset is read on), or a parity arc's end against a face of the other link, or a flanker's bound against the other solid's line cone at an edge-edge site (`recl::resolve_edge_edge`); and for `Link::offset`, a point on a sector within the band, and a ray one sector shares with another; and for a ruled face's chord (`FaceSector::chord`), the face's tangent point and its arc's real point at the lever against the plane of the face its edge lies in, the edge's ends against the face's tangent plane, and the edge's other sheets' directions against the chord's lens (`chords_clear`); and at a cone's apex (`rest::at_apex`), the axis point of the circle the nappe's rulings meet at the arm, its spread off the plane `ρ·|m × a|` charged, and the two rulings farthest off the plane either way; and each lobe's ruling at the same arm (`whole_nappes`) against the plane through `p` square to its nappe's axis, read in metres at the arm as the other readings are: decidedly ahead is on the nappe, decidedly behind is no nappe, in band refuses; and for two nappes at one apex (`rest::rulings_against`), one's near and far rulings at the arm, turned about the other's axis into the meridian plane of its ruling, against that cone's tangent plane along the ruling (`l·sin(α − ψ)`, a point's distance from a plane), and the far one against the plane through `p` square to that axis, each on the run band — through `link::metric::Distance`, `Margin::of`. Read at the pieces' own real points for a rest, and again inside the ball both links fill for a crossing; a definite sign is taken over the links' tie (`metric::sign_over`: the distance moved by the slack toward zero must read the same) | m | OK (new; replaces `census_touch_side`) |
| link.rs (RESTREAD link; the boolean's gathered cone, ONEREAD) | link_wedge (was `census_touch_wedge`) | `(m × û)·(x − p)`: a point's signed distance from the plane through a ray from `p` (a sector's ray, or a face vertex's while the face's piece is built), normal to its face (`û` unit along the ray, `m` the face's normal) — which side of the ray, in the face's plane: a wedge's membership, a cut's place among others, a vertex's turn about `p`, a tangent corner's turn from its first departure to its last (`corner_fan`: under half a turn, past it, or on its line, which `link_ahead` then reads as half a turn or a cusp), and, for `Link::offset`, which side of a wedge's ray its point stands on, read at the point's own distance rather than drawn in, so that a reading in band puts the point within the band of the ray's line (both branches then taken); and a ruled face's edge end against the plane through `p` holding the carrier's ruling, square to its tangent plane (`FaceSector::chord`, on the run band). The point is drawn in to the ray's own point first, so the ray is never read past what fixes it; decided over the links' tie (`metric::sign_over`) | m | OK (new; takes in `census_touch_piece_side`) |
| link.rs (RESTREAD link; the boolean's gathered cone, ONEREAD) | link_ahead / link_arc (were `census_touch_ahead` / `census_touch_arc`) | a point on a ray's line read along the ray (`û·(x − p)`), ahead of `p` or behind, drawn in to the ray's point first — a sector bound, a face's reference ray or a piece's probe ray; a parity arc's two ends at one distance, the segment's clearance of `p` (`link::metric::Distance::clearance`, the distance to its nearest point; re-posed 2026-11-10 from both ends read along their bisector, which vanished for nearly opposite ends), the arc clear of `p` and so under half a turn — through `link::metric::Distance`, `Margin::of`. An arc any reading of which is not decided is passed over for another reference | m | OK (new; `census_touch_ahead` takes in `census_touch_piece_turn` and `census_touch_piece_front`) |
| link.rs (the gathered cone, ONEREAD) | link_arc_reach | a parity arc whose reference stands at its own reach, farther than `q`, read where no reference reads at `q`'s distance (`link::ArcReach::Out`): the segment `q`–`w`'s clearance of `p` (`link::metric::Distance::clearance`), the arc clear of the apex over the band and the distance between the points its two ends leave — through `link::metric::Distance`, `Margin::of` | m | OK (new) |
| link.rs (CONTACT-7, `face_piece`) | link_piece_reach / link_piece_meet (were `census_touch_piece_reach` / `census_touch_piece_meet`) | building a face's piece: one crossing point read against another along a unit probe ray, and a meeting point read against an edge's end along the edge's unit direction — through `link::metric::Distance`, `Margin::of`. An undecided choice builds no piece (a refusal, never a rest) | m | OK (new in CONTACT-7) |
| link.rs (CONTACT-7) | link_normal (was `census_touch_normal`) | two coplanar sectors, one of each link, where a piece's probe lies on the other link's face — aligned (both materials behind one plane: a crossing) or opposed — read as one sector's outward unit normal carried the links' reach off the touch point, against the other sector's plane: a point-against-plane `Distance` through the link's door, `±reach` | m | OK (ONEDOOR face pair; was the carriers' normals at the point levered by the folded arm) |
| link.rs (`Link::lowest_on`, `Link::touches`) | link_offset_tie | a point against the piece of a link's boundary it is nearest (a plane's foot, a ray's foot), along the unit line from the foot to it — whether a point stands within the band of a closed ray (`touches`), and whether a segment's line meets a piece — and two points of a segment against each other along it: whether two pieces meet the line at one point, where their tie is that point, and whether two roots of a tie are one double root, taken in closed form; for `lowest_on`'s derivative at a candidate, a piece's carrier's foot against the sphere of the candidate's distance (`Distance::at` on `Round::sphere`: whether the piece is nearest it) and the segment's run along the unit line from a piece's foot to the candidate, or along a plane's normal (`Distance::of`: which way the piece's offset runs, a kink where two run decidedly opposite ways, a piece alone where the band does not sign it); and two lobes' rulings of a cone's apex, whether they stand apart (`rest::at_apex`); and the spread `ρ·|m × a|` of a nappe's rulings off a plane, as two points apart, decided before the direction toward the two farthest rulings is normalized from it (`rest::at_apex`'s straddle) — through `link::metric::Distance`, `Margin::of`. For a segment of points an in-band reading joins (the roots it joins lie within the band of a candidate read); for an enclosure only a decided Zero does, since an enclosure read in band stands for points the band does not join | m | OK (new) |
| link.rs (`Link::lowest_on`) | link_offset_ball | a read candidate against the ball a refused candidate's distance from the boundary clears: its side of the plane tangent to the ball at the point toward it (unit normal along the line between them) — inside, the two points share membership, nothing of the boundary lying between — through `link::metric::Distance`, `Margin::of`. Only a decided inside lends a membership; otherwise the segment refuses | m | OK (new) |
| link.rs (`rest::by_round`; `rest::one_material`'s first-order hold) | link_round_offset | a point of a link's boundary, or the lowest point of a segment of it, against a sphere's or a cylinder's carrier: its signed distance from the carrier, positive away from the face's material (`Round::lowest_on`, a norm of metre coordinates less the radius) — through `link::metric::Distance::off`, `Margin::of`. A decided below confirms a crossing; in band refuses. A line edge's ray point lying in a tangent sector of a sphere or cylinder face, read Zero against its carrier, is a ruling the face keeps (`on_carrier`); any other reading leaves the coincidence first order, refused | m | OK (new) |
| link.rs (`FaceSector::tangent`'s whole plane, `in_plane`) | link_tangent_frame | a carrier frame direction's point `apex + e`, moved `±0.6·m` along the sector's unit normal `m`, against the sector's plane through its apex: `m·e ∓ 0.6`, whether the unit `e` is within 0.6 of square to `m` — through `link::metric::Distance`, `Margin::of`. Picks which of the carrier's three orthonormal directions turns the plane's fan (its part in the plane then longer than 0.8); one of the three always lies within `1/√3`, so a reading in band only passes to the next, and none deciding refuses in band | m | OK (new) |
| link.rs (`second_order`: a cusp corner, a thorn, sheets along a tied ray) | link_second_order | one order down along a ray where a tangent link's first order ties: the Taylor term `(κ_c − κ_a)·n·l²/2` of two edges' curvature vectors' difference against a unit direction `n` (a face's outward normal, the direction left of the ray in a face's plane, or a sheet's run along the cut) at the arm `l` — where an edge stands against a face's line or another edge's point in the cut square to the ray, or two circles' arcs along one ray, whose curvature vectors' difference must read Zero both off the sector's plane and square to the ray in it (`second_order::one_circle`) — through `link::metric::Distance::departure` (`Parted`), the first-order residue of the two edges' departures at the same arm, and a sheet's lean along a line it runs on, charged to the slack (`Reading::charged`) | m | OK (new) |
| offset_axial.rs (VERBS-RIMCAP) | offset_axial_cap_pair | sine between the two moved meridian caps' cross-section normals × each of the corner's own edge arc lengths — the length a near-parallel pair's solve error would move the corner by (the `offset_axial_corner` idiom on the derived pair) | m | OK (new in VERBS-RIMCAP) |
| offset_axial.rs (VERBS-RIMCAP) | offset_axial_cap_line | the moved caps' meeting line's own distance from the axis (`ρ_L`, a norm of metre coordinates) — `Zero` routes to the pole arm rather than refusing | m | OK (new in VERBS-RIMCAP) |
| offset_axial.rs (`meeting_lines_hold`) | offset_axial_meeting_line / offset_axial_meeting_line_straddle | sine between two axis-parallel planes' cross-section normals × the scope's reach from the axis point, read at both bounds — the length a near-parallel pair's meeting-line foot would move across the scope; `Zero` reads the pair as meeting in no line inside it | m | OK (new) |
| offset_axial.rs (`meeting_lines_hold`, `region`) | offset_axial_meeting_line_side | the two planes' meeting line's distance from the axis less one of a coaxial wall's boundary radii, `ρ_L − ρ_b` (a cylinder's or sphere's radius; a torus's `R − r` and `R + r`), operand and moved, metres; the count of radii below decides the line's region, and a region that differs between the poses, or a radius in band in either, refuses typed | m | OK (new) |
| offset_axial.rs (`supports_scope`) | offset_axial_meeting_line_support | the scope's support along a third axis-parallel plane's outward normal (an upper bound: its faces' boundaries and their carriers' crests not placed off them, `cover::face_support_along`) less that plane's offset, `h_K(ν̂) − c`, metres; `Zero` or `Negative` proves the plane supports the operand, which a cut by it needs. Unlike its neighbours, an indeterminate here does not escalate: it reads as not proven, and the line is read (its escalation stays on the log only where the stage then refuses or escalates) | m | OK (new) |
| offset_axial.rs (`cut_away`) | offset_axial_meeting_line_cut | the moved meeting line's signed distance past a supporting third plane's moved plane, along its outward unit normal, metres; only `Positive` cuts the line away | m | OK (new) |
| offset_axial.rs (VERBS-RIMCAP) | offset_axial_datum_arm | the old corner's distance from its own profile circle's centre (2-D norm in the meridian half-plane, metres) — the carried-datum direction's lever, dead exactly when no direction exists | m | OK (new in VERBS-RIMCAP) |
| offset_axial.rs (`meet`, `near_tangent`) | `topo::OffsetAxialRead::Tangency` | how far apart two curves stand between their two crossings, at the widest (metres), in the profile half-plane or square to the axis. A steer (F107): not past the band, the corner is carried where the moves agree; the crossing is asked otherwise | m | OK |
| offset_axial.rs (`meet`) | `topo::OffsetAxialRead::CornerCarried` | the difference of the two curves' moves (metres). `Zero` beside a touch, or where the crossing is too flat for the corner's edges, answers the old corner moved with both; a definite side leaves the pair to its crossing. In band it is kept only where the crossing does not place the corner: a crossing that does is decided on its own readings, whatever the moves | m | OK |
| offset_axial.rs (`meet`) | `topo::OffsetAxialRead::Corner` / `CornerStraddle` | the sine that the two moved curves cross at, from the old angle, the curvatures and the moves (no path between) × each of the corner's edges' reach, read at both bounds. `Positive` at every edge places the crossing | m | OK |
| offset_axial.rs (`meet`) | `topo::OffsetAxialRead::SameWay` | the cosine between the two curves' normals at the carried corner × an edge's reach from below: whether two too flat to cross run together or face each other | m | OK |
| offset_axial.rs (`meet`) | `topo::OffsetAxialRead::BranchSide` | how far the old corner stands from the line through the two curves' centres (metres), and for two lines their sine × an edge's reach from below. Its sign is the sense the curves cross in, which the corner keeps; `Zero` is a touch whose moves differ, and refuses as the tie | m | OK |
| offset_axial.rs (SHELL axial-closed) | offset_axial_rim_side | `(a × n)·(q_mid − c)` for the OLD rim's midpoint, the torus axis `a`, the cap normal `n` and the torus centre `c`: a projection of a metre vector — names which of the section's two torus curves is the rim | m | OK (re-spelled in SHELL axial-closed; new in CURVED-SPIRIC) |
| offset_axial.rs (SHELL axial-closed) | offset_axial_rim_sense | the old carrier's plane normal (a circle's `axis`, a spiric's `u_ref`) against the section curve's, a cosine of unit vectors levered at the body's radial extent | m | OK (re-spelled in SHELL axial-closed; new in CURVED-SPIRIC) |
| offset_axial.rs (cone × axis-parallel cap) | offset_axial_generator_side | the old generator's midpoint's distance from the moved pair's second line less its distance from the first | m | OK (new in OFFSET conic arc) |
| offset_axial.rs (cone × axis-parallel cap) | offset_axial_generator_sense | the old line's unit direction against the chosen one's, a cosine levered at the body's radial extent | m | OK (new in OFFSET conic arc) |
| offset_axial.rs (`on_the_old_turn`) | offset_axial_edge_turn | the turn-kept span less the read one, `keep_turn(s_old, t₁ − t₀) − (t₁ − t₀)` (radians, zero or whole turns) levered at the carrier's speed ceiling (`param_speeds`: a circle's radius; a spiric's `r(R − r)/√((R − r)² − d²)`). Routing only: `Zero` keeps the read end | m | OK (new in SHELL axial-closed) |
| offset_derive.rs (`kept_root`, `own_crossing`) | `topo::OffsetDeriveRead::CornerSense` | the sine at which a moved corner's edge crosses the third face, levered at the edge's reach from there: at the old corner, at the root found, and at each other crossing within that reach, one question each. Two that differ look for the crossing of the old corner's sense. The old corner's: a `Zero` keeps the root, as does the band at a point, off the record; over a box an undecided one refuses | m | OK |
| offset_derive.rs (`own_crossing`) | `topo::OffsetDeriveRead::CornerSide` | the third face's residual at the point the root is sought from. Read on a wall that the edge's carrier can cross twice in one sense: with the old corner's sense, its sign says whether the next crossing back or ahead is the corner's; `Zero` has no root | m | OK |
| replace_face.rs (`past_its_reading`) | `topo::ReplaceFaceRead::MovedCornerInRegion` | the radius of the ball a moved edge's section was read across, less a corner's distance from its centre. Routing only: `Zero` or `Negative` reads the section again over a ball that holds the corners | m | OK |
| replace_face.rs (`read_across`) | `topo::ReplaceFaceRead::WholeSectionWidth` | the radius of the ball that holds two moved walls' whole section, less thirty-two times that of the ball about the edge. A steer (F108): `Positive` reads the section near the edge ahead of the whole, and a move that then refuses is made again with the whole first | m | OK |
| replace_face.rs (`on_its_turn`) | `topo::ReplaceFaceRead::MovedArcSide` | on a moved loop of two corners, how nearly the two walls somewhere on one arc face as they did at an old arc's middle, less the same on the rest of the loop (`faces_most`: the lesser of two cosines, the most of it over the arc). Read for a turn's name only: an arc that is not shown the edge's own is left for `corners_in_order` | 1 | OK |
| replace_face.rs (`is_ahead`, for `corners_in_order` at the three offset doors and for `on_its_turn`) | `topo::ReplaceFaceRead::MovedEdgeRun` | a run of parameter along a moved edge's carrier: between its corners, `t₁ − t₀`; on a closed carrier, what that leaves of the turn; and a point's foot from each corner. Metered at the carrier's least speed on a closed form (`carrier_speed::speed_inf`: 1 on a line, a circle's radius, an ellipse's smaller semi-axis, a spiric's tube radius) and levered at a spline's speed where the run starts. `corners_in_order` requires `Positive`, else the corners pass each other (`MovedCornersPass`); `on_its_turn` only places a point before or after another | m | OK; first order on a spline |
| cuts.rs (`along`) | `topo::CutRead::OneLine` | an end's distance from the other cut's line. `Zero` at both ends puts two cuts on one line | m | OK |
| cuts.rs (`read_along`, `stretches`, `order`) | `topo::CutRead::Order` | a run between two points of a line whose direction is a unit vector; in `split_at`, between two parameters of one edge, levered at the edge's speed at its start | m | OK |
| cuts.rs (`comes_onto`) | `topo::CutRead::Enters` | the sine at which a cut crosses an edge of its wall, in the wall's tangent plane there, levered at the wall's radius there. The crossing lane has read the crossing before it is asked | m | OK |
| cuts.rs (`corner_holding`, through `validate::wedge_holds_named`) | `topo::CutRead::{AfterLeaving, BeforeArriving, Turn, Straight, Straddle, Bend, BendStraddle}` | the wedge reader's questions, asked of a cut's direction at a corner of its wall, each at that reader's lever | m | OK |
| replace_face.rs (`is_used_up`) | `topo::ReplaceFaceRead::FaceWidth` | twice the vector area a face's sides go round, over the ring's length. Read under F97, to name a face in a refusal: whatever it cannot decide names no face | m | OK |
| replace_face.rs (`is_used_up`) | `topo::ReplaceFaceRead::MovedFaceWidth` | the moved ring's vector area along the old one's direction, doubled, over the old ring's length; a side's bow off its chord is taken at its old shape and its chord's new length. `Zero` or `Negative` says the face is used up (F97) | m | OK |
| replace_face.rs (`is_used_up`) | `topo::ReplaceFaceRead::MovedSideRun` | a side's moved chord along its old direction. The face is used up where every side reads `Zero` or `Negative` (F97) | m | OK |
| offset_axial.rs (`param_on`) | offset_axial_edge_anchor | the distance from `q` to the new carrier's point a half turn on from the old parameter, less its distance to the old parameter's point — metres. `Negative` starts the read a half turn on, `Zero` or `Positive` at the old parameter; an escalation escalates | m | OK (new in SHELL axial-closed) |
| offset_axial.rs (`param_on`) | offset_axial_edge_carried | the old point's read on the new carrier less its old parameter (radians) levered at the carrier's speed ceiling (`param_speeds`) — an arc in metres at most. Routing only: `Zero` keeps the old parameter verbatim (a carried frame), a definite read is the old point's place in a new frame | m | OK (new in SHELL axial-closed) |
| offset_restate.rs (`reauthor`) | OffsetRestateRead::ReauthorSegmentStart / ReauthorSegmentEnd | a segment's moved end's height off its sketch plane, a rigid placement's inverse applied to a metre point. `Zero` required | m | OK |
| offset_restate.rs (`reauthor`) | OffsetRestateRead::ReauthorArcStart / ReauthorArcEnd | a moved end's distance from the sketch arc's centre less the moved circle's radius. `Zero` required | m | OK |
| offset_restate.rs (`reauthor`) | OffsetRestateRead::ReauthorTravel | an extrusion vector's length. `Zero` refuses: no station along it is read | m | OK |
| offset_restate.rs (`reauthor`) | OffsetRestateRead::ReauthorExtrudeStart / ReauthorExtrudeEnd | a moved end's travel along the unit extrusion direction from its recorded station. Routing only: `Zero` keeps the station, a definite side moves it | m | OK |
| offset_restate.rs (`reauthor`) | OffsetRestateRead::ReauthorExtrudeLine | the distance between the two moved ends across the extrusion direction. `Zero` required | m | OK |
| offset_restate.rs (`reauthor`) | OffsetRestateRead::ReauthorRadius | a recorded revolved point's distance from its axis. `Zero` refuses | m | OK |
| offset_restate.rs (`reauthor`) | OffsetRestateRead::ReauthorStart / ReauthorEnd | a moved end's distance off the half plane it was recorded in, read by turning it back about the axis. Routing only: `Zero` keeps the azimuth, a definite side turns that end to its own | m | OK |
| offset_restate.rs (`reauthor`) | OffsetRestateRead::ReauthorSide | that end's distance from the axis along the recorded radial direction, where it is in the plane. `Positive` required | m | OK |
| offset_restate.rs (`reauthor`) | OffsetRestateRead::ReauthorHeight / ReauthorRing | the difference of the two moved ends' heights along the axis, and of their distances from it. `Zero` required | m | OK |
| offset_restate.rs (`point_on`) | OffsetRestateRead::ReauthorPlane | a moved sketch point's height off its sketch plane. Routing only: `Zero` keeps the placement, a definite side shifts it along its normal | m | OK |
| offset_axial.rs (SHELL-7) | offset_axial_centre | a point's distance from the axis (a norm of metre coordinates) — a surface's centre, origin or apex at classification and a same-surface or two-chart circle's centre at the carrier mint, one helper (`centre_on_axis`) and one name for every site; unlevered, since a length carries its own scale and the extent levers only the sines here | m | OK (one name since SHELL-7; `offset_axial_latitude` and `offset_axial_seam_latitude` folded into it) |
| replace_face.rs (`moved_radius`; the transport arms and `offset_axial`'s seams) | offset_moved_radius | the moved circle's radius as its image stores it — `ρ + d` (cylinder, seams), `ρ·(R+d)/R` (sphere), `ρ + d·cos v` (torus parallel), `r + d` (torus meridian), `\|v'·sin α\|` (cone) — decided on the sum, then minted (`geom_core::Size::new`; past the range, `Unmoved::Beyond`) (metres) | m | OK (new in GERM conic-constructions audit) |
| shell/outline.rs (`Regions::enters`) | ShellRead::OutlineEnters | `(t̂_o × t̂_h)·n̂ · t`: the sine between the opened face's outline and the hollow's where they cross, in their surface, levered at the wall's thickness `t`, the distance between the two outlines, so how far apart they stand a wall away from the crossing. Positive runs the opened face's outline into the hollow's, Negative out of it; Zero is a graze and refuses `OpeningTouched` | m | OK |
| shell/outline.rs (`Regions::lies_in`) | ShellRead::OutlinePlaced | the reader door's question (`geom_core::ladder::climb_any`): whether an outline that crosses none of the other region's lies in that region, answered by the first of its corners that places, Positive in it; no margin, the readings' own rows are the attempt's | — | OK |
| shell/outline.rs (`divide`) | ShellRead::OutlineCutOrder | the parameter gap between two crossings on one edge, metered at the carrier's least speed. Positive and Negative order the cuts along the edge; Zero is two crossings in one place and refuses `OpeningTouched` | m | OK |
| shell.rs (`wall_clearance`) | shell_walls_antiparallel | the drift `\|n̂_a + n̂_b\| · L` less one wall `t`: `\|n̂_a + n̂_b\|` is the chord between one outward normal and the other's reverse (`2·sin(δ/2)` for a tilt `δ` off antiparallel), `L = reach(a) + reach(b) + \|o_b − o_a\|` bounds the distance between two points of the pair (each reach the farthest corner of the face's footprint box, arcs included, from its plane origin), so the product is how far one plane drifts from the other across the pair. Not Positive reads the pair; Positive defers to `shell_walls_antiparallel_cosine`. A read pair's gap is taken short by the drift at `shell_wall_clearance`. `L` passes `gate_measured` (`shell_walls_extent`), so a poisoned footprint escalates | m | FIXED (was `−(n̂_a·n̂_b) − 1` alone, a bare cosine against the metre band: second order in `δ`, so the facing window was `δ ≤ √(2ε)` at every model size and a tilted pair inside it was measured as parallel) |
| shell.rs (`wall_clearance`) | shell_walls_antiparallel_cosine | `−(n̂_a·n̂_b) − 1`, a cosine of unit vectors, unlevered, read only when the drift row is Positive | rad² | OK as a window, not a coincidence decision: it keeps every pair the gate read before the lever, the wider window when `t/L < √(2ε)` (a thin wall on a long part), so the levered row only ever adds pairs. Zero reads the pair, and its gap is still taken short by the drift, so a pair read through this window is not measured as parallel either |
| shell.rs (`footprints_may_overlap`) | shell_footprint_separation | the gap between two grown footprint boxes along one in-plane axis of `a`'s frame (coordinates of metre vectors on unit directions) | m | OK |
| shell.rs (`lies_outside`) | shell_wall_outside | the least `(p − o_a)·n̂_a` over `b`'s boundary, each edge by its cover's range along `n̂_a`: how far outside `a`'s plane the whole of `b` stands. Positive, asked either way round, is two walls with air between them, whose inward moves part them, and skips the pair; `Zero` or `Negative` both ways reads it as material at `shell_wall_clearance`, and a reading in band refuses where neither of the others clears the pair | m | OK |
| shell.rs (`wall_clearance`) | shell_wall_clearance | `\|(o_b − o_a)·n̂_a\| − drift − (d_a + d_b)`: the plane gap at the origins, less the drift above (every point of `b` stands within it of that gap from `a`'s plane), less what the two faces go in by (a wall by `t`, an opened face not at all) | m | OK |
| shell.rs (`moved_walls_cross`) | shell_moved_walls_apart | the gap between two moved planar faces' boxes along one world axis (each box holds the face's boundary vertices and the ball of every edge off a line), metres. Positive on any axis skips the pair; anything else reads it | m | OK |
| shell.rs (`moved_walls_cross`) | shell_moved_walls_transversal | `\|n̂_a × n̂_b\| · L`: the sine between the two moved planes levered at `L`, the two boxes' diagonals plus the distance between their low corners (passed through `gate_measured` as `shell_moved_walls_extent`), so how far the planes diverge across the pair. Positive reads the pair; Zero is a parallel pair, `wall_clearance`'s when it faces and uncrossable when it does not | m | OK |
| shell.rs (`MovedWall::cut`) | shell_moved_wall_side | a boundary vertex's offset from `L`, the line the two moved planes share, along the face's in-plane normal to `L` (a metre vector on a unit direction). Negative is one side; Zero counts with Positive, so each vertex has one side and an edge ending on `L` is counted once. Read twice, Zero counted with Positive and then with Negative, and the two cuts united, so a point on `L` is a contact whichever side the face lies on. An edge that crosses at a vertex read Zero that both walls have crosses at the vertex's own height; at a vertex of one wall alone, at the edge's root. Escalates the pair at a vertex; at a point the arc refinement sampled, an escalation counts with Zero's side, and the pieces either side of the point reach `L` and keep their balls' cut | m | OK |
| shell.rs (`MovedWall::cut`) | ShellRead::WallPieceClear | for a spiric or spline piece with neither end at a joint (a corner of both walls, on `L`): its ball centre's distance from `L` less the ball's radius, metres. For one with an end at a joint, whose ball always reaches `L`: how far off `L` its far end is at least (`ArcPiece::sure_height`), which is the piece's parameter width times (the arc's speed off `L` at the joint, metres per parameter, less half the `\|C″\|` bound over the piece times that width), less how far the joint itself is off `L`, metres. Positive reads the piece as clear of `L`, but for its crossing at the joint. Anything else halves the piece or adds the chord of `L` through its ball to the face's set (a superset read: the region between the arc and its chord lies in the ball) | m | OK |
| shell.rs (`MovedWall::cut`) | shell_moved_wall_ball_radius | a reaching spiric or spline piece's ball radius, metres. Positive or in band halves the piece while the split budget lasts; anything else adds the ball's chord of `L` to the set as it stands, which then lies within twice that radius of the arc | m | OK (new in SHELL tilted-read-gaps) |
| shell.rs (`moved_walls_cross`) | shell_moved_walls_overlap | `min(hi_a, hi_b) − max(lo_a, lo_b)` for one interval of each face's cut of `L`, less each moved common edge's interval and each shared vertex widened to twice the escalation width either side, positions along the unit direction of `L` in metres. Positive refuses `OffsetsCross`; Zero is a touch away from where the faces are joined and refuses `OffsetsCross` too; an escalation refuses `Escalated` | m | OK |
| shell.rs (`moved_walls_cross`) | shell_moved_walls_beside_joint | the length of one piece of an overlap as a joint (a moved common edge or a widened shared vertex) is taken out of it, metres. Negative drops the piece; anything else keeps it for `shell_moved_walls_overlap` to decide | m | OK (new in SHELL tilted-read-gaps) |
| shell.rs (`MovedWall::cut`) | shell_moved_wall_order | the difference of two crossing positions along `L`'s unit direction, metres: orders a face's crossings before they pair into intervals (a selection, so a tie never breaks an ordering invariant). Only Positive reorders; Zero and an escalation are a tie that keeps walk order, moving an interval end by less than the escalation width, which the overlap row then decides with the same band | m | OK |
| shell.rs (`MovedWall::cut`) | shell_moved_wall_arc_split | a conic edge's parameter gap (radians) between a side extreme and an end of the edge, levered at the larger semi-axis — an arc length in metres at least. Positive makes the extreme an interior split of the edge; anything else leaves it out, so a split within the band of an end is that end | m | OK |
| draft.rs (`turned`) | DraftRead::WallRise | the spread of the wall's vertices' heights over the neutral plane (metre vectors on its unit normal). Positive goes on; anything else is a wall parallel to the plane | m | OK |
| draft.rs (`turned`) | DraftRead::PivotGap | the wall's lowest height over the neutral plane, and its highest negated. Positive is the gap the plane misses the wall by; zero is a plane through the wall's end, which serves | m | OK |
| draft.rs (`turned`) | DraftRead::AngleRange | `π/2 − \|α\|`, radians, levered at how far the wall reaches from its pivot line: the largest distance of a corner of its faces from that line (`cover::point_reach` to the corner's foot on it), so its length along the line is no part of it | rad·m → m | OK |
| draft.rs (`turned`) | DraftRead::AngleReach | `ρ − \|sin α\|`, `ρ` the sine of the pivot line's angle with the pull, levered as above | sine·m → m | OK |
| draft.rs (`turned`) | DraftRead::WallFacing | the wall normal's part square to the pull and the pivot line, a sine, levered as above | sine·m → m | OK |
| draft.rs (`turned`) | DraftRead::WallClearOfNeutral | the sine from the drafted wall to the neutral plane, signed about the pivot line, levered as above | sine·m → m | OK |
| draft.rs (`runs_forward`) | DraftRead::EdgeForward | the edge's chord after the draft (a metre vector) on one unit direction: its chord before, with the climb from the neutral plane weighed up by `CLIMB_WEIGHT`. That is the climb for an edge that climbs by more than about a part in a million, and the old chord for a level one. Only Positive keeps the edge | m | OK |
| draft.rs (`Wall::turned_over`) | DraftRead::FeatureSide | a point's offset from a wall's plane before and after, or from the plane between its two directions out from the pivot line (metre vectors on unit normals, or on a sum of two of them, whose sign alone is read). Asked only after a pass is decided, to find the wall that did it, and recorded nowhere: whatever it cannot decide names no wall, and it changes no verdict | m | OK |
| release.rs (`proven_with`) | ReleaseRead::Overhang | how far, at most, a line that enters twice stands from one that does not (metres): the overlaps of the shadows' ranges, pair by pair, and the runs of the faces near upright, each times the constant its area bound gives it (twice a run, and four times that of a torus about the pull). Zero proves a release; anything else leaves it undecided | m | OK |
| release.rs (`undercut`) | ReleaseRead::Undercut | the lesser of the gap that a line along the pull crosses in air and the distance every line about it does so within (metres). Positive refutes a release; the search hands it none that is not | m | OK |
| least_draft.rs (`Asked::of_face`) | LeastDraftRead::Held | how far sideways, at most, a face falls behind one at the asked angle over the height its steepest line climbs (metres). Zero holds; anything else is read from below | m | OK |
| least_draft.rs (`least_draft`) | LeastDraftRead::Short | how far, at least, the face that falls the farthest behind does (metres). Positive refutes; the caller hands it none that is not | m | OK |
| stands.rs (`across_edges`) | stands_across_meeting | `s`, where the inward line `m + s·w` from an edge's midpoint meets a line or conic carrier of the face's loops; `w` is a unit vector, so `s` is the distance along the line | m | OK (JOIN, `join/annular-tube-roles`) |

Funnel bypasses found: **boolean/ops.rs:634/649** (`sign_within`
called directly on volume margins — was FLAG F3, **FIXED**: the gates
routed through `k_stats::decide` under `volume_backstop_operand`,
`volume_backstop` and `volume_backstop_violation`, and have since left
the operation path with the backstop). **This audit's
scope — geom-brep and topo — has no funnel bypass left:** every
shipped decision in the two crates goes through `k_stats::decide`, so
every margin the recorder sees is attributed to the predicate that
actually decided it. The claim is scoped on purpose. One shipped raw
`sign_within` exists elsewhere in the workspace — `editor-core`'s
expression evaluator — and is carried below as **F12** rather than
swept under the headline. Raw ε reads outside decisions: solver
tolerances and step-size control in ssi (documented structure
parameters), `props.rs` trig pad (ε/radius, an enclosure pad, not a
decision), test fixtures.

### Uncovered names (the D10 hold's twelve, of the 24 measured at `43e2998d`; re-measured at `9b882992`)

Of the 24 names this section listed at `43e2998d` (with
`contact_tangent_off_1`/`_2` added since), five reach no funnel site
any more (`carrier_in_seam_halfplane`, `carrier_on_iso_curve`,
`plane_nurbs_on_locus`, `plane_nurbs_hull_sup`, `props_band_coplanar`)
and seven have rows above (`plane_nurbs_transversality`,
`pcurve_iso_arc_row_direction`, `pcurve_chart_u_closed`,
`pcurve_chart_v_closed`, `pcurve_iso_seam_column`,
`pm_census_bound_end`, `pm_census_bound_vertex`). The twelve left sat
on D10 stage 4's ground; two of them, `contact_tangent_on_1`/`_2`, have
since left the code (the tangent witness between samples reads C2's
limb 2 under its own names), and the ten below remain:

| home | names |
|---|---|
| `geom-brep/carrier_eq.rs` | `carrier_sphere_center`, `carrier_sphere_radius`, `carrier_cyl_axis_parallel`, `carrier_cyl_axis_offset`, `carrier_cyl_radius` (a `[(&'static str, Margin<T>)]` table — carried, so no literal at the funnel site) |
| `topo/contact_verify.rs` | `contact_tangent_off_1`, `contact_tangent_off_2`, `contact_tangent_opposed`, `contact_tangent_parallel`, `contact_tangent_second_order` |

**The hole is wider than this table.** At `9b882992` the code half of
the instrument (above, read as multi-line calls, nineteen spellings,
test modules cut) finds **475** names written as a literal at a funnel
call, and **188** of them appear nowhere above this section. `work/honeone/D46.md`
carries them by file. A name leaves the hole only by acquiring a row in
the `## geom-brep` or `## topo` table, with `site`, `predicate`,
`comparand`, `dim` and `status` filled, plus a disposition entry in
*Findings* for any that comes back FLAG.

## Findings (dispositions)

Fixed in this unit. Live-pin coverage, honestly (review MINOR-2):

- **F1 (the unit's trigger)** `props_rim_level_group`/`props_rim_side`
  — per-kind metering via the `RimLevel` enum; the #89 in-band landing
  retired (margin now the true rim separation, scale-linear). Pinned
  by `crates/geom-brep/tests/rim_dim_scale_twins.rs` and the
  grouping-flip probes (`rim_dim_review_probes.rs`, adopted by merge).
- `bool_join_facing` (×2 files), `pm_census_ee_parallel`,
  `point_in_loop_arm` — live in the boolean scale-twin pin
  (`crates/topo/tests/rim_dim_boolean_twins.rs`).
- `plane_eq_orient` (×2 rungs) —
  live in the adopted review probes' flush-subtract + oblique-split
  linearity test (`crates/topo/tests/rim_dim_review_probes.rs`). The
  oblique split is held there by `split_vertex_side`, which needed no
  fix: the join's readings this unit fixed are retired.
- `germ_order` (then `bool_strut_order`) — CODE-READ + suites-green only; the rare
  germ-fan lane fires in none of the above configs.

Fixed by the **F3+F4 dimensional unit** (the follow-up unit this
audit's F3/F4 rows banked; both findings were EXECUTED, not
speculative — each row below states what it measured):

- **F3** `volume_backstop` (ops.rs): the tree's ONE funnel bypass is
  gone. Both gates decide through `k_stats::decide` — the bound check
  under `volume_backstop` (margin `ΔV / (A_got + A_bound)`: a boundary
  displaced by δ moves the volume it encloses by ≈ δ·A, so the summed
  surface area of the two compared bodies is the whole boundary that
  could have produced the defect, and the quotient is the mean boundary
  displacement the violation corresponds to) and the operand-bounded
  test under `volume_backstop_operand` (`V/A`, verbatim the
  validate.rs `positive_volume` precedent). Both quotients are exactly
  zero when the volumes agree exactly, so the gate's non-strict pass
  direction is unmoved. The attribution defect this closes was measured
  in `rim_dim_boolean_twins` at ε = 1e-12: the operand/result VOLUME
  set {1, 1, 3, 8, 8, 16} m³ logged under certify's
  `witness_at_mid_parameter` (cubic, ×1e-9 between the twins) and
  perturbing that predicate's sample COUNT (102 vs 103). Post-fix the
  volumes appear under their own names and scale ×1000, and
  `witness_at_mid_parameter`'s decisive list is EMPTY at both scales —
  its real samples are coincident residuals, exactly as the old
  allowlist comment claimed.
  **Third executed consequence, found by this unit and NOT previously
  known: the cubic comparand was silently switching the backstop
  OFF at mm scale.** `bounded` classified a raw m³ volume against the
  linear band, so a 2 mm cube's 8e-9 m³ landed inside
  `Band{1e-9, 1e-8}` at the default ε — indeterminate — and the code
  reads an indeterminate operand as "not certifiably bounded" and
  SKIPS its bound. The whole `vol(A∖B) ≤ vol(A)` check was therefore
  vacuous on that boolean. Measured as a one-line census delta on the
  twin fixtures (`witness_at_mid_parameter` 123 samples/5 nonzero →
  118/0, plus `volume_backstop` 2/2 and `volume_backstop_operand` 4/4;
  every one of the other 49 predicates byte-identical): five volume
  decisions became six, the sixth being the restored check, which
  passes. Metered as `V/A` the same operand answers 3.3e-4 m —
  decisively bounded at every ε in the matrix. No verdict flipped; a
  gate that had been skipping now runs.
  **The metering's WEAKENING direction, and the dual-arm answer (#200
  review MAJ-1).** Metering alone would not have been pure gain:
  `ΔV/(A_got + A_bound)` shrinks with the bodies' area, so a localized
  wrong component on a large body meters below ε even while the defect
  stays macroscopic. Executed by the reviewer: a wrongly-kept 3 mm cube
  on a 2 m × 2 m × 0.1 m plate is ΔV = 2.7e-8 m³ over ~17.6 m² →
  1.53e-9 m, inside the default band, where the raw-m³ comparand had
  refused decisively. Resolution: the backstop asks two questions and
  only one is about a magnitude. `volume_backstop_violation` decides
  the SIGN against the **exact bit-hairline band** (`Band::least`) — the
  bound is an inequality, and a sign-certain
  violation is a dimension-free fact no amount of boundary area can
  dilute; `volume_backstop` keeps the metered mean displacement against
  ε for the near-zero region the sign arm leaves open. Both arms
  consume the same metered comparand, since dividing by a
  certainly-positive lever cannot move a sign — so the K stream stays
  length-dimensioned and scale-linear (verified in the twins) while the
  refusal is scale-free. The gate is now strictly stronger than both
  its predecessors. Pinned end-to-end by
  `ops::tests::volume_backstop_refuses_a_wrong_component_hidden_by_a_large_area`
  (verified red with the sign arm removed) and at band level by the
  adopted `tests/probe_f34_review.rs`. The backstop has since left the
  operation path (`[ev]` PR 5780), and those pins with it. The test
  oracle that replaced it forgives any wrong volume up to ε·(area A +
  area B), so it flags the plate's 3 mm cube at 1e-9 and 1e-12 and not
  at 1e-6 (`test_support_volume`'s module docs; its
  `the_slack_is_eps_over_the_operands_boundary` pins the slack).
- **F4** `LoopTurnRead::Turn` (one reading, seven readers: the boolean join's ring
  lane `ring_run_turn`, on a plane and on a cylinder's wall unrolled
  (`crate::loop_winding::wall`), the fate cut's ring (`boolean/fate.rs`, `chord`
  and `circular`), the merge's role assigner `merged_outline_ring`, tier
  3's check 6 planar arm, the splitter's `section_loops::loop_sense`,
  the chord joiner's `loop_holds_outer` and, from `sweep`, the contact
  cap's `which_is_the_ring`; one home,
  `crate::loop_winding::turn`, whose module docs hold the proofs). The
  sites decided first on a bare Newell AREA, and then on that area over
  the loop's perimeter, `2A/P`, a mean width that is no distance
  (`[tolerance.margins]`). Now nothing divides the one by the other. Four
  decisions, each inside `k_stats::read_in_turn`, which keeps the turn
  once as `LoopTurnRead::Turn`:
  - `LoopTurnRead::Clearance`: how far a point stands from every edge, less
    ε. Its sign alone is read, since ε is what the promise names.
  - `LoopTurnRead::Winding`: the angle the loop is seen under from that
    point, less half a turn. The angle is a whole number of turns, so the
    sign alone settles which.
  - `LoopTurnRead::Area`: twice the signed area, less twice what a movement
    by less than ε can change it by, `ε·P + π·ε²` for each edge left out;
    or, where it is not past that, less twice a disc of radius ε, since the
    area has to agree with the points found. An area against an area, for
    its sign alone. The length
    `P` is an upper bound of each curved edge's over its own stretch
  (`geom::carrier_speed::length_hi`, and `props::spiric_length_bound`
    for a spiric); an over-large one can only make the area refuse.
  - `LoopTurnRead::Gap`: the distance between the two edges that a refusal
    names, or from the deepest point found to its nearest edge, in metres
    on the run's band.

- **F4, on a curved face read at a point** `CurvedSideRead` (check 6's
  reading `spline_trim::chart_side`, on every spline face and on the
  analytic faces that neither the closed form nor the lane reads, and
  each loop's own way round in `spline_trim::loops`; one home,
  `spline_trim::side`, whose module docs hold the proof). It decided `2A/P` over a metric floor. Now it reads the
  winding round a point, counted in the chart, and two margins, each a
  distance in space:
  - `CurvedSideRead::Clearance`: how far the nearest edge stands from the
    normal line at the point, or from the point less 2ε, less ε. Its sign
    alone is read, since ε is what the promise names.
  - `CurvedSideRead::Gap`: how far off every edge the deepest point found
    stands, on the run's band, which a refusal quotes.

Flagged, NOT fixed here (dispositions):

- **F2** `solid_contain.rs` ray-caster denominators — **FIXED** (REACH,
  `an-open-sign-row-reds-main-at-1e-6-with-section-loop-mixed` (REACH, closed by PR 3716)).
  The two skip questions (the plane arm's `d·n̂`, the wall's axis-parallel
  rung) are levered by how far from the query the selection reaches, so
  a ray is skipped only where it drifts less than the band over every
  length at which it could meet the face; the wall's discriminant takes
  the sphere arm's `over_lever` form; the wall's hit-outward sign is read
  off the discriminant's root order and no longer decided. Measured
  before the fix at ε = 1e-6: `sin²/2r` cannot exceed ε on a wall of
  radius 5e5 or more, so every ray skipped the rod's wall and a point on
  its axis read `Out`.
- **F3** — **FIXED by the F3+F4 dimensional unit** (see the fixed
  list above).
- **F4** — **FIXED by the F3+F4 dimensional unit** (see the fixed
  list above).
- **F5** `pcurve_chart_radial_moving` — **FIXED by M6-3** (the
  loft-assembly unit, PR #192): the amplitude is compared BARE (it is
  already a displacement in metres; the ×radius factor made it an
  area). The predicted retirement executed exactly: the freecad
  `CORPUS_EPS_CEILING` moved 1e-8 → 1e-5 (the 1e-7/1e-6 refusals were
  this comparand's artifact; at 1e-4 the attachment/span gates refuse
  at the corpus's true feature scale — table re-measured in
  step-import/tests/freecad.rs, composing #197's F-row retirement).
  An amplitude decided Zero takes the meridian arm, its drift carried
  by check 4's envelope in metres; one in band takes the general lane
  (D3).
- **F6** pcurve chart arms — **RETIRED**. M6-3 closed most of it
  (`chart_stretch_sup` answers (r, r) for spheres and (R+r, r) for tori, and
  `pcurves/decision.rs::joint_arm` reads the LOCAL lever — the vertex's distance
  from the axis, zero at poles/apex, which the walk exploits). The residue closed with F7:
  `param_rate` answers a NURBS carrier's certified speed lower bound,
  so the fitted and iso `pcurve_interval_forward` spans cross to the
  band as arc lengths through the metered door, with the meter itself
  gated as a length (`pcurve_interval_meter`, the collapsed-arm
  idiom); and the fitted lane's azimuth headroom takes
  `chart_sup_arms_at`'s lever, so the cone's arm is `v_sup·sin α` from the
  check's own boxes rather than 1. The last residue — the spline
  charts' `1` at `pcurves/mint.rs::chart_u_arm` and at the two `v_meter`
  fallbacks — is closed too: `geom_brep::chart_stretch_sup` is the
  exported sup-side bound, `topo` meters both channels through it,
  and a spline chart's arms are now the net's own stretch rather
  than a default. The Plane case there was never flagged and did not
  move: a plane chart's u/v ARE metres, so 1 is exactly right, and
  the exported bound answers exactly 1 for it.
- **F7** `nurbs_span_meter` (certify.rs:1164) — **RETIRED**. The gate
  is a LENGTH: the net's knot-domain extent metered through the
  certified speed lower bound, a lower bound on its arc length. That
  comparand is reparametrization-invariant where the bare rate was
  not (`t → 2t` halves the rate and doubles the domain), and it is
  what D4's ε classifies. The collapsed-arm idiom keeps the two
  failure modes distinct: a collapsed or poison meter is `Invalid`,
  a backwards span is `IntervalNotForward`.
- **F8** window/cosine family — **RETIRED**. `bool_wall_trim`'s cone
  term (cosΔ−cos h, quadratic near narrow/full windows) left with the
  cylinder and cone chart trims: those faces are read from their
  boundary edges (`ruled_region`), with no window. Its two
  chord-side members, `bool_between_arc_window` and the sphere-wall
  `split_arc_window` arm (R vs local parallel radius R·cos lat —
  over-generous near poles), are retired with the window selection: a
  chord takes the arc its pairing leaves along.
- **F9** `ssi_closure_tangent` (march.rs:484): cos × whole-branch arc
  length — an unbounded arm (nothing folds in `ctx.extent`).
  Arm-policy question for the design conversation.
- **F10** `transform_rigid_*`: RETIRED with its door. A motion is made
  by a construction, so no rigidity residual is decided.
- **F11** `tangent_sector_osculation` and `wall_bend_order2`
  (rules.rs `apply_rule_a`): RETIRED with the readings. The split asks
  a wall's own points which side they are on, and a knife edge by its
  wedge (`[topo.split-face]`), so no sagitta is metered at the
  whole-face extent there.
- **F13** (added by the clause-(i) migration)
  `geom-brep/pcurve_cache.rs`, the cone chart's ruling lane: the nappe
  fallback datum `hs = dir·axis` is a **cosine** (the line's direction
  is unit), classified against the metre band when the anchor height
  `h0` is coincident-with-zero. The primary datum `h0 = w·axis` IS a
  length (`of`); the fallback is dimensionless — the N5
  branch-selection family (it picks a nappe, and the Zero arm refuses
  typed). Carried as `decide_flagged(.., "F13")`; the honest lever (a
  slant/extent datum) is a design question for the
  structure-selection-funnel conversation N5 banks.
- **F15 — RETIRED (the predicate is gone, not levered).**
  (added by the clause-(i) fix pass, from the #213 review's MAJ-1 —
  the review's scale-blindness probe EXECUTED it)
  `editor-core/eval/wire.rs` `revolve_axis_dir_in_plane`: `dir·n̂` with
  BOTH vectors unit was a bare **sine** against the metre band — the
  audit's class-(c) shape, wrapped in `of` by the first migration pass
  with no argument (the sibling `revolve_axis_origin_in_plane`
  comparand `rel·n̂` IS metres and kept `of`). Executed consequence
  (review probe, adopted on merge as this row's pin,
  `geom-core/tests/review_margin_probe.rs`): a tilt of θ = 5e-10
  classified Zero at every model scale while the induced deviation θ·r
  crossed the band between a 1 mm and a 10 m profile.
  
  This row proposed levering the sine at the profile's radial extent,
  kernel-side. What happened instead is that the QUESTION was deleted.
  A revolve's axis is now a line of its profile, in the profile's own
  two coordinates (`Revolve`'s `axis`, an `Axis2`), so it cannot have an out-of-plane component to
  classify and there is no second frame to compare: nothing is left to
  decide, with no band and no scale. Both in-plane
  predicates went with it, this one and the metre-valued
  `revolve_axis_origin_in_plane` beside it.
  
  The row stays here, struck through rather than deleted, because it is
  the executed evidence for why the shape mattered — and because
  `flagged_census.rs` reads these headings and would call a citation to
  a vanished row a string. Nothing cites it now: the count above went
  from 8 to 7.
- **F14** (added by the clause-(i) migration)
  `editor-core/eval/wire.rs` `turns_off`: `|θ| − k·τ` is **radians**
  against the linear band. The revolve's full-circle coincidence check
  (`revolve_full_vs_partial`, at `k = 1`) runs it in the editor before
  the kernel's own metered `revolve_angle`/`revolve_angle_headroom`
  gates (which lever at the profile's radial extent, correctly). The
  honest lever lives kernel-side; duplicating it in the editor is a
  design question, not a same-day fix. Carried as
  `decide_flagged(.., "F14")`, its one site. A ring's step is a value
  of a placement over an index (D10 `[repetition]`), decided by the
  mate's chart, and no pattern node reads this helper.
- **F12** (added by the F3+F4 unit, from the #200 review's MIN-3)
  `editor-core/src/expr.rs:656`: the expression evaluator's door-2
  finiteness probe is a shipped raw `sign_within` — its own comment
  calls it "a reified decision" — so it is UNATTRIBUTED in the K
  telemetry, the same structural defect F3 just retired one crate over.
  Three things make it a different disposition, not a same-day fix:
  the comparand is `value · 0`, which is exactly `0` for every finite
  value and poison otherwise, so it is a **finiteness probe, not a
  geometric margin** — no dimension, no length, nothing the ε
  semantics govern; it classifies against a synthetic
  `Band{1e-100, 1e-50}` where, by that construction, *any* valid band
  decides identically; and it lives in the expression layer, outside
  this document's props/predicate sweep (geom-brep + topo). The honest
  statement is therefore "not a dimensional defect, but an attribution
  hole": routing it through the funnel would give the recorder a name
  for it and cost nothing. Deferred to whoever owns the editor layer —
  NOT fixed here, because a K-telemetry row for the expression
  evaluator is a scope question for that crate, not a consequence of
  this audit. **Clause-(i) migration note:** re-examined against the
  door set — no door fits, by the row's own argument: the operand is
  unit-erased at the expression boundary (GQ5), so `value · 0` has no
  honest length reading, and wrapping it would launder exactly what
  this row records. The site stays a raw `sign_within` outside the
  typed seam (it is not a `decide` call), doubly visible now that the
  seam admits only `Margin<T>`. The attribution hole stands as
  documented; the funnel routing (which would also push editor verdict
  rows into the N5 verdict-log channel) remains the editor-layer
  owner's scope call.

- **F16** (added by M10-2, the measurement vocabulary)
  `editor-core/src/measure.rs` `assert_bound`: an assertion's
  comparison is `measured − bound` (negated for `AtMost`) in the
  MEASURE's own dimension, classified against the linear band, `≥` and
  `≤` one-sided (DESIGN `[verdicts.bound]`) and `=` on both sides. For a
  `Length` measure that comparand is honest metres and the site would
  take `of`; for an `Angle` measure it is **radians** against a metre
  band — the audit's class-(c) shape, and it is the same site, so the
  site is flagged rather than split into an honest lane and a
  dishonest one under one predicate name.
  The obvious repair is foreclosed BY RATIFIED DESIGN, which is why
  this row is a disposition rather than a to-do: ERROR-DESIGN E3
  rejects lever-arm unification of angle with distance by name —
  "it requires a chosen length scale — an ad-hoc constant, exactly the
  class this project refuses". An angular assertion's honest arm is
  therefore a design question (what extent is an angular tolerance
  consumed over?) and not something one unit may invent. Two things
  bound the exposure meanwhile: the comparison is REPORT-ONLY (E10 v1
  — no gate, no geometry, no downstream outcome reads it), and its
  band arm is `Unevaluated`, which reports the indeterminacy rather
  than picking a side. Carried as `decide_bound_flagged(.., "F16")`,
  and for `=` as `decide_flagged(.., "F16")`.

- **F17** (added by M10-5, the clearance engine; the support compare
  by CLEAR's DIRSUPPORT unit) `topo/src/clearance.rs`
  `clearance_margin`, `self_intersection_gap`,
  `clearance_support_gap`, `clearance_depth_gap`,
  `clearance_radial_gap` and `clearance_near_gap`: the compares the
  E7 inner subdivision makes on a pair decided by DISTANCE. SELFX added the injectivity
  question's local certificates beside them, each its own row in the
  `injective.rs` block above; this entry is about the distance test,
  which decides every pair that does not touch. Both comparands are `d − c`, the interval enclosure of the
  Euclidean separation between two geometry-domain cells minus the
  requested clearance, in METRES against the linear band; the second is
  the same shape at `c = 0`. Honest metres on both sides, so **neither
  site is flagged** and neither takes `decide_flagged` — this row is
  the disposition. An upper bound's is `c − d`, how far inside it the
  separation stands. It is
  written here rather than left implicit because the two sites are new
  names in the K roster and a reader asking "what dimension is a
  clearance margin" should find the answer in the ledger.

  The two names exist rather than one because they read a definite
  `Sign::Zero` differently, and each reading is a claim about a
  different question: under `clearance_margin` the bound is non-strict
  (`min-clearance ≥ c`, the assertion lane's convention) so a
  separation equal to `c` at the run's tolerance DISCHARGES, as does
  any above it, and the band stands past the bound alone
  (`k_stats::decide_bound`, DESIGN `[verdicts.bound]`), while
  under `self_intersection_gap` E7 asks for a strictly positive
  distance between cells that do not touch in M (*Self-intersection
  scope*), so a coincidence at the run's tolerance is the violation the
  check exists to find. One name with
  two readings would put two populations under one K row.

  A third compare, `clearance_support_gap` (`separated_by_support`),
  is asked of a pair whose box margin is indeterminate, and by the
  injectivity question's choice between a touching pair's certificate
  and the distance test. Its comparand is `L − c`: `L` is the gap
  between the two cells' supports along one direction `n`, over `|n|`,
  each support the hull of `⟨P, n⟩` over the cell's restricted,
  dehomogenized control points (`NurbsSurface::rect_net`), an analytic
  carrier's cover over the cell (`Surface::cover_over`, read in the
  carrier's frame, so the same in every pose), or the cell's box. Under the
  injectivity question, where those leave the pair open, a plane face's
  cell is read again as the face's part of it (`parted_on_faces`): the
  corners of the rectangles presenting it with no shared cell
  (`injective::plane_part_corners`), whose hull holds that part less
  the presentation's ε concessions (`injective`'s *The ε
  concessions*): points of the face within a few ulps, in the chart, of
  a line its boundary is placed on, where the touch and the cover allow
  them, within the band of a corner's other edge or of a vertex, or
  within a joint, an end's enclosure no wider than `4ε`. A sphere face's cell
  that holds the face at most at a pole is read the same way as the
  cover over its sliver there (`injective::sphere_pole_slivers`): its
  band off the poles is shown clear of the boundary's chart boxes and
  its station placed off the face by the point door, at the band. Read off the cells,
  `L` bounds the cells' separation from below. Read off the parts, it
  bounds from below the separation of the face points the parts keep,
  and the faces' separation only to within those few ε (`clearance`'s
  *Where a verdict is loose*). Either way the comparand is METRES
  against the linear band, and **the site is not flagged**: the parts'
  shortfall is the presentation's, a stated concession at its own sites,
  and not a misreading of the dimension here. Only the reading that clears the pair of its
  bound is used, by the one sign table (`Ask::reading_at`): `L` no more
  than ε short of a lower bound, or K·ε past an upper one or the strict
  question's zero. `L` bounds the separation from
  nowhere above, so any other reading is no coincidence and no
  violation, and the pair goes on to the box margin's indeterminate arm.
  `n` only chooses which bound is decided; it is a raw `f64` read of the
  cells' centre normals and centres, and the choice among three
  directions decides nothing.
  A fourth compare, `clearance_depth_gap` (`parted_in_depth`), is asked
  at a face pair's root, before the supports, under either bound. Its
  comparand is `G − c`: `G` a gap between the two faces' depths about an
  axis, a centre or a core circle one of them proposes, less both
  faces' pads, as the clearance engine takes them
  (`census::depth_gap::gaps_in_depth`, the comparand of
  `census_backstop_depth_gap`). `G` is METRES and bounds the two faces'
  separation from below, so **the site is not flagged** and it is read
  as `L` is: only where it clears the bound, which discharges the root whole. It
  has its own name because its population is a face pair's depth
  margins, not a cell pair's support margins.
  A fifth compare, `clearance_radial_gap` (`parted_about_loci`), is
  asked of a cell pair the box margin, the supports and, under the
  injectivity question, the parts leave open, where one of the two
  carriers lies at a level about a locus: a cylinder's axis line, a
  sphere's centre, a torus's or a spindle sheet's core circle. Its
  comparand is `R − c`: `R` one cell's least distance from the locus
  less the other's greatest, each read off the cell's hull as a cover
  (`Cover::range_about`), a curved cell's met with its carrier at its
  level (`Surface::level_over`). Distance from a line, a point
  or a circle is 1-Lipschitz, so `R` bounds the cells' separation from
  below, in METRES, and **the site is not flagged**; read off a part,
  it bounds the faces' separation to within the parts' ε concessions,
  as `L` does. It is read as `L` is: only where it clears the
  bound. Its own name, so the cells'
  radial margins and their support margins are two populations.
  A sixth compare, `clearance_near_gap` (`near_points::show_no_gap`), is
  asked of a cell pair at the depth budget that the five directions leave
  open, before a better one is searched for. Its comparand is `D − c`: `D`
  the distance between a point of each cell's hull, at its high end, in
  METRES, so **the site is not flagged**. `D` bounds from ABOVE every gap a
  direction can show, so it is read the other way round: where it does not
  clear the bound the pair is not searched, and nothing is discharged. Its
  own name, since a bound from above is no support margin.

- **F18** (added by M10-8's fix pass, found by scoping the recorder's
  name) `editor-core/src/expr.rs` `refuse_non_finite`: the ruled
  door-2 finiteness check on a FINAL evaluated value, `value · 0`
  against the band `(1e-100, 1e-50)` — exactly zero for every finite
  value, poison otherwise. The comparand carries `value`'s dimension,
  whatever the expression's was (a length, an angle, a count, a ratio),
  so no `Margin` door fits, and the check is not a geometric margin at
  all: it is the evaluator's refusal of a non-finite result. **Carried
  as `k_stats::check_unlogged(.., "F18")`** — the recorder's named
  evaluator door, which classifies through the one funnel body and
  stays OUT of the verdict log (the check fires once per expression
  evaluation, a count the witness and a leaf do not share; logged, it
  refused every M10-6 min-clearance box on a vector mismatch). It is
  therefore not a `decide_flagged` site and `LEDGER_FLAGGED_SITES`
  does not move. The finding that put it here:
  this site called `sign_within` directly, outside any named
  `classify`, and every K sample it recorded was charged to whichever
  predicate had classified LAST — 1,054 samples in the corpus sweep at
  ε = 1e-6 (`m4_pr8_k_probe`'s `<unnamed>` guard went red the moment
  the name was scoped). Every one of those samples is a `Definite(Zero)`
  at margin 0 and never a rule sample, so no K claim moves; what moves
  is the per-predicate attribution of 1,054 rows, now under their own
  name.

  **Retired (2026-10-16, `expr-non-finite-asks-value-times-zero`).**
  `value · 0` reads `[0, 0]` for an unbounded enclosure (`[MAX, ∞]`,
  `[0, ∞]`, `[−∞, ∞]`), so the check passed an expression whose value
  ran to infinity. `refuse_non_finite` now asks `Real::is_bounded`,
  which is not a band decision, so this site decides nothing and
  records no `expr_non_finite` K sample.

- **F19** (added by TRIM-3, the chart-boundary outside test)

  **Retired (2026-10-24, `clearance-cells-are-decided-in-model-space`).**
  `topo/src/chart_bound.rs` left the tree with its six rows: a cell is
  decided off its face's edges in model space (the `cell_region_*` rows above), so no chart quantity is metred and no
  chord polygon is walked. `loop_windings_joint_room` stays, as the room
  fence of `pcurves::loop_windings`.

- **F20** (added by PCERT's incidence-and-fidelity unit, PR 3812)
  `geom-brep/src/pcurve_cache.rs` `schedule_residuals` under
  `Record::CrossCheck`: check 3's samples on a `Harmonic` row,
  `|S(P(tᵢ)) − C(tᵢ)|` in metres. The comparand is a length, so the
  `Margin::of` door fits it dimensionally; what keeps it off the logged
  doors is WHERE it runs. Since C4 (Ev, PR 3781) the envelope is the
  whole certified statement on a harmonic row, and the schedule is its
  cross-check, run on the witness lane (`f64`, `Sym<f64>`) and not at an
  exact-witness scalar, whether a point or a box. The
  driver replays a leaf at the point witness and at the box scalar and
  compares the two verdict vectors row for row, so a logged
  cross-check would put rows in the witness's vector that the leaf's
  cannot have (measured: every probe refused). **Carried as
  `k_stats::check_unlogged(.., "F20")`**, the same door as F18; a
  sample over the band still refuses the certificate, and the witness
  build with it. Not a `decide_flagged` site; `LEDGER_FLAGGED_SITES`
  does not move.

- **F21** (added by PCERT's limb-2 wording unit, PR 5160)
  `geom-brep/src/ssi/certify.rs` `nurbs_limbs`, the image-miss tell
  (`ssi_image_miss_tell`): at the break where limb 2's composite
  `|S(P(t)) − C(t)|` reads past the band against a spline operand, the
  carrier's own foot distance from the surface, in metres. It is a
  length, so `Margin::of` would fit it dimensionally. What keeps it off
  the logged doors is WHAT it decides:
  - It states nothing. Limb 2 has already refused at that break.
  - The tell only names the refusal: `SsiLimb::ImageMiss` where the
    foot decides Zero, `HullValueChart` otherwise.
  - Logged, it would put a verdict, or in band an escalation, beside the
    certificate's own. A reader that lets the first escalation speak
    for a leaf (`editor_core`'s drive `log_read`) would then charge
    limb 2's refusal to the tell (executed by PR 5160's review: two
    escalations on the 2ε-off row).

  **Carried as `k_stats::check_unlogged(.., "F21")`**, the same door as
  F18 and F20. Not a `decide_flagged` site; `LEDGER_FLAGGED_SITES` does
  not move.

- **F22** (added by PATHS' sketch-plane frame unit). **Retired** with
  the one decided least-turn mint (fork 270, `[placement.values]`,
  PR 6964): `RigidMotion::least_turn` decides the chord from the pole,
  `|a + b|`, levered over the arm the turn is consumed over
  (`Margin::levered_between`, a length), and its conditioning, the lever
  `2·arm/|a + b|` against the run's rounding reach, on its enclosure
  (`Band::enclosure_sign`). No `decide_flagged` site remains here; the
  row's text below records what it was.
  `geom-core/src/linalg/rigid_motion.rs` `RigidMotion::turned_between`,
  under the caller's site name (`sweep`'s `sweep_path_turn`, a path
  sweep's step turn from station `i`'s tangent mirrored in the chord
  onto station `i + 1`'s, the second reflection of the double
  reflection, `crates/sweep/README.md` `[sweep.frame]`): `1 + a·b`,
  the scalar part of the quaternion `(1 + a·b, a × b)` whose matrix
  the turn is, for `a`, `b` direction witnesses, evaluated as
  `|a + b|²/2`. Dimensionless — a defect of the pair, zero exactly when
  they are opposed — decided against the metre band, which is the
  clause-(i) debt this row records; the turn has no lever arm of its
  own (it acts on the section, whose extent is the caller's). The
  margin is where the turn stops being THE minimal rotation, so the
  decision sits on that rather than on an axis `a × b`, which would
  escalate on a nearly straight step where any axis serves. It is not
  also a conditioning threshold: the quaternion matrix is orthogonal to
  rounding at every angle, and with both parts evaluated through
  `a + b` it carries `a` onto `b` to a few ulps at every margin the
  band decides positive (the residue `(|a| − |b|)²/(2|a × b|)` is of
  order `u²/√ε`), so rigidity and carry are rounding-level wherever the
  turn builds. The arm is the open question; one site,
  `LEDGER_FLAGGED_SITES` 5 → 6.

- **F23** (added by FLUSH's edge-meeting ray, PR 5422)
  `topo/src/solid_contain.rs` `crosses_by_turn`, under the
  ray's `winding` row (`bool_point_in_solid_winding`,
  `side_at_infinity_winding`): `(|turn| − π)·reach`, the turn of a
  planar face's loops about a ray's hit less `π`, levered by the
  selection's reach. It is read only where the ray was decided
  definitely clear of every edge of the face, so at a point the turn is
  `±2π` or `0` to rounding and the margin `±π·reach`: a point margin no
  value of the variables moves, which as a logged verdict the flip lane
  and the tie census would count as if one could. Over a box it is not
  definite by construction: the turn's enclosure at `Interval` widens
  with the box, and over a leaf of the tilted cut at width 0.025 it is
  undecided (M19, `work/boxfinish/an-undecided-unlogged-check-sets-a-ray-aside-and-leaves-nothing-on-the-leafs-log.md`).
  Its undecided outcome ends the ray (`RayFault::InBand`). Under the
  aimed rows the ray is an attempt of the side reader's door
  (`geom_core::k_stats::read_in_turn`): the attempt's frame holds the
  escalation (the unlogged door hands it on there), the ray is set
  aside, and nothing of it reaches the node. Under the point-in-solid
  rows the ray is an attempt of `ray_walk::walk`'s question through the
  same door, and ends the same way.
  **Carried as `k_stats::check_unlogged(.., "F23")`**, the same door as
  F18, F20 and F21. Not a `decide_flagged` site;
  `LEDGER_FLAGGED_SITES` does not move.

- **F24** (added by PATHS' stored-arc read-back unit)
  `profile/src/seg.rs` `read_back_arc` and its `read_back`, reached from
  the path door before a chain stores its arcs (`path::arc_reads_back`):
  a constructed arc read back against what was authored, all margins
  in metres:
  - `path_arc_start_on_carrier`: ‖a − centre‖ − r;
  - `path_arc_landing`: ‖landing(a) − b‖; for a `Facts::Decided` arc,
    the landing against `b` moved along its ray onto the landing's
    circle (the sweep's own error, without the distance from the centre
    its inline decision admitted);
  - `path_arc_through_point`: a `Via` arc's ‖q − centre‖ − r;
  - `path_arc_branch`: r·Δθ signed by the stated turn sense, an angle
    levered by its radius;
  - an ellipse arc (`read_back_ellipse`) reads the same start, landing
    and branch under the same names: the start off the ellipse in
    metres, and ΔE levered by the greater semi-axis;
  - and, behind a read that is off, `<read>_resolution`: the run's
    rounding reach less the magnitude the read was taken at
    (`seg::reach_headroom`), metres. It names the refusal alone.

  A `Bulge` leg's authored bulge is first asked validation's own
  `segment_straightness` question (the signed sagitta,
  `seg::sagitta`, the one spelling both use), unlogged, and a line is
  not read.

  All are lengths, so `Margin::of` fits them dimensionally; what keeps
  them off the logged doors is WHERE they run. Each fact is a theorem
  of its construction over the reals, or holds to an inline decision
  (D1), and this reads the arithmetic that delivered it on the witness
  lane (`Witness::Inexact`) only: an exact scalar's stored arc encloses
  the real one, so it has no miss to read, and a row there would
  re-decide a registered identity on the enclosure's width. A logged
  point-scalar row would be one a box build cannot have. A poisoned
  straightness reading of a `Bulge` leg goes on to the carrier's reads of
  the same data, which refuse it.

  **Carried as `k_stats::check_unlogged(.., "F24")`**, the door F18, F20,
  F21 and F23 use. Zero passes (Positive, for the branch). Off with
  that gate Positive refuses `PathError::ArcMissesAuthoredPoint`; any
  other definite miss, and any miss that is not finite, refuses
  `PathError::ArcMissBelowSceneResolution`; in the band or poisoned
  escalates, for every arc.

  A sample under a `_resolution` name is a refused arc, so those
  populations are the probe lane's count of the read-back's refusals.
  Not a `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not move.

- **F25** (added by NURBS' census-onto-one-line unit, PR 5513) is
  retired: the census reads two collinear spans' ends as they are, each
  projection read from the span's own start, so no precision threshold
  is decided (`topo/src/census.rs` `span_cmp`, `projected_overlap`).

- **F26** (added by D46's first slice; retired with its site)
  `bool_sphere_trim_pole_interior`, whether a pole lay strictly inside a
  sphere face's meridian edge, read on the cosine-window margin
  `(p̂·m̂ − cos(w/2))·R`, which collapses on a narrow edge. A face's
  latitudes are read off its boundary's chart images, and no decision
  asks the question.
- **F27** (added by D46's first slice) `bool_ray_cone_disc` —
  `topo/src/solid_contain.rs` `carrier_roots` and the
  `PartialCone` arm of `ray_crossings`: the ray × cone quadratic's
  discriminant `b₂² − a₂c₂` over the face's reach (m²/m). A length, but
  near a tangency it is about `|a₂|·sin 2α·(ρ/reach)·δ` for a ray `δ`
  clear of the cone at radius `ρ`, so it under-reads by `|a₂|`, which
  the lead row only holds above `Kε/reach`. Measured: `α = π/4`,
  `ρ = reach = 1`, a ray 0.01 rad off the generator and 1e-6 m clear
  reads 5e-11. The cylinder's discriminant was corrected for the same
  missing division (F2, `curve_face_pose_disc`'s `disc/|d⊥|²`); the
  cone's was not. The under-read only grazes a ray that is definitely
  clear or definitely crossing — decidedness, not correctness: a
  definite sign is the discriminant's own. Where the tangency lies past
  the reach the margin over-reads by `ρ/reach`, and every root there
  is outside the face. Filed as
  `work/inside/ray-cone-discriminant-under-reads-by-its-lead-coefficient.md`.
  Closed by the one line × cone rule set: the ray reads the door's
  `curve_face_pose_cone_depth`, `disc/(|A|·R)`, and `bool_ray_cone_disc`
  is retired; the witness above decides (`line_cone_rows::a_line_near_a_generator_and_just_off_the_cone_is_decided`).
- **F31** (added by ONECOPY's foot-and-angle unit, widened by its
  angle-reads unit, and by its half-open-angles unit) — **a renaming
  between copies equal modulo a period.** Each site chooses
  between names of one value:
  - `geom_core::Period::near` (`period_near_mark`): the half-period
    marks about a reference that pick which copy `t + k·P` of a value
    lies within half a period of it. A tie, a mark decided zero or
    undecided, takes the upper copy, so the marks are asked for no proof
    (`k_stats::side_of_a_pick`).
  - `geom_core::Period::above` and `Period::at_or_above`
    (`period_window_end`, a `k_stats::respell` under this row): the side of `a` on which `near`'s copy about
    `a` lies, which decides whether it is lifted a period into
    `(a, a + P]` or `[a, a + P)`. A tie, the side decided zero or
    undecided, takes the window's closed end. Closed at `a`, a point
    lift that rounds onto `a + P` (`period_window_open_end`, the same
    door) reads `a`: at `f64`, every finite value. An enclosure that
    ties there keeps its lifted copy, which it encloses. Step-import's conic edge
    intervals, its rim split and its ray walk read here.
    Those three read at `f64`, where the side of `a` is a float
    difference's sign and is exact. An extent formed off the window
    (an arc's `t1 − t0`: a whole turn or none at a tie) is a reading
    of the decision, so an enclosure caller that forms one would need
    the side logged at its own band, as `pcurve_chart_cut_side` is.
  - `geom_core::Period::run_from` and `run_end` (`period_run_behind`, a
    `k_stats::respell` under this row): the sides of `from` on which
    copies `to + k·P` lie, walked out from `k = 0` to the least copy not
    behind `from`, whose gap is the run and which is the run's end. A side
    decided zero or undecided counts as ahead: a point there runs nothing,
    and an enclosure runs `[0, P]` and ends anywhere in it from `from`, so
    each holds its members' own. The readers form extents and ends off it:
    `topo::chord_join` (an oriented arc's stored end, a chord arc's
    middle), `topo::shell`'s half-turn test, `topo::touch_arc` (how far a
    course runs) and `geom_brep`'s `curve_pair::kind` (a span's ends about
    a meeting). At `f64` the side is a float difference's sign and is
    exact; over an enclosure the wide answer holds what the side leaves
    open.
  - `geom::Azimuth::near` (`azimuth_near_cut_side`): which of the angle
    window's two `atan2` formulas, equal modulo a turn, reads the
    direction, before `Period::near` renames the read. A harmonic's
    phase reads here too: `plane_crossing`'s `conic_plane_candidates`
    (near the span's middle), `circle_roots`'s `harmonic_roots` (near
    the span's middle) and `props::curved`'s `torus_angle` (near `0`).
  - `editor_core::mate::solve`'s `box_atan2` (`mate_spin_cut_side`):
    the same choice, through `Azimuth::principal_as`, for the spin a
    mate's chart reads at a box scalar and at a symbolic one. No outcome
    is a reading there because the spin is read only through its sine
    and cosine and, where it is exactly zero, for how it moves, which are
    the same under both names; that invariant's home is `box_atan2`'s doc.

  What keeps them off the logged doors is that no outcome is a reading:
  both copies name the same point, and an undecided decision picks a
  formula or copy that is continuous over the enclosure, so it reads as
  narrow either way. That holds for a direction of definitely positive
  length only. One whose enclosure reaches zero length decides no
  angle at all, and neither door asks it either decision:
  `Azimuth::near` reads it as the whole window about the reference,
  `[reference − π, reference + π]` (an exact zero point reads the
  reference, which every angle names), and `box_atan2` as the whole
  angle window, `[−1, τ − 1]`, an exact zero point included. Logged, an undecided mark at `Interval` would hand
  the driver an escalation no box answers, on every angle read half a
  turn from its reference.

  **An extent is no name.** Two copies name one point, but a run formed off
  a copy is another run on the other. So an extent rests on a pick outside
  the log only where what a tie takes holds the extent of every member: the
  hull of both copies. Where a tie takes one copy, the caller that forms an
  extent logs the side at its own band.

  The step between two places on a carrier is an extent, and a member may
  take it either way round. `Period::beside`, which carriers read by
  `Curve3::param_beside`, is where it ends (`period_step_short`, a
  `k_stats::respell` under this row: half a turn less the run). Short of half
  a turn and at a decided tie that is `near`'s copy; undecided, it is the
  hull of both ways round, and what is decided on it escalates. Its readers
  are a span whose far end is read from its near one
  (`edge_wedge`'s `windows`, the blend's `arc_window`), an end that an offset
  moves along its carrier (`replace_face`), and a stretch whose two ends are
  read from the middle (`shell`'s `stretch_between`). A place that is only
  named, however the run to it is bounded, takes `near`: the hull is no
  reference to name by, and a walk of short steps gains nothing by it. A
  parameter is named once: `near`'s copy at half a turn rounds to either side
  of the mark, and named again it can go a whole turn back.

  `curve_pair::Span::place_root`, the end rule, names a root on the turn
  from its span's start (`Span::on_turn`, `at_or_above`), a window cut at
  an end. Where that end's side is undecided, it reads the root on both
  copies and answers only where they agree. Each run it certifies
  (`curve_pair::EndRun`) is the arc from the root to an end that passes
  no other end, the same arc on either copy. Its readers take a joined
  root's extent from that run (`curve_face::cross::place`,
  `topo`'s `face_reading`).

  **A parameter or a foot read against a span's ends** (`Span::place_param`,
  `Span::read`, `place_nearest`) is named on the same turn, and its copy
  steers no answer. In the gap the stop's side alone is past, at either
  lane. At the start, where the window ties, a parameter is a point of the
  carrier, so the start's chord answers or refuses before a side is read; a
  foot's side refuses, on either copy. `topo`'s `ring_path::span_reading`
  names its parameter about the span's middle and reads one distance, the
  lesser of the two ends' (`Period::inside_by`), which is one number on
  both copies.

  `Span::witness_params` asks a foot's place first, on the turn from the
  start, and takes a witness only from one inside, where
  the naming about the middle (`Span::branch`) has no tie.

  **Kind: spelling.** Two copies a period apart name one point. An
  extent formed off a copy is not one value, so a run that straddles its
  start and a step that straddles half a turn are the hull of both, and a
  window cut at an undecided copy holds both
  (`curve_face::cross::located_place`): the pick is between one spelling and
  an enclosure that holds it.

  **Carried as `k_stats::unlogged("F31", ..)`**, and the window end as
  `k_stats::respell(.., "F31")`, all at `Band::least()`. Their K samples
  still reach the sink under the names above. A
  margin decided at `Band::least()` is not a length against ε, and its
  sample says so (`MarginSample::reads_sign_only`), so a reader that
  asks how margins scale with the model, such as the twin suites, reads
  only its verdict. Not a
  `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not move.

- **F32** (added by ONECOPY's foot-certificate unit; renamed from
  `curve_foot_polish` when the polish became the one foot, PR 9203)
  `curve_foot_nearer` — `geom/src/curves/on_carrier.rs` `Foot::least`, the
  tie-break between two candidate feet on an ellipse, a spiric oval or a
  spline: `b − a`, the difference of two gaps (metres). It keeps the
  nearer of a settled foot and an interval's end, of feet found over
  several intervals (`Foot::least`), and of a settled foot and its seed.
  A tie keeps the candidate already held, at `f64` and at `Interval` alike,
  and two tied candidates can lie on different branches of a spline: the pick
  moves the foot. Over a box the kept foot stands for every member's: it
  carries bounds on the gap of the foot that a member keeps (`Foot::own`), the
  foot left out is dropped only where every member's is decided nearer, and
  the kept one's reach holds its place else (`Foot::reach_over`), by the
  shorter way where the carrier closes. Whether a clamped spline does is a
  proof on its two ends (`FootRead::Closes`), taken outside the log here:
  without it the carrier is read as open and the reach is the longer. Beside
  a foot whose search did not settle over the box nothing is known of a
  member's (`Foot::unknown`), and the reach bounds nothing.
  What keeps it off the logged doors is that **no reader can rest on
  the pick**, by construction:
  - A foot has no bare parameter. The point's parameter is
    `OnCarrier::On`'s, certified by a gap in the band's zero
    (`curve_carrier_gap`), or `Foot::nearest`'s, certified by
    the kind (a line, a circle, which have no polish). `Foot::seed` is
    the parameter as found, for a further search or a bound, and its
    contract certifies nothing.
  - What `On` certifies is the point up to the band's zero, with the
    branch only where the carrier's branches are decided apart. Where
    they are, a pick on the wrong branch has a gap past the band and
    costs `on_carrier`'s own escalation or refusal, never a wrong
    answer
    (`geom::curves::on_carrier::rows::a_tie_across_a_hairpins_branches_is_the_certificates_to_read`
    pins the box ladder). Where they are not, a carrier within the zero
    of itself near the point, `On` holds on either branch: at
    `Interval` a box of ±1e-10 about a hairpin 3e-10 wide reads `On` at
    the seed's branch with nothing logged
    (`…::a_hairpin_closer_than_the_band_certifies_on_at_the_seeds_branch_at_interval`).
    Narrowing does part the branches there: the review's probe reads
    `On { t ≈ 0.08 }` at a point box and `On { t ≈ 0.92 }` from ±1e-11
    up. So in this regime the logged tie was the driver's one cue to
    refine, and unlogged, the driver loses it. The loss is accepted here
    because the cue was never the certificate's: what is missing is a
    reading that the carrier's branches lie apart near the point. That
    is the at-rest gate's (`the-at-rest-gate-certifies-embedding`).
  - Every verdict a foot gives is read in `Foot::on_carrier`
    (`curve_carrier_gap`, `curve_carrier_clear`,
    `curve_carrier_piece_clear`, `curve_carrier_straddle`), whose answer
    is logged once (`CarrierRead::On`).
  - Logged, the pick escalated at `Interval` whatever the box: on a
    census of 240 feet (PR 6483's review, not pinned by a test), 1 to 6
    times per spline foot (at least 1), once per ellipse foot, never on
    a circle (which has no polish). That is a standing cue to bisect
    that `editor-core`'s `drive::log_read` reads as the leaf's verdict
    and no box answers.

  **Kind: search.** A foot is a place to read from, and
  `Foot::on_carrier` decides it, for every candidate in its reach. A member
  of a box can keep the other foot, and the reach holds that one's
  place too: `On` then needs both within the zero of the point along the
  carrier, and two branches as near as that are one place to every reading
  that takes the reach. Two readers take the parameter without it, each on
  its own ground (`curve_pair`'s `Span::place_on` and `return_steps`). Else
  the reading is open, or the walk's piece answers it, which the record says.

  **Carried as `k_stats::steer(.., "F32")`**, its tie (a decided
  zero or an undecided difference) keeping the held candidate. Its K samples
  still reach the sink under `curve_foot_nearer`. Not a `decide_flagged`
  site; `LEDGER_FLAGGED_SITES` does not move.

- **F33** (added by ONECOPY's meet-pose unit) `curve_pair_pose_across`
  — `geom-brep/src/curve_pair/pose.rs` `conic_conic`: which of two
  conics, each crossing the other's plane, is read across it. The
  difference of the two `(A² − c₀²)/r²` is dimensionless, the squared
  sine of each conic's crossing for a circle; it has no length door,
  so it is read bare, at `Band::least`. It picks between two sound
  readings of one meeting, each of which decides or escalates on its
  own rows. What keeps it off the logged doors is that no outcome of it
  is a reading: an undecided difference (two conics crossing alike, an
  enclosure straddling the tie) reads the first, and either reading is
  sound there: neither answers wrong. Two conics tangent at a point tie
  but for rounding, each tangent to the other's plane, so there either
  may be read, and the window certifies their touch on either: its
  height and level are read locally, about the piece
  (`curve_pair::order_rows::conics_tangent_at_a_shared_end_meet_once_in_either_order`).
  Logged, every undecided pick at `Interval` would hand the driver an
  escalation for a choice that decides nothing.

  **Kind: search.** Either reading finds the pair's meetings, each
  decided on both spans, and `across_other` puts the second reading's
  crossings in the first's order, so no member lists them another way
  round. Each reads margins of its own on the way. So the pair is one
  question (`curve_pair::by_either_way`, `MeetRead::Meets`), whose record
  holds neither reading's margins, and what they meet at is said once
  (`curve_pair::said`): a box read one way and
  a member read the other leave the same one. Where the picked reading
  refuses, the other is read. What an answering reading left undecided
  stays on the record beside the answer.

  **Carried as `k_stats::steer(.., "F33")`**, its tie reading the
  first conic. Its K samples still reach the sink under
  `curve_pair_pose_across`. Not a `decide_flagged` site;
  `LEDGER_FLAGGED_SITES` does not move.

- **F34** (added by ONEHOME's finished-body lane, PR 6371)
  `topo/src/props.rs` `AtRestPolicy::leaf` at `f64` and `Probe`: the
  finish of a body the box scalars hold as a tier-2 leaf. That is a
  sweep door's result, a placement's mapped image
  (`editor_core::Framed::read_in`), a twist, a mirror and an assemble's
  graft. Every row keeps its own dimension. What this row argues is why
  the decisions are held off the building node's verdict log and logged
  at the taker instead.
  - At the box scalars the same body is tier 2 alone, and tier 3 runs
    where a consumer takes it as a finished body (`topo::take`, logged
    there). Main ran tier 3 nowhere but at that taker.
  - So at the point scalars the finish runs where the body is built,
    under a `k_stats::Bracket`, and its `Recorded` is kept on the body.
    The taker relogs it (`k_stats::relog`, whose own contract is "a pass
    the caller does not run because it knows what that pass decides").
    Both lanes then log tier 3 at the taker, once, and the `f64`
    witness's verdict vector is the box leaf's. Logged at the building
    node instead, every M10 drive with a sweep refused `flip_crossing`
    (measured on PR 6371: 61 rows). Held but never relogged, every leaf
    whose sweep fed a taker refused it too (PR 6371 review r1, M1).
  - A reader that is not a taker (a measure, a clearance, a pick) relogs
    nothing and finishes nothing: a body it reads through a placement's
    map is what the value holds, moved (`Held::moved`), of the same
    kind.
  - The rows that hold the two logs equal are
    `editor-core/tests/onehome_switch_parity_interval.rs` (a slab under a
    union, and a slab placed then unioned, certify in one leaf).
  - It goes with the switch
    (`work/boxfinish/delete-the-box-scalar-sweep-leaf-switch.md`).

  **Carried as a held `Recorded` relogged at `topo::take`**. Not a
  `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not move.

- **F35** (added by ONECOPY's choose-door unit)
  `curve_pair_walk_polish_step` — `geom-brep/src/curve_pair/walk.rs`
  `step_taken`: whether a step that moves the polished point `moved`
  metres is kept (the Gauss–Newton step, and where that is dropped the
  least-norm one along the tangents), against `16·slack`, sixteen times the most the
  polished point can lie from where it started. What keeps the pick off
  the logged doors is that **the place it leads to is read again, but for
  one reader**:
  - A polish step is F32's class. The point the polish ends at is read on
    both spans (`Span::contact`), logged on its own rows, so a bad place
    can lose a meeting's foot but never invent one.
  - **The one reader is a found meeting's ring**, which takes a place in it
    for that meeting and reads neither its gap nor its window
    (`Found::read_with`). A step kept too far could carry a pair from one
    meeting into another's ring and lose the first. Three things hold that: the
    ring holds a pair only where it holds both its points, at every member
    (`Seat`); a pair whose window bounds no reach is taken only where it is
    shown to stand for its pieces (`walk::strayed`, `PairWalkRead::OneStretch`);
    and its pieces are cut finer, and at the last size the pair of spans refuses,
    where it is not.
  - **A dropped step loses no meeting.** The pair it ends at is read with
    the window its pieces make, the polish's run included, and an Off
    there prunes only where the window's bound says the pieces hold no
    meeting. Where the two-sided reading bounds no reach (its basin,
    `curve_pair_walk_basin`, or its move not proved, both logged), a
    pair held at an end of each span reads the one-sided window
    (`curve_pair_walk_basin_held`, logged); where neither bounds a
    reach the window is undecided and the Off escalates (`walk.rs`'s
    module docs, the paragraph ending "so no meeting is left
    unread"). A point left short of the meeting by a dropped step is
    such a pair: it reads On, or an Off the window proves, or an
    escalation.
  - So the logged tie was never the driver's only cue. Where a dropped
    step leaves a meeting unproved, the window's escalation is the cue,
    on a row a box answers.
  - Measured (`ci` profile, default ε, instrumented locally and not
    kept), over the `geom-brep` and `topo` suites: `step_taken` is read
    31,304 times at `f64`, which keeps 25,997 steps and drops 5,305 (one
    of them a tie), and twice at `Interval`, which keeps one and drops
    one, a tie. Those counts are of the Gauss–Newton step alone, taken
    before the least-norm one was tried after it. Where both are dropped
    the polish ends (`polish::pair_held`): the iterate has not moved, so the next
    steps would be the same.
    `editor-core`'s suite reaches no polish step. The move changes no
    outcome those suites reach; it is argued on the tie's soundness,
    which
    `curve_pair::walk::tests::a_polish_step_at_its_bound_or_astride_it_is_dropped`
    pins (an exact `16·slack` and an enclosure astride it are dropped,
    off the verdict log).

  **Kind: search.** A polish is a search. Where it ends is read as a
  pair, and a meeting is answered only where every other reading of it
  is proved within the band of it (`walk::placed`), so the box's meeting
  is each member's, whichever step was dropped.

  **Carried as `k_stats::steer(.., "F35")`**, its tie (a decided zero
  or an undecided difference) dropping the step. Its K samples still
  reach the sink under `curve_pair_walk_polish_step`; the verdict log
  no longer carries it. Not a `decide_flagged` site;
  `LEDGER_FLAGGED_SITES` does not move.

- **F36** (added by ONECOPY's choose-door unit) `pn_conic_span_ratio`
  — `geom-brep/src/intersect/conic_arc.rs` `spans_to_settle`: whether
  the ends of a hyperbola's window stand under `4ⁿ` apart in `s = e^t`,
  the least `n` of them the arc's span count, which keeps each span's
  weight at or under `SPAN_WEIGHT_MAX`. What keeps it off the logged
  doors is that **no outcome is a reading, only a span count**:
  - The arc is one quadratic at any count, and a knot put into it moves
    no point of it. The curve the arc builds is the same branch between
    the same ends either way.
  - So the logged tie was never the driver's only cue: an undecided
    ratio at `Interval` is answered by one span more, and no box
    narrower than the scalar's own reading changes which count is
    sound.
  - Measured as F35's was: no window tied in the `geom-brep`, `topo` or
    `editor-core` suites at either scalar.
    `intersect::conic_arc::tests::a_window_at_the_span_ratio_or_astride_it_takes_one_more_span`
    pins the tie: a ratio of exactly 4 at `f64` and an enclosure astride
    it each take two spans, the float below it one, and none of it
    reaches the verdict log.

  **Kind: spelling.** Every count states the one branch between the same
  ends, and at every member of a box.

  **Carried as `k_stats::respell(.., "F36")`**, its tie (a decided zero
  or an undecided ratio) taking one span more, never at a cost in
  exactness. Its K samples still reach the sink under
  `pn_conic_span_ratio`; the verdict log no longer carries it. Not a
  `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not move.

  **`cut_to_turn` takes the same row**: whether a span's two end tangents
  stand past a right angle, read as their dot product under zero, halves
  the span at the middle of its knots. Its outcome is a span count too, on
  the same argument. Its tie leaves the span whole, which costs a reader a
  wider box and never exactness.

- **F37** (added by ONECOPY's carrier-standing unit)
  `curve_pair_window_halve` — `geom-brep/src/curve_pair/span.rs`
  `Span::pieces_near`: whether a piece of the carrier's piece walk, not
  proved clear of a refused member's ball, is halved again or kept in
  the window, on whether its reach is past the ball's radius plus the
  escalation. What keeps it off the logged doors is that **no outcome is
  a reading, only the window's resolution**:
  - A kept piece only widens the window; a halved one is read again,
    each half cleared only on its own proof (`curve_pair_window_clear`,
    logged). So either answer leaves the window holding every point of
    the span within the escalation of the member.
  - The window bounds where the boundary pass reads a refused member
    (`curve_face::located`); a wider one costs reads, never a meeting.
  - Measured as F35's was (`ci` profile, instrumented locally and not
    kept): over the `geom-brep`, `topo` and `editor-core` suites, 2,397
    choices were made, all at `f64`. 2,354 halved and 43 kept, and no
    piece tied outside the row below. No suite reaches the window at
    `Interval`.
    `curve_pair::span_rows::a_window_piece_at_the_balls_reach_or_astride_it_is_kept`
    pins the tie: an exact tie at `f64`, and an `Interval` reach astride
    the ball's, each keep the piece, and none of it reaches the verdict
    log.

  **Kind: search.** The window kept holds every point of the span within
  the escalation of the ball's member either way; at a tie it is the
  wider.

  **Carried as `k_stats::steer(.., "F37")`**, its tie (a decided zero
  or an undecided difference) keeping the piece. Before this row the
  choice was a logged `decide` at `Band::least()`. Its verdicts no longer
  reach the log; its K samples still reach the sink under
  `curve_pair_window_halve`. Not a `decide_flagged` site;
  `LEDGER_FLAGGED_SITES` does not move.

- **F38** (added by ONECOPY's held-points unit) `held_on_carrier` —
  `topo/src/held.rs` `Held::read`, for `Held::check`: in debug builds, the premise of a
  point its caller holds on a face's carrier, the point's implicit
  residual against the carrier placing it within the zero band (a point
  margin reads `Zero`; an enclosure, whose width at `Interval` grows with
  the coordinates past the zero band inside the box, meets
  `[−zero, zero]`, read a second time at the band whose two edges stand
  at `zero`) or, held in band, never definitely off. It checks a premise
  the caller's construction or decision already holds, and decides
  nothing a reading rests on: a build with debug assertions off does not
  run it, and one with them on (the workspace's release profile is one)
  panics where it finds the premise false. The
  enclosure arm is measured in
  `work/charttail/a-station-far-from-the-origin-reads-indeterminate-on-its-own-carrier-and-panics.md`.
  `Held::is_off` asks the same reading of a point another decision settled
  on a curved face's carrier (PR 10706), in every build and before the check:
  definitely off answers `OffCarrier`, which its callers refuse on, and zero
  or in band changes nothing, so it finds a defect and decides nothing.
  Logged, the K counts would turn on whether debug assertions are on.
  Deciding the premise in every build moves outcomes, and is
  `work/onecopy/a-point-held-on-a-carrier-is-placed-without-reading-its-offset.md`'s
  question.

  **Carried as `k_stats::check_unlogged(.., "F38")`**, skipped where the
  residual is poison (a spline or approximated carrier, which has no
  implicit form). Not a `decide_flagged` site; `LEDGER_FLAGGED_SITES`
  does not move.

  **Kind: aside.** It decides nothing that a build hands on.

- **F39** (added by ONECOPY's main-reds unit) `edge_join_carried_far`
  — `topo/src/boolean/edge_join.rs` `carried_far`: whether the piece
  `gone`, a piece of the curve that `kept` states
  (`geom_brep::StatedCurve`), ends past `kept`'s parameter `tw` at the
  vertex, away from `kept` (`gx − tw`, or `tw − gx` backward, `gx` named
  as `kept` reads the curve; on a spline, once the arc between the two
  names of the vertex is decided within the band, `EdgeJoinRead::OnePlace`,
  on the record). Positive takes
  `gx` as the joined edge's far parameter; otherwise the far end is read
  off the carrier (`joined_spec`: the foot of the last of `gone`'s stations,
  walked from `tw`). What keeps it off the logged doors is that **both outcomes name one parameter**: on the carrier
  `gone` lies on, the reading off the carrier returns `gx` up to
  rounding, on a clamped spline within its domain, which `gone` lies in.
  Pinned by
  `edge_join::carry::the_carried_far_parameter_is_the_one_the_carrier_reads`
  on a line, circle, ellipse, spiric and spline, forward and backward.
  F31's shape: a renaming between spellings of one value.
  A closed join on a spline that does not carry ends in
  `JoinCarrierUnsupported` by its own arm.

  **Kind: spelling.** Both name the far end's one parameter on the
  carrier, at every member of a box. Where a box leaves the pick open, a
  `gone` shorter than the box is wide, the far end is walked, and what the
  walk reads is on the record.

  **Carried as `k_stats::respell(.., "F39")`**, its tie taking the
  reading off the carrier. Its K samples reach the sink under
  `edge_join_carried_far`. Not a `decide_flagged` site;
  `LEDGER_FLAGGED_SITES` does not move.

- **F40** (added by ONECOPY's roster-reach unit) `replay_one_cylinder`,
  `replay_one_cylinder_radius`, `replay_one_cylinder_axis` — `editor-core/src/coincide/replay.rs`
  `one_cylinder`: whether two faces on cylinders are one cylinder, read
  as one axis, one radius and one sense. Each component is decided Zero
  or not; Zero discharges it, anything else keeps the row deferred
  (`deferred::discharge_or_why`). It was a raw `sign_within` until this
  unit, so its samples reached the K sink `<unnamed>`.
  Where the axis is decided, its tilt, offset and radius difference
  are the kernel's own data (`topo::boolean::cylinder_pair_data`, one
  computation with `geom_brep::carrier_eq`'s `cylinder_data`, over the
  pair's extent), decided under the replay's names. Where the mates
  state the axis, the radius difference is read as it stands, with no
  extent. Two names take the metre data: `replay_one_cylinder` the second
  axis's distance from the first at the foot of the extent
  (`Margin::norm3`), and `replay_one_cylinder_radius` the radius
  difference. `replay_one_cylinder_axis` takes the axes' tilt
  `|da × db|`, a sine of two unit directions, **dimensionless**, through
  `Margin::levered` at the arm the ladder levers the same datum at (the
  reach of the ball enclosing both faces from the foot of its centre on
  the second axis), which `cylinder_pair_data` hands over levered.
  Until `work/onecopy/the-replays-cylinder-axis-is-levered-at-an-unsourced-metre.md`
  the tilt was each component of the cross product at
  `Lever::unsourced(1 m)`, and until
  `work/onecopy/the-replays-cylinder-offset-and-radii-are-a-second-spelling-of-the-kernels-data.md`
  the offset was each component of `(ob − oa) × db` at the axes' stated
  origins.

- **F41** (added by CLEAR's verdict-door unit) `topo/src/clearance.rs`
  `Sweep::run` and `min_separation`: the clearance engine's two entry
  points, and every decision under them — the distance test's three
  compares (F17), the injectivity question's local certificates, the
  cells' region readings (`cell_region`, the `cell_region_*` rows above)
  and the stations' place on their faces (the face's point door), and
  the caller's verifier. Every row keeps its own dimension; what this
  row argues is why the engine takes their outcomes out of the caller's
  verdict log itself, rather than each caller keeping a scope.
  - **The outcome is the question's report.** A bound sweep answers a
    verdict, a verified pair or a typed refusal (a sliver, a budget, an
    uncertified pair) with its receipt; the minimum walk answers a
    bracket. An in-band reading is split or refused inside the walk,
    and a refusal is the verdict's third state, never a node failure
    the driver could re-read. The minimum walk's readings choose which
    pairs feed its bracket: every outcome leaves a bracket true to the
    band (a cell read `Outside` holds no point of its face, a station
    placed `OnEdge` or `OnVertex` lies within the band of it), so they
    decide nothing a census must see.
  - **Logged, the readings would mislead both of the log's readers.**
    They would be rows in a leaf's vector that the `f64` witness build
    of a clearance assertion cannot have, so every leaf of a document
    asserting a clearance would refuse `flip_crossing`. And their
    in-band escalations would cue the driver to bisect a parameter box
    over cell pairs that only a smaller CELL answers: measured on the
    dumbbell neck, drives that certified at once ran past ten minutes,
    and on M10-6's neck and notch fixtures every `min_separation` call
    carries 137–186 such escalations.
  - **Why the entry points, and not each caller.** The scope was kept
    by hand in three places, two inside the engine (F28, F29) and one
    caller (`wire_clearance`, F30), and the shell's cavity gate, a
    second caller, did not keep it, so a shell node at `Interval`
    logged the cavity sweep's readings as its own. No production site reads a cell outside the two entry
    points.
  - **The one reading that goes in** is a caller's, after the sweep
    returns: an upper bound the box decides only in part
    (`EngineRefusal::BoxDependent` — its closest pair's separation over
    the box straddles the bound). A narrower BOX answers that, so
    `wire_clearance` decides the pair's reach against the bound once,
    logged, at `CLEARANCE_MARGIN`'s site: the reading straddles the bound
    by construction, so it is indeterminate, the driver's cue to bisect,
    and a leaf it cannot narrow refuses
    (`m10_6_clearance_assertion_interval`'s box-dependent rows).
  - **What the scope does not hide.** The symbolic tier's decision
    counts (`SymCounts`) still count the in-scope decisions, and they
    reach a drive verdict's `content_key` through its serialized
    receipt. The readings' K samples keep their names. The shell's cavity
    gate does not ask at `Probe` yet (`CavityGate`), so no K population
    moves here; once `the-f64-cavity-gate-refuses-thirty-two-valid-shells`
    switches it on, its samples enter the K population, and a k-lint row
    that fires on them is a finding to re-derive per the K-REPORT
    runbook, not a reason to log them.

  **Carried as `k_stats::unlogged("F41", ..)`**, at the head of each
  entry point. Not a `decide_flagged` site; `LEDGER_FLAGGED_SITES` does
  not move.

  **Kind: answer.** The engine answers a clearance, a sliver or a budget,
  and a bracket; each is true to the band at every member whatever cells
  its own sweep reads.

- **F42** (added by ONEHOME's skin-turn unit, PR 6949)
  `sweep/src/skin.rs` `still`, under `sweep_station_still`: each
  component of `tᵢ − tᵢ₋₁`, for `tᵢ` and `tᵢ₋₁` two stations' path
  tangents read at the lane scalar, direction witnesses on one span the
  `f64` carry found straight by its data. Dimensionless (a defect of
  the pair, zero exactly when the two directions are one), decided
  against the metre band, which is the clause-(i) debt this row
  records; like F22's it has no lever arm of its own. Zero lets the
  station reuse its predecessor's rotation, one expression; a sign or
  an escalation re-mints it, the conservative branch, so the decision
  never admits a frame. One site, `LEDGER_FLAGGED_SITES` 4 → 5.

- **F43** (added by BOXFINISH's profile-directions unit)
  `profile/src/seg.rs` `axis_of`, under `segment_direction_axis`: the sign of one component of the vector a direction
  is minted from (a hop's chord, in the verb that draws it; a table
  line's chord and an arc's centre-to-vertex, at validate), read once
  at the least band, and only where the OTHER component's expression is
  proved zero by the symbolic tier's structural question
  (`geom_core::Expression::proves_zero`, ERROR-DESIGN E12). The question
  is no decision and reads no value, so which spelling is stored (the
  axis, or the vector over its length) is a function of the expression
  graph, for a document built inside its session (a graph computed
  before the session is installed is one its table does not hold, and
  nothing is proved of it): the same at every valuation, in an eager
  and a deferring session, and whatever was asked before. The reading only signs the axis: positive or negative is the
  literal ±1, Zero leaves the quotient (a chord with no length, which
  is no direction: the verb's junction gate refuses or escalates on
  it), and an escalation is the
  refusal of the verb or of validation, with no fallback to the
  quotient. Lane by lane:
  - `Sym<T>`, every `T`, eager or deferring: the axis where a component
    is proved zero, the one reading of the other;
  - `f64`, `Interval`, `Dual`, `Probe`: no expression, so the quotient,
    and the reading does not exist there by type.
  The reading runs under `k_stats::unlogged("F43", ..)`: the
  `f64` witness never takes it, so a logged verdict would be a row the
  witness's vector cannot have. Its escalation therefore reaches the
  subdivision driver on the node's error and not on its log, where the
  driver's conservative arm bisects; the side of the box where the
  sign is the other one gets no flip verdict, only the leaf budget
  (`work/leafrecord/a-hop-whose-axis-changes-sign-inside-the-box-gets-no-flip-verdict.md`)
  (`editor-core/tests/m10_3_driver_interval.rs`,
  `an_undecided_axis_sign_reaches_the_driver_as_a_cue_to_bisect`).
  **Every definite outcome is the direction**, and it refuses only where
  the axis's sign is undecided over the box. A bulge's sign, which signs its
  lowering, is no pick: its two senses are two arcs, so it is decided on the
  log (`turn_of_bulge`, `path_arc_bulge`, `k_stats::prove`). Not a
  `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not move.

  **Kind: spelling.** The axis and the quotient are one direction, and a
  sign left open refuses.

- **F44** (added by ONECOPY's param-difference unit)
  `iso_row_runs_against` — `topo/src/replace_face.rs`, the iso-row lane:
  whether an edge's span `(s0, s1)` along a fit's boundary row runs
  against the row (`s1 − s0` Negative), so its carrier is the reflected
  column. The comparand is a **parameter difference** along the row, no
  length, and it was read through `Margin::of` against the band. D4
  (iii) meters a parameter through a per-kind metric door, but only an
  INF rate makes a definite Negative sound here, and a fit's stretch
  floor along the row (`NurbsSurface::stretch_floor`) is signed and can
  read zero or below, so no certified inf is in hand. **FLAG**: it
  rides `decide_flagged(.., "F44")`, its sign the parameter's own.
  `work/onecopy/a-parameter-difference-is-decided-through-the-metres-margin-door.md`
  carries the class; the row's span is certified forward on the OLD
  carrier, so a sign on the row that is not the old one is a reflection,
  never a degenerate span, which is why the raw sign has served.

- **F45** (added by ONECOPY's param-difference unit)
  `bool_parting_order` — `topo/src/boolean/slit.rs` `parting_order`, the
  order of two crossings along an edge `divide` divides (`a − b`). The
  comparand is a **parameter difference** along the edge's carrier. D4
  (iii) meters it at the carrier's speed, and the order (a decided side)
  is sound only at an INF rate: it reads `Margin::metered` at
  `speed_range`'s floor wherever that floor is decided positive
  (`structure_ascends(0, floor)`). A spline's floor
  (`NurbsCurve3::speed_lower_bound`) may read zero, below zero or poison,
  so no certified inf is in hand there. **FLAG**: that arm rides
  `decide_flagged(.., "F45")`, its sign the parameter's own. Its Zero is
  read again at the sup (`bool_parting_one_point`), as on every arm, so
  "one point" stays sound in metres.
  `work/onecopy/a-parameter-difference-is-decided-through-the-metres-margin-door.md`
  carries the class.

- **F46** (added by ONEHOME's pair-read unit, fork 275 step 3)
  `curve_pair_walk_nearer_end` — `geom-brep/src/curve_pair/walk.rs`
  `at_end`: which end's parameter a polished parameter is snapped to
  where its place reads it at an end, the one nearer it, on the sign of
  `|u − t₁| − |u − t₀|`. What keeps it off the logged doors is that **no
  outcome is a reading, only the pair's anchor**:
  - Either end is a sound place. The snapped parameter's place is the
    end taken (`Place::End` of it, set with the parameter), and the pair
    read reads the pair at that parameter on its own rows
    (`curve_pair_walk_pair_gap`, logged), its point the carrier's at the
    end taken, so the end it reports is the end whose point it read. The
    window anchored there bounds a reach only on its own proved premises
    (`curve_pair_walk_basin`, `curve_pair_walk_basin_held`, logged). A far
    anchor puts the pieces far from it, and the window then bounds no
    reach and escalates; it never prunes a meeting.
  - It matters only where the two ends' points are one point within the
    band (a span closed on itself), or where a mid-span point lies on an
    end's (a carrier that comes back through its own end):
    `walk::tests::a_polished_parameter_on_a_closed_span_is_the_end_on_its_side`
    and `walk::tests::a_mid_span_parameter_at_an_ends_point_snaps_by_parameter`
    pin both, the second through the stop's own read (`read_polished`):
    the meeting it finds names the end it snapped to, red where the
    snapped parameter kept the place read before the snap.
  - Measured: over the `geom`, `geom-brep` and `topo` suites (7656
    rows, one run, 2026-11-17), 9522 snaps, of which one tie, that row's
    own below.
    `walk::tests::a_tie_between_the_ends_takes_the_start` pins the tie:
    a polyline back through its start's point at its span's middle snaps
    to the start, its place the start's.

  **Kind: search.** The pair is read again at the end taken, on its own
  rows. A member that takes the other end finds the same meeting there,
  or refuses.

  **Carried as `k_stats::steer(.., "F46")`**, its tie (a decided zero or
  an undecided difference) taking the first end. Its K samples reach the
  sink under `curve_pair_walk_nearer_end`; the verdict log does not carry
  it. Not a `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not move.

- **F47** (added by SCALAR's certification-interiors unit, PR 7190)
  `pcurve_interval_meter`, `pcurve_interval_forward` and the fitted
  schedule's sample residuals — `geom-brep/src/pcurve_cache.rs`
  `fitted_refusal_without_lane`: checks 1–3 of the fitted lane, run for
  a fitted or general row at a scalar that holds no fitted lane (a
  dual, or a caller that withheld it). What keeps them off the log is
  that **no certificate is stated there**: the row is refused whatever
  they read, and they are run only to say which refusal, so that a
  defective image (a backward span, a sample off its carrier) refuses as
  its defect at every scalar and not as "no lane". The margins and
  their dimensions are the logged checks' own (the same function,
  `fitted_defects`, runs both ways). **Carried as
  `k_stats::unlogged("F47", ..)`**. Not a `decide_flagged` site;
  `LEDGER_FLAGGED_SITES` does not move.

  **Kind: search.** It words a refusal that is made either way.

- **F48** (added by BOXFINISH's witness-premises unit, PR 7716) every
  `props_*` premise and classification of a closed-form face asked a
  second time — `topo/src/props.rs` `lifted_closed_form`, whose whole
  body is the unlogged scope, so both its callers (`rederive_faces` and
  the test door `closed_form_reads`) read it alike. At a scalar whose
  sums round (`f64`), check 7's certified read runs a curved face's
  closed form again at the interval scalar over the face's geometry
  lifted (`closed_form_or_carried` → `quad_lane::closed_form` →
  `closed_form_of::<Interval>`). The predicates are the role walk's
  own, on the same face at the same node (the same function,
  `closed_form_of`, runs both ways), so the log loses no kind of
  premise, only the repeat.

  **What keeps it off the log**: a scalar whose sums are enclosures
  reads its walk's own sum for check 7 and runs no re-derivation
  (`volume_sign`, `Round::certify`), so a logged repeat is recorded by the `f64` witness and by no
  interval leaf, and the two verdict vectors part at it with no
  decision differing.

  **What its decisions still steer**, each off the log:
  1. *A refusal refuses the face.* It is returned by value
     (`MassPropsError::Face`, the refusal's own payload) and the role
     is `VolumeUncomputable`, as before.
  2. *A first refusal about the shell's reference is swallowed.*
     `closed_form_or_carried` then reads the face about the world
     origin and carries it, answering `moved = false`; that is
     `Rederived::recentred`, whose `false` is `SignLimit::WorldOrigin`,
     on which `certify_role` reads again tight and, the sign still
     unread, answers `Unresolved` where it would answer `Open`. The
     escalation that first refusal logged is dropped with the scope.
  3. *Its enclosure is the value `positive_volume_exact` is decided
     on* at such a scalar. That decision is logged, by its own door.

  **Why no reader loses by it.** The log has two readers
  (`k_stats::unlogged`'s contract): the verdict-diff engine and the
  subdivision driver. Both read LEAVES, and a leaf is replayed only at
  an exact-witness scalar, where this pass is not run at all: nothing
  it would have logged can be on a leaf's log. Of the witness's log the
  engine reads the verdicts, which F48 makes the leaf's; a witness's
  escalations are read by no one — `drive::classify_replay`, the one
  reader of a node's escalation log that acts on it, is called on
  leaves. So outcome 2's dropped escalation was a cue no driver took,
  and outcomes 1 and 3 reach the log by their own doors (the node's
  failure, and `positive_volume_exact`).

  The margins and their dimensions are the logged checks' own.
  **Carried as `k_stats::unlogged("F48", ..)`**. Not a `decide_flagged`
  site; `LEDGER_FLAGGED_SITES` does not move. Rows:
  `topo` `props::lifted_pass_rows`.

  **Kind: answer.** The face's enclosure, or its refusal, is what the pass
  hands on, and either is every member's; what is decided on the enclosure
  is on the log.

- **F49** (added by ATREST's curved-count unit)
  `conic_anchored_root_side` — `geom/src/curves/conic.rs`
  `anchored_roots`: which sign of the square root an arc-held conic's
  roots about its anchor are solved with. In `t = tan(φ/2)`, `φ` the
  angle from the anchor, the height is `(h − 2P)·t² + 2Q·t + h = 0`,
  read as the roots `w/(h − 2P)` and `h/w`,
  `w = −(Q ± √disc)`, `disc = Q² − (h − 2P)·h`; the sign is read on
  the slope `Q` at the anchor, so that `w` adds the two magnitudes.
  **This row is the one home of why the sign is no reading.**

  *Either sign solves the same two roots.* `w₊·w₋ = (h − 2P)·h`, so
  `w₊/(h − 2P) = h/w₋` and `h/w₊ = w₋/(h − 2P)`: the two sides give one
  pair, exchanged, and the pair is put falling then rising afterwards
  on the slope at each. No outcome is a reading, only a conditioning.

  *What the conditioning costs where `Q` is undecided.* At a tie the
  side `Q ≤ 0` takes is taken, `w = √disc − Q`. `Q` is then within its
  enclosure of zero, so `w` is `√disc` widened by that enclosure, and a
  root reads to `|Q|`'s enclosure relative to `√disc`. **Typically**
  `√disc` is far the larger and the roots read tight (the frustum
  below: `Q` straddles `±1e-15` beside `√disc` of order 1). **It is not
  an invariant**: with `h = 1e-12`, `P = 1` and `Q` straddling `±1e-3`,
  `√disc ≈ 1.4e-6`, `w` straddles zero and a root reads a whole turn.
  That enclosure is sound but loose (the members' roots lie within
  about `|Q|` of the anchor), and neither side does better there: both
  `w` straddle zero. A caller reads it as it reads any wide enclosure,
  by refusing or escalating, never by a wrong decision. Where `disc` is
  near zero too, the two sides are the same number.

  *Why it is not logged.* Read through `select_le_zero`, an `Interval`
  `Q` straddling zero took both sides' hull, a `w` across zero, and
  each root's enclosure most of the turn, however tight `√disc` was: a
  frustum split through its base reads its section ellipse, anchored
  where its height over the base plane crests, against the base rim,
  and refused on `curve_pair_pose_root_gap` with a gap enclosure of
  `[0, 2.97]`; through its cap, against the chord, on
  `curve_pair_pose_level_arc`. Logged, the pick would escalate there
  with a cue no box answers: any enclosure of a slope that is zero
  straddles it. `f64` keeps its old side wherever `Q` is decided, and
  an exact zero takes the side it took.

  **Kind: spelling.** The two sides are one pair of roots, exchanged,
  and the pair is ordered afterwards on the slope at each.

  **Carried as `k_stats::respell(.., "F49")`**, its tie taking the side
  `Q ≤ 0` takes. Its K samples still reach the sink under
  `conic_anchored_root_side`. Not a `decide_flagged` site;
  `LEDGER_FLAGGED_SITES` does not move. Rows: `geom`
  `curves::conic::door_rows::roots_symmetric_about_the_anchor_read_tight_where_its_slope_straddles_zero`
  and `curves::conic::door_rows::a_straddling_slope_encloses_every_members_roots`;
  `sweep` `self_intersection_proves_injectivity::a_cone_cut_out_through_its_base_holds_in_every_placement`
  and `self_intersection_proves_injectivity::a_cone_cut_out_through_its_cap_settles_its_census_in_every_placement`.
- **F50** (added by TOPO's glued-class unit, PR 8550) `class_worst_cell`
  — `topo/src/one_record.rs` `worse`: which of two cells, already read
  off the kept record at one standing (both in band, or both definitely
  off), a class refusal names, read as the difference of their unsigned
  residuals. **No reader rests on the pick**: the class refuses either
  way, at the standing the two share, so the act, its error variant and
  its ladder standing are the same whichever cell is named; the pick
  steers only the cell and margin the refusal's text reports. A tie
  keeps the cell read first.

  **Kind: search.** It words a refusal that is made either way.

  **Carried as `k_stats::steer(.., "F50")`**. Its K samples reach the
  sink under `class_worst_cell`. Not a `decide_flagged` site;
  `LEDGER_FLAGGED_SITES` does not move. Rows: `topo`
  `a_glued_class_is_read_whole`.

- **F51** (added by TOPO's glued-class unit, PR 8550) the class reading's
  three logged predicates, at the run's linear band, all **metres**, and
  the cone arm's gate, **dimensionless**:
  `topo/src/one_record.rs` `worst_cell`, where a class proposed one
  record is read against the record it would keep.
  - `class_cell_on_record`: a moved face's cell against the kept record,
    by `geom_brep::implicit_residual` (a plane's offset on a plane; the
    signed distance to first order near a curved carrier): a vertex; a
    certified edge at every certification sample
    (`topo::attach::edge_sample_residuals`, the one spelling of the edge
    certificate's per-sample residual of a carried edge and, on a plane,
    the re-chart's boundary check of an unvouched side); and a carried
    edge's stored witness, as the certificate reads it. Each certified
    edge is also read whole by the within-band reader as the edge
    certificate reads one operand (`geom_brep::edge_operand`, logged as
    its own `within_band` verdict); where that reader reaches no verdict
    the edge is not decided (`ClassUnread::EdgeUnread`). The gate's
    readings the class does not take are listed at `Body::one_record`.
  - `class_description_on_record`: two planes, the moved face's own
    plane's offset less the kept plane's (the own chart turned where the
    two face apart), affine in the point, read at each vertex and, per
    certified edge, a line at its carrier's two ends, any other kind at
    the larger magnitude of the ends of its range over the edge's cover
    (`topo::edge_cover`, `Cover::range_along`), so it bounds the
    difference on the whole region (its boundary bounds an affine
    function over it); an edge with no cover is not decided
    (`ClassUnread::EdgeUnbounded`). A second spelling of `carrier_eq`'s plane-pair bound
    (`plane_pair_bound`), read over the face's boundary rather than a
    ball: the boundary is the tighter reach, and a ball would read a
    plane pair's tilt at the ball's radius rather than at the face.
  - `class_description_over_region`: two descriptions of one curved
    kind, the displacement's closed-form upper bound between them over
    the ball holding the moved face (its cover's ball,
    `topo::cover::face_cover`, as the face-pair door reads a face), through
    `geom_brep::carrier_eq::displacement_over`. **Margin derivation**,
    each term a length, so the sum is: spheres, `‖c₁ − c₂‖ + |r₁ − r₂|`;
    cylinders, the second axis's offset from the first at the foot `p` of
    the ball's centre on it, plus the axes' chord (`line_tilt`) levered
    at the ball's reach from `p` or from its foot on the first axis,
    whichever is farther, plus `|r₁ − r₂|`; cones, `‖apex₁ − apex₂‖` plus
    the chord and the sine of the half-angles' difference levered at the reach from
    either apex, only where the axes stand within a right angle (below).
    These are `carrier_eq`'s `reading` arms, the same bound
    the face-pair door decides a coincidence on over both faces' ball
    (`carrier_*_reach`). Tori take `TorusDisplacement::upper` (the
    centre separation, the major-radius difference and the axes' chord
    levered at the larger major radius, plus the minor-radius
    difference), which holds at every point of both tori, so it reads no
    ball and needs no shared axis. At `f64` each is the bound to
    rounding; at an enclosure scalar its upper end is certified.
    A pair of two kinds, or a spline or fitted surface, has no bound and
    is not decided: the class refuses `ClassReading::Unread`
    (`ClassUnread::TwoKinds`, `ClassUnread::NoBound`; a face whose ball
    does not read, `ClassUnread::RegionUnread`).
  - `class_cone_axes_acute` (`geom_brep::carrier_eq::displacement_over`):
    the cosine of two cones' axes, `a₁·a₂`, decided Positive at
    `Band::rounding()`. The cone bound measures the axes' tilt as a
    line's chord, `min(‖a₁ − a₂‖, ‖a₁ + a₂‖)`, which is a cone's only
    where the axes stand within a right angle: opposite nappes read 0
    against a true distance of the cone's whole reach. Not Positive (a
    right angle or past it, or the cosine within rounding of 0), the
    pair has no bound and the class refuses `ClassUnread::NoBound`.
    Dimensionless (a cosine of two unit axes), so the band is rounding's,
    not the run's.

  Each decides Zero or not: Zero holds the record; definite or in band
  refuses the class typed (`ClassUnheld`), the input to blame, and no
  reading names a defect. Not `decide_flagged` sites;
  `LEDGER_FLAGGED_SITES` does not move. Rows: `topo`
  `a_glued_class_is_read_whole`, and the curved Booleans of `sweep` and
  `editor-core` whose glue keeps one record.

- **F52** (added by CONIC's quarter-turn unit, PR 9138) `conic_seam_axis`,
  `conic_seam_end` — `geom/src/curves/conic.rs` `Ellipse::seamed_across`,
  which `topo`'s `chord_arc` seams every arc of a section conic by:
  `conic_seam_axis`, on an ellipse held at its centre, whether its stored
  `semi_u` exceeds its `semi_v` (metres), Positive turning the seam a
  quarter onto the minor axis; `conic_seam_end`, the cosine of the arc's
  middle in the seam's frame (dimensionless), Negative taking the
  axis's other end. **No reader rests on either pick**: either axis and
  either end state the ellipse's one point set, and an arc's window is
  read on the carrier it is minted on. What a pick steers is resolution
  (how far from parameter zero the arc's points lie) and which of a
  section's exact restatements an arc is stated as. Both picks read the
  ellipse's stored numbers alone for the axis, so every arc of one
  section takes one axis, and the end is a half turn, exact; at a tie
  either keeps the stored seam, and at `Interval` a straddle is a tie,
  never the hull of two seams.

  **The pick may differ between scalars.** Where an arc's middle lies a
  quarter turn from the seam, its cosine is a rounding at `f64`, read
  definite or tied there, and straddles zero at `Interval`, so the `f64`
  body and the `Interval` body of one build can seam that arc at the
  two ends of one axis: the review of PR 9138 counted 12, 9 and 13 of
  1,152 arcs per fixture, all with the middle exactly a quarter turn
  from the seam, and none in a real split. Each body stays one statement
  per section; no consumer is known to compare a carrier's seam across
  scalars.

  `conic_seam_end`'s margin is a cosine, dimensionless, passed through
  the metres door (`Margin::of`): the class
  `work/onecopy/a-parameter-difference-is-decided-through-the-metres-margin-door.md`
  names, not fixed here.

  **Kind: spelling.** Either seam states the one ellipse. What moves is
  a parameter's name, and an arc's ends are read as points. No shipped
  section reaches the pick today: a plane's ellipse on a wall is held on
  its arc, which no re-seam moves.

  **Carried as `k_stats::respell(.., "F52")`**. Its K samples reach the
  sink under `conic_seam_axis` and `conic_seam_end`. Not a
  `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not move. Rows:
  `topo` `chord_join::seam_rows`; `sweep`
  `self_intersection_proves_injectivity::a_splits_section_is_one_ellipse_through_the_wall_and_one_or_two_arcs_through_a_cap`
  and `self_intersection_proves_injectivity::a_section_seam_is_chosen_without_refusing_at_interval`.

- **F53** (added by BOXFINISH's lane-partings unit, PR 9112)
  `chart_singularity_nearer` — `geom-brep/src/chart_singularity.rs`
  `below`, an exact order of two distances (metres) that chooses what
  to read:
  - the sample kept for a refusal in `sampled_near`;
  - whether a span there is fine enough to stop halving;
  - which steps of a winding-free loop walk are bisected.

  What keeps it off the log is that **no reading's verdict rests on the
  order**. Each candidate is decided on its own logged reading
  (`on_boundary`, `chart_singularity_sampled_clear`,
  `chart_singularity_loop_side`). Another order can change which candidate
  is read, how far a walk refines, and whether the site answers or
  refuses, but never what a reading decides. The stopping rule
  (`below(reach, resolved)`) can settle a span `unclear`, ending
  `Unsettled`, where halving it again might clear it.

  **Which corner is nearest is no pick.** "The nearest is clear, so all
  are" does not follow over a box that cannot say which is nearest: a box
  kept a clear corner and answered that the point is at no vertex, where a
  member is at another. So `place_on_boundary` decides the least of the
  corners' distances (`chart_singularity_at_vertex`). Which corner is at the
  point is then the first whose own distance reads zero, each read inside
  `k_stats::unlogged("F53", ..)`, which need not be the nearest; where none
  does, that reading is on the log, undecided. Row: `geom-brep`
  `chart_singularity::corner_rows`.

  **Kind: search.** Off the boundary is answered only where every span of
  the edge is cleared, and on it at a sample decided zero; a walk's
  winding and area are read on whatever steps it cut.

  Logged, the lanes parted on it: `f64` decides an exact tie of two
  distances Zero, which an enclosure straddles. **Carried as
  `k_stats::steer_at(.., "F53", Band::enclosure_sign())`**, on the band the
  order was always read on, a tie not below. Not a `decide_flagged` site;
  `LEDGER_FLAGGED_SITES` does not move.

- **F54** (added by HELDRECORDS' census-log unit) every verdict
  `geom_brep::curve_pair::meet` takes where the census reads two
  spans' meetings: `topo/src/census/curved.rs` `meet_or_apart_unlogged`,
  topo's one door to `meet` off the log. Tier 3's self-meeting arm
  (`topo/src/loop_crossing.rs`, check 9), check 9's reading of two loops
  of one planar face (`topo/src/validate.rs` `spans_meet`) and the shared
  rim's crossings (`topo/src/rim_wedge.rs`) call it directly; every other
  caller goes through `meet_unlogged`: the census's, which are the curved edge–edge
  reading (`interior_meeting`), which serves pass 5′'s sweep, the
  confirm of a curved edge–edge record, and `curved_overlap`, which ∖
  reads for an unjoined coincidence (`boolean/ops.rs`
  `no_unjoined_coincidence`); the edge-against-boundary reading
  (`meetings`); and the arc interiors (`arc_interiors_meet`). For two
  line edges on different plane records (`topo/src/census.rs`
  `lines_meeting`) the same reading (`segments_meeting`) serves pass 5's
  sweep, the confirm of a record of the two, and the interiors of two
  planar faces (`planar_interiors_meet`). The region door reads two edges
  of its outlines the same way where one is an arc
  (`geom_brep::outline::meet`): what it makes of a crossing is read under
  its own names. Whether two such edges overlap
  along a length (`census.rs` `edges_overlap`: `collinear_overlaps`,
  `line_holds_another_edge`, `line_overlap`) is read under a scope of its
  own, since it takes the pose of the two lines alone
  (`segments_share_a_run`) and the overlap chain where that refuses. Its
  refusal is the escalation that its caller returns, and is forwarded. An
  answer over a box is every member's: a pose that poses a crossing or
  offers no point refuses where some member may share a run
  (`curve_pair::pose`, `Laid::run_left_open`).
  Rows: `topo` `census::segment_fuzz`
  `an_overlaps_reading_logs_its_escalation_and_no_verdict`,
  `a_box_and_its_members_read_one_overlap` and
  `a_box_that_holds_a_run_and_a_crossing_reads_undecided`.

  **What keeps the verdicts off the log**: the meeting's route is the
  scalar's. A closed-form arm's pose polishes its roots and asks which
  piece a root is held on (`pose::Polish::closest`), and a walk asks
  where a step ends and in what order its spans run; at an enclosure
  scalar the polish and the steps land elsewhere than at the `f64`
  witness, so the two lanes ask other questions about one meeting.
  Logged, the `f64` extrude leaf of `cut_cylinder` and of
  `plate_param` records route decisions its `Interval` replay does not
  (`curve_pair_pose_held_one_piece` 24 against 0,
  `curve_pair_walk_span_order` 46 against 16, measured with the census
  run at every finish), and the two vectors part at a finish whose
  census decides nothing differently.

  **`meet` itself keeps its route off the record** (`curve_pair::said`), for
  every caller, and records its answer in place of it, each reading left
  undecided beside it. This door drops the answer with the rest, so what ties a
  box to its witness here is what the reader makes of it. That, and the
  escalations that an answer rests on, are
  `work/attempts/topos-door-to-a-meeting-drops-an-escalation-that-the-answer-rests-on.md`.

  **A refusal's escalations stay on the log.** The scope is
  `k_stats::unlogged_but_escalations`: it
  drops the route's verdicts and marks, and where the meeting refuses
  it forwards every escalation the meeting raised to the enclosing
  frame. `meet` runs at the `Interval` leaf as well as at the witness,
  so a refusal's escalation there is the node's undecided reading,
  which `drive::classify_replay` reads as its cue to bisect, or wholly
  in band as a sliver it names. Dropped with the verdicts (F48's
  `unlogged`), a leaf whose ∖ read a coincidence undecided
  (`curved_overlap`, its typed errors not kept) would read as one that
  decided. Where the meeting decides (`Ok`), the escalations its route
  raised on the way (a piece's clearance read in band, a walk's end)
  were superseded by that decision, as `k_stats::splice_superseded`
  argues, and go with the verdicts: forwarded, they cue the driver to
  refine a node whose every reading decided (measured under the flip:
  `witness_premises_rows::a_flip_on_a_body_with_a_round_hole_is_refused_named`
  certifies no leaf short of its crossing, on 104 such escalations,
  `curve_carrier_piece_clear_by` and `curve_pair_walk_held_end`, all
  from meetings that returned `Ok`).

  **A run beside an end left undecided answers one question of two.**
  That the two share a run is decided whichever way the end is read.
  Whether the run is all of their meeting is not, and
  `Meetings::undecided` says so. The scope is told which its caller asks
  (`MeetingAsked`). The boolean's placement asks for the whole
  (`RecordConfirm::edges_meet`) and refuses without it, and so does tier
  3's arm on two edges of one loop, for which that end may be a second
  place the loop meets itself. For those two the
  escalations are forwarded. For every other caller a run, or a meeting, is the answer,
  and they go. Rows: `topo`
  `a_run_beside_an_undecided_end_is_not_alone`,
  `a_box_over_a_run_beside_an_open_end_cues_the_reader_of_the_whole` and
  `loop_crossing_rows::a_run_beside_an_end_in_band`.

  **A corner's touch is asked of the two carriers, past the edges' ends**
  (`touch_arc.rs` `about`, asked by the census's corners and by the overlap
  door beside a touch that its pass did not find, through `curve_pair::at_an_angle` and
  `curve_pair::carriers_meet`), in a scope of its own on the same terms. The
  route is `meet`'s, and the escalations are forwarded only where neither
  reading decided the point, so that the corner is left unread.

  **What the verdicts steered still reaches the node**:
  1. *A meeting placed on both interiors is a finding* (or confirms a
     record, or is ∖'s coincidence): the finish refuses on it, or the
     record stands, or ∖ refuses, each the node's outcome.
  2. *A refusal* is the meeting's escalations, forwarded, and the
     typed refusal the caller pushes. Where the refusal carries a
     meeting decided before it (`refusal.found`), `interior_meeting`
     keeps that meeting as decided and pushes no refusal, but the
     escalations are forwarded all the same: a node that built can then
     read as undecided to the driver, which bisects it, or refuses it
     as a sliver or at the depth limit. Filed:
     `work/heldrecords/a-census-meeting-decided-before-a-refusal-still-forwards-the-refusals-escalations.md`.
  3. *No meeting* clears the pair. At an enclosure scalar that answer
     holds over the whole box.

  **Why no reader loses by it.** The verdict-diff engine compares the
  witness's verdicts with a leaf's; what the census concludes from a
  meeting reaches both as the node's outcome. The subdivision driver
  reads the escalation log, which holds every escalation of a meeting
  that refused; a meeting that decided drops its route's escalations
  as superseded, which rests on `curve_pair::meet`'s `Ok` meaning every
  meeting it reports is decided (for the two predicates measured above,
  `curve_carrier_piece_clear_by` and `curve_pair_walk_held_end`; the
  general rule is CPAIR's row). For two lines over a box, "no run" is
  every member's, since the pose refuses where one may share a run
  (`curve_pair::no_run_over_a_box_rows`).

  **Tier 3's arm on two edges of one loop** drops a refusal's
  escalations where the refusal is about a point they share alone. Two edges
  leaving one corner stand within the band of each other there on every
  face, and the corner arm reads how they leave it. So where the two
  stand more than the escalation apart everywhere past that stretch
  (`curve_pair::apart_past_ends`, whose own verdicts are off the log
  with the meeting's), or everywhere where they share no point, the
  refusal is no finding, and no answer rests on it. Anywhere else it is
  the finding `LoopSelfMeetingUndecided`, and its escalations stay. A fault of
  the kernel's own is never settled by where the two stand.

  **A face's edge against a shared rim** (`topo/src/rim_wedge.rs`
  `crossings`) reads the same way, and declares no end the two share: a
  refusal of two that stand apart everywhere is no finding, and one about
  an end of the edge that lies on the rim is never passed over. What the
  meetings steer is on the
  log: each is a cut of the rim, and whether two cuts are one place, which
  place comes first and what each face holds of a piece between two are read
  under names of their own. So a leaf with a cut its witness lacks parts from it there.

  The margins and their dimensions are `curve_pair`'s own rows.
  **Carried as `k_stats::unlogged_but_escalations("F54", ..)`** where
  the question asked is left open and the reader rests an answer on it. Not
  a `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not move. Rows:
  `topo` `census::curved::tests::the_census_reads_a_curved_meeting_off_the_log`
  and `an_undecided_meeting_reaches_the_log_as_an_escalation`, and
  `loop_crossing_rows::a_corners_two_arcs_meeting_again_at_interval`;
  `geom-core` `k_stats::tests::a_route_scope_forwards_a_refusals_escalations_and_drops_its_verdicts`;
  `editor-core` `witness_premises_rows`.

  **Kind: answer.** What the route comes to is handed on, and not the way
  there: a meeting is every member's, and one left open hands on its
  escalations.

- **F55** (added by HELDRECORDS' one-foot-parity unit, on SCALAR's
  ground) every verdict the one foot's search takes:
  `geom/src/curves/one_foot.rs` `search`, its bracket read under
  `k_stats::unlogged_but_escalations`. At a scalar whose comparisons
  are proofs the bracket is proved (`proved`: `curve_foot_bracket`,
  `curve_foot_held_end`); at `f64` it is posed (`posed`:
  `curve_foot_held_end`, `curve_foot_band_end`). Its one caller in the
  kernel is `Curve3::search_foot`, the one assembly every foot on a
  carrier takes. **And, of a foot that is a place to read on from, the
  admission too** (`geom/src/curves/on_carrier.rs` `Curve3::settle`,
  under every `Foot`, and `Curve3::seek_foot`): `curve_foot_on`, and
  `curve_foot_lift_slope` at a dual.

  **What keeps the verdicts off the log**: they are the scalar's route.
  Logged, the bracket parts the two lanes' vectors at every foot an
  `Interval` replay settles: on `cut_cylinder` the replay recorded
  `curve_foot_bracket` 123 times and the witness never, and
  `curve_foot_held_end` 6 against 2
  (`work/heldrecords/the-one-foot-bracket-is-proved-at-the-replay-alone-so-cut-cylinders-vectors-part.md`,
  since #9203). The admission parts them too: a point scalar can admit a
  foot where a box holds the interval's end, or proves no enclosure, and
  `cut_cylinder`'s `Assemble` node held 304 `curve_foot_on` at `f64` and
  136 at a box of no width.

  **No reader rests on an admission it cannot see.** What a foot is for
  decides which door gives it:
  - `Curve3::settle_foot` is the foot as the answer, for a caller that
    stores the parameter or refuses without one (`SplineFoot`). It is one
    question of the reader door, `curve_foot_found`, the search and the
    admission inside it: Zero on the record where a foot was found, and
    where none was its escalation, or no record and a typed refusal.
  - `Foot` (`Curve3::foot`, `Curve3::foot_within`) is a place, which holds
    what holds its parameter. `Foot::on_carrier` never answers On at a seed
    that nothing admitted (`curve_carrier_unadmitted`), under
    `curve_carrier_on`. `Foot::gap` is an upper bound on the distance at
    any parameter, admitted or not, and no lower one, so a ranking takes it
    for the branch it picks and proves the others farther off with no foot
    (`Curve3::clear_by_or`, read by `topo/src/offset_derive.rs`
    `nearer`). `Foot::seed` certifies nothing.
  - `Curve3::seek_foot` gives a place (`Sought`, whose parameter is had
    only inside a reading) for a caller that has another and whose
    own rows decide at either (F66).

  **The escalations.** The scope is given "the search shows no foot"
  (`FootSearch::Unproved`, `FootSearch::Farthest`), and forwards there
  any escalation the route left live. **None is left today**: the route
  supersedes the record of each attempt that proves no bracket
  (`k_stats::splice_superseded`, #9203's, on SCALAR's ground), and the
  one that a farthest point keeps, its bracket's, is decided. So the
  refusal clause is a guard for a future route that leaves one live
  (F54's lesson from PR 8751's review). Measured by PR 9322's review: 0
  escalations at the boundary over 476,487 searches, 4,442 of them
  refusals. Where it shows a foot or an end (`Root`, `End`), every
  record the route keeps is a decided `Ok` (a proved bracket, a proved
  or band-decided held end, a band-decided end). Which way the residual
  falls through a proved bracket (`falls`) is read into that bracket's
  record. It follows a proved negative product, whose ends are decided,
  and a bracket about the bisected root that is read not to fall is
  superseded for the first one.

  An admission the band left undecided is dropped with the place it would
  have given. `Foot::on_carrier` ends undecided on it where the gap there is
  no answer, and `seek_foot` hands on a dual's undecided slope, which its
  caller refuses on.

  **Why no reader loses by it.** The verdict-diff engine compares what is
  read at the foot, which both lanes record. A refused search costs
  the subdivision driver no cue, and not because of the forward: each
  caller escalates or decides on its own. `Foot::gap_reading`
  (`geom/src/curves/on_carrier.rs`) refuses an unadmitted foot under
  `curve_carrier_unadmitted`, and `pair_section` keeps its witness and
  lets `foot_along` decide.

  **No row reaches the forwarding arm.** A mutant reading the search
  under plain `unlogged` stays green on every row, and no row can go red
  on it until a route leaves an escalation live; the unit row pins the
  verdicts' half alone.

  The margins and their dimensions are the route's own rows.
  **Carried as `k_stats::unlogged_but_escalations("F55", .., ..)`** in
  `search` and `seek_foot`, and as `k_stats::unlogged("F55", ..)` in
  `settle`. The K samples reach the sink from each.
  Not a `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not move.
  Rows: `geom` `curves::one_foot::rows::the_searchs_route_is_off_the_verdict_log`
  and `curves::on_carrier::rows::a_foot_sought_as_a_place_records_nothing_and_one_asked_for_that_it_was_found`;
  `editor-core` `witness_premises_rows`.

  **Kind: search.** The place is one to read from, and whether the point
  stands on the carrier there is its caller's question. Two feet that were
  both found, and that a box does not tell apart, are one with a reach over
  both (F32). *Not yet* where only one was found: the search starts at the
  middle of the box's seed, or at a conic's own angle for the box, and a
  member's own start can lead to another branch within the zero of it, which
  nothing says
  (`work/leafrecord/a-search-over-a-box-starts-at-one-place-and-a-members-can-lead-to-another-branch.md`).

- **F56** (added by SECTARMS' one image function, PR 7537)
  `geom-brep/src/ssi/certify.rs` `image_miss`, under
  `ssi_wall_image_miss`: a wall image's largest miss of its foot path,
  sampled midway between its feet, in metres, where the image has
  already refused as one no knot refines (`carrier_image`'s
  `ImageRefusal::Miss`). One that ran out of rounds or knots is refused by
  that cap, and its miss is not read.
  A length, so `Margin::of` would fit it dimensionally. What keeps it
  off the logged doors is WHAT it decides, F21's shape:
  - It states nothing. The image is refused whatever the reading says.
  - It only names the refusal: `SsiError::CertificateLimb` (limb
    `ImageMiss`) where the reading decides, past the band or within it,
    and `SsiError::CertificateEscalated` in the band.
  - Logged, it would put a verdict, or in band an escalation, beside
    the refusal, and under limb 2's own name (`ssi_hull_value_chart`,
    which it carried before) a reader of the certificate's predicates
    would count an `f64` sample of the image as limb 2's reading.

  **Carried as `k_stats::check_unlogged(.., "F56")`**, the door F21
  uses, read at `f64` (the sample is an `f64` reading; it enters no
  `T`). Not a `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not
  move. Row: `geom-brep`
  `ssi::certify::tests::a_wall_images_miss_and_standoff_readings_are_off_the_log`.

- **F57** (added by SECTARMS' one image function, PR 7537)
  `geom-brep/src/ssi/certify.rs` `off_wall`, under
  `ssi_wall_image_off_wall`: a carrier point's distance from its foot
  on the wall, in metres, as the image's path, its entry and its
  standoff read it (`carrier_image`'s `follow`, `entry`, `off_at` and
  `standoff`). A length, so `Margin::of` would fit it dimensionally.
  What keeps it off the logged doors is WHAT it decides: it steers.
  - Decided past the band, the image refuses as `OffWall`, a refusal
    the image hands out; no number refuses the same way.
  - Zero, or in the band, the path goes on: the foot is taken as on the
    wall, and limb 1 decides the image's feet again on the
    certificate's own predicate (`ssi_on_locus_foot`), which stays on
    the log. A node keeps limb 1's reading, not the path's.
  - Logged, an in-band reading would leave an escalation where the
    path went on and limb 1 later answered, and under limb 1's own
    name (which it carried before) it would count an `f64` sample of
    the path as limb 1's reading.

  **Carried as `k_stats::check_unlogged(.., "F57")`**, read at `f64`
  (the distance is the best iterate's, an `f64` reading; it enters no
  `T`). Not a `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not
  move. Row: as F56's.

- **F58** (added by SECTARMS' side approach in band)
  `geom-brep/src/pair_section/spline_implicit/sides.rs` `steers_past`,
  under `spline_sweep_excluded`: a floor in metres on the distance from
  the partner over a stretch of a side of the wall, or at its middle
  point. A length, so `Margin::of` fits it dimensionally. What keeps it
  off the logged doors is WHAT it decides: it chooses where a side is cut.
  - Past the band, the stretch is kept as it stands. Otherwise it is
    halved, or the cut stops at its middle point.
  - No answer rests on it. Every reading the cut ends on is decided
    again on the log, by the sweep's own decision and under its name
    (`past_the_band`, `in_band`): each kept stretch before the empty
    stands, and the point the cut stopped at before the pose escalates.
  - Logged, a wide stretch's in-band reading would leave an escalation
    where its halves were each decided past the band.

  **Carried as `k_stats::check_unlogged(.., "F58")`**, read at `f64`'s
  certification arithmetic. Not a `decide_flagged` site;
  `LEDGER_FLAGGED_SITES` does not move. Row: `geom-brep`
  `pair_section::spline_implicit::side_rows::the_sides_are_decided_on_the_log_and_cut_off_it`.

- **F59** (added by BOXFINISH's ring reader)
  `topo/src/pcurves_rings.rs` `reference_point`: the azimuth's lever at
  each of a ring's sampled points, under `ring_place_arm`, in metres.
  It ranks the points and picks the one a ring is placed by. What keeps
  it off the logged doors is that no answer rests on the pick: two loops
  of a face do not cross, though they may touch, so every point of a ring
  is placed by the same shift (the module's docs). The pick decides only
  whether the reading that follows settles, and that reading decides its
  own arms inside the question `ring_place_side`, whose answer the log
  holds. Logged, a sample beside a pole whose lever is in band would leave
  an escalation on a ring that was placed. **Carried as `k_stats::unlogged("F59", ..)`**. Not a
  `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not move. Row:
  `topo` `pcurves::rings::tests::picking_a_rings_point_leaves_nothing_on_the_log`.

  **Kind: search.** Any point of the ring serves, and the ring is placed
  by it on the log.

- **F60** (added by EMBED's square-surface units) `OnSurfaceRead::SquareArm`:
  `geom-brep/src/curve_pair/on_surface.rs` `SurfaceCurve::square`, a
  `k_stats::steer`: which surface along a parallel an edge is read
  across, the sphere about the axis that is square to the face there, or
  the parallel's own plane where the face's normals climb out of it by
  less than one in `LEVEL` of their run. A difference of two sines, no
  length, read on its sign alone, so `Margin::sign_of` fits it. What
  keeps it off the logged doors is that **no outcome is a reading, only
  which surface an edge is read across**:
  - The sphere touches the normals all along the parallel at every slope
    but zero, and leaves an edge `m` off the face by `m²/2P`, `P` its
    radius. The plane leaves `m/LEVEL` at most, which the meeting's reach
    holds. **The plane is sound on a premise**: that `m/LEVEL` is under
    the band's top, so that it misses no edge whose foot meets the
    parallel, where no meeting would carry the reach. A body at rest
    holds it (`LEVEL`'s docs say by what).
  - The crossing on either is decided on the log by the crossing reading's
    own rows, and its section on the caller's.
  - A tie takes the sphere. An enclosure that straddles holds the climb
    near a `LEVEL`th of the run, so far from zero, where the sphere's
    radius is within about `LEVEL` of the parallel's.

  **Kind: search.** The crossing is decided on either surface, and what
  the plane leaves of the edge's stand is in the reach that the meeting
  hands on, so each member's meeting lies in it.

  Not a `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not move. Rows:
  `topo`
  `torus_region::crest_leg_rows::at_the_border_between_the_plane_and_the_sphere_no_station_is_lost`
  and `ruled_region::cone_stand_rows::at_the_border_between_the_plane_and_the_sphere_no_station_is_lost`.

- **F77** (added by SCALAR's one-meeting unit)
  `geom-brep/src/curve_face/store.rs` `Stored::part_about`, under the
  `curve_face_end_run_at` as `Stored::until` asks it: how far along its
  span a crossing is read against the face's trim. A point's distance from
  the face's surface, in metres. What keeps the readings off the logged
  doors is that **no outcome is a reading, only the part's length**, and
  that no answer rests on that length: the argument is in the function's
  doc.
  - What the part holds is asked on the log: each member of the trim, and
    `until` again on the way to each meeting found.
  - Logged, a box whose members leave the surface at different places
    would leave an escalation at a step that parts them, where every member
    reads the same side of the trim.
  - Nor are they samples of the K statistics, which want the margins that
    the model drives toward zero. The doubling sets how near the band its
    last points fall and, by the model's size over the band, how many it
    asks.
  - The length still reaches the log. The margin that answers
    `EdgePairPose::StandsApart` holds half the overlap of the part with a
    trim edge, so the answer or its escalation can turn on it, and a longer part
    asks `bool_touch_edge_clear` of a member that a shorter one prunes. So
    a leaf may escalate or part by where an end lands, and no side moves
    (`work/scalar/a-crossings-record-turns-on-how-far-its-edge-runs.md`).

  **Carried as `k_stats::trial(.., "F77", ..)`**, which drops all five of the node's
  records: `k_stats::detached` inside it the verdicts, the escalations, the
  marks and the K samples, and `sym::trial` the symbolic layer's, its
  decision logs among them, which `detached` alone leaves standing. Only
  which point is the end comes out of it. Not a `decide_flagged` site; `LEDGER_FLAGGED_SITES`
  does not move. Rows: `topo` `boolean::face_reading::face_reading_rows`
  `a_crossing_clear_of_the_trim_over_a_box_leaves_nothing_undecided`,
  `an_edge_in_band_at_a_curves_second_crossing_does_not_refuse_its_first`,
  and, for a meeting that the part holds and `until` drops,
  `a_dip_the_doubled_points_step_over_is_told_by_the_way_there`. That
  nothing is left on the record: `geom-brep`
  `curve_face::rows::choosing_a_crossings_part_leaves_no_record`, and over
  documents `editor-core`'s `revalue_corpus::revalue_boss_union` and
  `revalue_plate_param` (slow set).

  **Kind: search.** How long the part is steers what is read of the trim,
  and each reading of it is on the log.

- **F61** (added by BOXES' axis-key unit) `topo/src/separating.rs`
  `face_axes`, under `bool_pair_same_axis`: the sine between two
  candidate axes, levered at the diameter of a ball about the faces they
  were read off (metres: how far reading one for the other moves the gap
  of two points there). A length, so `Margin::levered` fits it
  dimensionally. What keeps it off the logged doors is WHAT it decides:
  which directions are read.
  - Zero, the later axis is dropped. Otherwise both are kept.
  - It can move an answer one way only. A pair is apart on a gap decided
    on the log along an axis read (`bool_pair_gap`), so a merge parts
    nothing; a pair the dropped axis parts by less than ε past the band
    can read "not apart", the caller's conservative verdict.
  - Logged, an undecided pair of directions over a wide box would hand
    the driver a cue, where both axes are read and the gaps decide.
  - **An operand pair's whole axis set leaves no verdict either**
    (`OperandAxes::of`, through `k_stats::unlogged_but_escalations`): it is
    read once and shared, so on the log its normals' readings
    (`SeparatingRead::Normal`) would stand with the first pair to ask,
    which may be a clear one that leaves nothing (F71). They say which
    directions are proposed. A normal the band did not read keeps its
    escalation: a narrower box may offer that direction.

  It is not `k_stats::steer`'s: that door reads a sign, and the levered
  sine less ε is no zero of the symbolic tier, so a leaf over a wide box
  would keep two axes its witness merges. **Carried as
  `k_stats::check_unlogged(.., "F61")` inside `k_stats::unlogged("F61",
  ..)`**, so an undecided sine reaches no attempt around the merge
  either. Not a `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not
  move. Rows: `topo` `separating::tests`,
  `the_axes_of_a_turned_pair_are_the_same_at_every_scalar`,
  `the_merge_reads_the_tilt_at_the_reach_against_the_kept_axes`,
  `a_leafs_box_of_turns_reads_the_axes_its_witness_does` and
  `a_wide_box_keeps_axes_its_witness_merges`.

  **Kind: answer.** The axes are the answer, and a pair is parted along one
  by a gap decided on the log. An axis is left out only where it is decided
  one direction with another that is kept.

- **F62** (added by REACHHOLD's line in a curved wall)
  `pm_census_ef_wall_over` — `topo/src/census.rs` `wall_beside`: which
  of the two ways a curved face runs off a line edge lying in it the
  edge's wall leans over, `side·sheet`, the cosine of two unit
  directions square to the line. It chooses which of the face's two runs
  bounds how far the wall and the face are read together: the run on the
  side it leans over, or the lesser of the two where the cosine is in
  band or below it.
  - What keeps it off the logged doors is that **no verdict rests on the
    choice**. The lesser run bounds the wall's side whichever that is,
    and the lean and the parting read over the run chosen are each
    decided on the log (`pm_census_ef_wall_side`,
    `pm_census_ef_wall_parts`).
  - At a tie the wall stands square to the face to within the band, so
    its lean is a whole one, and the lean is decided at either run that
    is itself past the band.
  - Logged, an undecided cosine left an escalation where the lean it led
    to was decided.

  **Kind: search.** Where the side is not told, the face's run is read
  as at least the lesser and at most the greater of the two, which holds
  whichever side a member's wall leans over; the lean and the parting
  are then decided on the log. This is argued and has no row that can go red:
  `topo`'s census rows pass with the pick forced every way, so no drawn pose
  tells its candidates apart.

  **Carried as `k_stats::steer_at(.., "F62", band)`**, the census's own
  band, its tie taking the lesser run. Its K samples reach the sink
  under `pm_census_ef_wall_over`. Not a `decide_flagged` site;
  `LEDGER_FLAGGED_SITES` does not move.
- **F63** (added by SCALAR's volume-tolerance unit)
  `topo/src/props/settle.rs` `probe_reads`: whether a narrower enclosure
  could hold a claim on a volume, whether one could fail it, and whether a
  containment is wide enough for any volume to clear both its ends, each
  under the claim's own name and each a volume read for its sign alone.
  They steer the walk and settle no claim: a claim holds or fails by the
  two readings `relation_step` logs (`V_hi + δ` and `V_lo − δ` against the
  bound), and these say only whether to refine again. Read as could not,
  they end the walk in `MassPropsError::Undetermined`, a refusal the log's
  own two readings show undecided. `Claim::holds_at` asks the same way
  whether that refusal's told tolerance or range would hold, typed back.
  Logged, they put two more questions a
  round under a name that asked one. **Carried as
  `k_stats::unlogged("F63", ..)`**. Not a `decide_flagged` site;
  `LEDGER_FLAGGED_SITES` does not move. Row: `topo`
  `props::settle::tests::what_steers_the_walk_leaves_nothing_on_the_log`.

  **Kind: search.** The claim is settled by the two readings on the log.

- **F64** (added by the reading of two spline faces)
  `geom_brep::OneNetRead::Support` — `geom-brep/src/one_net.rs`
  `hull_clearance`: which control point of a patch bounds the direction a
  point is parted from it along, and which few of them bear the next
  direction (`nearest`), and whether a span is halved to read it closer
  (`Piece::clearance`). A length, or a product of up to four, so no one
  dimension fits it.
  - What keeps it off the logged doors is that **every direction gives a
    true lower bound** of the point's distance from the patch, read over
    every control point whichever was named. So the choice moves only how
    close the bound comes, and a poor one leaves a pair undecided. It never
    parts one.
  - Candidates tie by construction (the points that bear a foot, a flat
    piece's quarters), so each choice asks for a gain of more than a share
    of the size it is read against (`GAIN`, `LESS`), never for the sign of a
    difference that is zero but for rounding. Row:
    `one_net::rows::no_choice_reads_a_tie_by_its_rounding`.
  - The clearance itself is decided on the log
    (`OneNetRead::OffPatch`).
  - Logged, an undecided order of two control points would leave an
    escalation where the clearance it led to was decided.

  **Kind: search.** The bound is the least over every control point, for
  any direction, so it is a lower bound at each member whatever
  direction its own search takes.

  **Carried as `k_stats::steer(.., "F64")`**. Not a `decide_flagged`
  site; `LEDGER_FLAGGED_SITES` does not move. Row: `geom-brep`
  `one_net::rows::a_points_clearance_is_under_its_distance`.
- **F65** (added by SCALAR's planar loop reader)
  `topo/src/loop_winding/turn.rs`, four choices of the reader of a
  loop's turn, each for its sign alone: where the search for a point goes,
  and which of the points found are held to the reading
  (`LoopTurnRead::Search`, the difference of two distances, or an angle
  less half a turn), whether a piece of a curved edge
  is cut again (`LoopTurnRead::Piece`, a clearance less ε or a length less a
  share of it), which pair of edges a refusal names (`LoopTurnRead::Nearer`,
  the difference of two distances), and which piece count an area is
  read at (`LoopTurnRead::EnclosureRefine`, an area less an area). What
  keeps them off the logged doors is that no answer rests on one. A
  point found is read by `LoopTurnRead::Clearance` and
  `LoopTurnRead::Winding`, however it was found. The pieces kept are held
  to ε together by `LoopTurnRead::Clearance`; every count's enclosure
  holds the one area, which `LoopTurnRead::Area` decides; and any pair is
  a true pair, whose distance `LoopTurnRead::Gap` reads.
  Logged, a wide piece would leave an escalation beside a turn that its
  halves read.

  **Kind: search.** A point, a piece count and an area's enclosure are
  each decided on their own afterwards, for every member; a pair named
  words a refusal.
  **Carried as `k_stats::steer(.., "F65")`**. Not a
  `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not move. Row:
  `topo` `loop_winding::turn_rows::the_record_holds_the_turn_once`.

- **F66** (added by ATTEMPTS' foot unit)
  `geom-brep/src/pair_section.rs` `CarriedComponent::polished`, under
  `section_site_foot_window`: whether every candidate the settled foot and
  the witness allow stands within the pad and the band's escalation of each
  other, in metres. It picks which of two places a site is read at, the
  witness or the foot settled from it. What keeps it off the logged doors is
  that **no outcome is a reading**: `foot_along` reads either place alike,
  deciding zero the arc from it to the site's orthogonal foot, lengthened by
  the reach that place was handed on with (`section_site_foot_along`), or
  that the site stands past an end. So a pick moves the site by less than
  the band's zero, or costs an escalation. Logged, it is on one lane's
  record alone wherever one lane settles a foot and the other does not, and
  an undecided one is an escalation beside an answer that does not rest on
  it.

  **Kind: search.** The place kept is decided within the zero of the
  site's foot by `foot_along`, for every candidate in its reach. Where
  the box does not tell the pick, the foot and the witness stand about
  the pad and the escalation apart, so the witness does not read zero
  and the site refuses.
  **Carried as `k_stats::steer(.., "F66")`**, its tie keeping the
  witness. Its margin is the window less how far the two stand apart, less
  both places' reaches summed and rounded up (`Margin::less_reach_in`). Not
  a `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not move.

- **F67** (added by BOXFINISH's foot-reading unit)
  `geom-brep/src/curve_pair/span.rs` `Span::witness_params`: a foot's
  place on its span (`Span::place_param`: its chord to each end, then its
  side of each, in metres), which chooses the points a shared run is read
  at. Lengths, so their margins fit dimensionally. What keeps them off the
  logged doors is WHAT they decide.
  - Decided, the place adds two points or none. Each point is read on both
    spans on the log, and a run is one read inside both.
  - Undecided, it adds none, and **its escalation is handed on**: another
    member may add two, so the record rests on it. The answer does not,
    since an overlap no point is found in refuses by its ends.
  - Every foot is placed before a point is read, though the points are read
    only up to the first inside both spans. So a foot whose points come after
    that one leaves its escalation where the record no longer rests on it: a
    leaf refused that need not be, never one taken.
  - Logged, a chord that is an identity at the pair's own reading of an end
    and none at the foot would be a verdict at `f64` and nothing over a box.

  **Carried as `k_stats::unlogged_but_escalations("F67", ..)`**. Not a
  `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not move. Rows:
  `geom-brep` `a_witness_is_taken_from_a_foot_inside_its_span` and
  `a_foot_gives_the_same_witnesses_in_every_lane`. Two spans of one spline are
  its one caller: two lines and two conics are read by their overlap's length
  (`curve_pair/runs_along.rs`).

  **Kind: search.** Each point is read on both spans on the log, and a
  place left open hands on its escalation.

- **F68** (added by SECTARMS' cut beside a loft's knot)
  `contact_row_span_kept` — `geom-brep/src/contact.rs` `kept`: whether a
  stretch of a knot span at an end of a shared row's edge is read for
  itself, `length − ε`, metres, the length bounded from above by the
  row's greatest speed over the span. Below zero the stretch is left out
  (or its span is read from the knot); anything else reads it.
  - What keeps it off the logged doors is that **no verdict rests on the
    choice**. A stretch that is read adds a piece whose every reading is
    decided on the log. One left out is no longer than ε, so whatever it
    could hide (a turn, a contact) lies within ε of the edge's end, which
    is a vertex and is read as one.
  - That the edge runs past the band at all is decided on the log
    (`contact_row_span`), so no edge is left with nothing read.
  - Logged, a plane a few ε from a loft's knot refused on the length of
    the sliver it left, which is no fact about the solid.

  **Kind: search.** A tie reads the stretch, so a box reads all that any
  of its members does, and what it answers holds of each.

  **Carried as `k_stats::steer(.., "F68")`**, its tie reading the
  stretch. Its K samples reach the sink under `contact_row_span_kept`. Not
  a `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not move.

- **F69** (added by PERF's own-pairs unit)
  `topo/src/census.rs` `OwnPairs`: the pair sweeps (`sweep_pairs`) over
  the pairs of cells inside one arrival of a `⊔`. Every row keeps its own
  dimension. What this row argues is why the search is off the log:
  - How many arrivals it reads is the scalar's. `f64` reads a part once
    for all its copies, and a box scalar reads every copy
    (`finish::Parts::shared`), so on the log the two lanes would part and
    the drive would refuse good leaves.
  - What it holds off is only what a pair decided clear leaves off the log
    anyway (F71). An arrival with a pair that stands, is unread or
    escalated is not clean, and the sweeps read its pairs in place, on the
    log, at every copy. So
    a box leaf that cannot decide an own pair still hands the driver its
    escalation, and a lane that called clean what the other did not still
    parts from it.
  - A box scalar's definite verdict holds at every point of its box, the
    witness's among them, so where both lanes call an arrival clean they
    decided its pairs alike. This is up to the rounding of a placement:
    the first copy is the one read, and a gap within an ulp or so of a
    band's edge can be decided differently where another copy stands.

  **Carried by two things.** Each pair's decisions are held off by the
  bracket that `census/pair_reads.rs` `PairReads::pair` opens for it. The
  candidates that the box queries mark between pairs are held off by
  `k_stats::unlogged("F69", ..)` around the whole search. Not a
  `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not move. Rows:
  `topo` `census::own_pairs_rows::the_gates_log_is_one_at_f64_and_interval`,
  its twin at `Sym`, and
  `editor-core/tests/onehome_switch_parity_interval.rs`.

  **Kind: answer.** That an arrival is clean is the answer, and it is given
  only where every pair in it is decided clear, which holds at each
  member. Any other arrival is read in place, on the log.

- **F70** (added by ONEROUND's cone run) `EndRunRead::Apex` —
  `geom-brep/src/curve_face/carrier_distance.rs` `ConeLine::run`: the
  height of a run's end over the plane through a cone's apex square to
  its axis, in metres. It chooses how a line's run on the cone is read:
  as one stretch where both ends stand past the band to one side, and
  split where the line crosses the plane everywhere else.
  - What keeps it off the logged doors is that **either reading is
    sound for every run it is taken on**, so the choice never turns on
    against off. The split reads any run, its crossing and each side of
    it, and a run with both ends to one side has no crossing to miss. What
    either way answers is on the log (`EndRunRead::Throughout`), and where
    neither answers, what it read (`EndRunRead::At`, `EndRunRead::Nearest`,
    `EndRunRead::Run`).
  - Whether a run is answered can turn on it. The split reads the root's
    own point, which one stretch takes as held on the cone, and over an
    enclosure of a line near level with the plane it encloses the crossing
    widely; and rounding parts the two at the edge of a band.
  - A tie, a height in the band included, takes the split.
  - Logged, an undecided height would leave an escalation on every run
    from a cone's apex, where the split then decides the run.

  **Kind: search.** Either way states whether one run stays on the cone
  or leaves it, each reading decided, so the two cannot answer against
  each other.

  **Carried as `k_stats::steer_at(.., "F70", band)`**. Not a
  `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not move. Rows:
  `geom-brep` `curve_face::cone_run_rows`,
  `a_run_through_the_apex_is_read_on_both_nappes`,
  `a_run_beside_the_apex_is_read_by_how_far_it_stands_off` and
  `a_run_on_a_cone_answers_at_interval`.

- **F71** (added by BOXFINISH's clear candidates) every verdict and mark
  a search takes in reading one candidate its box query handed it, where
  the candidate is decided clear: the census's pair passes, its
  backstop's face pairs, and its solid pairs where the box gate alone parts
  them (`topo/src/census.rs`), the coincident-edge readings
  a cut asks, check 9's ring pairs (`topo/src/validate.rs`), and the pairs
  of one loop's edges (`topo/src/loop_crossing.rs`). Each
  margin is a row of its own above, and still reaches the K stream. What
  takes them off the log is WHAT the answer is.
  - The box query passes a pair by without a word. A pair it hands on and
    the pass then decides clear is the same answer, found later.
  - Which pairs it hands on depends on the parameter box's width by
    construction, so a clear pair's verdicts would be rows a wide leaf has
    and its `f64` witness cannot.
  - Over a leaf, clear is decided for every member. A pair clear at the
    witness and not at some member is undecided or not clear over the leaf,
    so it stays on the leaf's record.
  - A pair that stands opens its verdicts with its name, which the
    certificate compares. So a pair that stands in one run and is clear in
    the other is a question that turned, and it is named as one.
  - **The Boolean's searches, and the blend's reach, steer what is built.**
    There a candidate is clear only where the build does with it what it
    does with one the boxes pass by, which is nothing
    (`topo/src/boolean/`, `topo/src/separation.rs`, `topo/src/stands.rs`,
    `sweep/src/blend/reach.rs`). **One clear candidate leaves a fact**: a pair
    on one carrier whose faces are shown apart is held as one
    (`GluedPair::parted`), and glues nothing. Its two readers, the operand
    gate and the carrier-identity rung (`topo/src/boolean/reduce.rs`), ask
    for it only of a face, or of an edge of one, whose box meets the other
    face's. So a run whose boxes pass the pair by lacks the fact and has no
    ask for it. Were an edge's box to meet the face where its own face's does
    not, that run would read the edge by value, and its record would say so.
  - **A pair that stands at the witness and over a leaf is asked at every
    member, or it does not matter that it is not.** The records agree on
    its name, and a member whose boxes pass it by is certified unread. So
    a search's yes says that two cells touch, within its boxes' pad, or
    what follows from it comes to the same as not asking.
    *Not yet* shown at three searches that name a pair on its carriers
    (`work/attempts/a-search-names-a-pair-on-its-carriers-alone-so-a-certified-leaf-holds-members-never-asked.md`).
  - **A reading several candidates share is on the record once**, with the
    first of them that the record keeps (`topo/src/kept_reading.rs`,
    `k_stats::leave_once`): a held section, a copy moved into another's
    frame, a face's sheet. One dropped with a clear candidate is left again
    by the next that rests on it. What it left undecided is each asker's: none
    of them is clear.
  - A pair no reading decided says so in its name. Unread over a leaf and
    not at the witness, it splits the leaf, as an escalation does. A reading
    that refused, or was never built, reaches the name as `None`
    (`k_stats::screen_candidate`), and is never folded into "not clear".

  **Carried as `k_stats::read_candidate`**, which keeps the record wherever
  the pass does not answer `CandidateRead::Clear` or an escalation was
  recorded. Not a
  `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not move. Rows:
  `topo` `census::standing_rows`; `geom-core`
  `k_stats::tests::a_clear_candidate_leaves_no_record_and_any_other_stays_whole`;
  `editor-core`
  `a_gather_records_its_gate_once_at_every_taker::a_wide_leaf_keeps_the_witness_record_past_the_pairs_its_boxes_let_through`;
  `topo` `m5_pr8_bvh_diff::results_bit_equal_realized_vs_idealized` (the
  sweep reading every pair leaves the record of the sweep reading the
  tree's).

  **Kind: answer.** That a pair is clear is decided at every member. One
  that is not decided clear is no finding either: its name says so, and the
  record of the pair is kept.

- **F72** (added by ONECOPY's easy-rows unit)
  `geom_brep::SectionChoice` — `geom-brep/src/pair_section.rs`: what
  steers the listing of a closed-form section's components against the
  region, and one label.
  - `Listing` (`cylinders::placement`) and `CircleReach` (`intersect.rs`
    `cone_cylinder_section`), each a length on the run's band: a component
    is dropped where it is clear of the region by more than the band's
    escalation, and listed otherwise.
  - `GeneratorSpan` (`plane_cone.rs`), a length less the band's escalation:
    a ray from a cone's apex is left out where the region holds no more
    than that of it at any member, and listed otherwise.
  - `OpenArc` (`conic_arc.rs` `arc_over`), a branch's depth in the region
    and its window's length, each read with the region padded by three of
    the band's escalations and less one of them: a branch is left out only
    where every member's is clear of the region, and listed otherwise.

  **Kind: search.** A component is left out only where every member's is
  clear of the region, and one listed past the region is on both surfaces
  all the same, and is flagged cut. So a box lists all that any of its
  members does. It can list an apex's node and rays where a member whose
  region misses the apex lists the same two lines cut: a site on either is
  decided against both ends of its ray.

  Logged, an undecided pick would leave an escalation beside a section that
  was read. **Carried as `k_stats::steer_at(.., "F72", band)`** for the
  first two and `k_stats::steer(.., "F72")` for the last two. Not a
  `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not move.

  Three that stood here are decisions, on the log under
  `geom_brep::RulingRead`: which way an apex's second ruling turns
  (`ApexTurn`), which of the two rulings an arc ends along (`ApexRuling`)
  and which nappe it is on (`ApexNappe`). What an arc's end is named by
  differs with each.

- **F73** (added by ONECOPY's easy-rows unit)
  `geom_brep::PointOrder::Coordinate` — `geom-brep/src/props/mod.rs`
  `first_by_coordinates`: which of two stored points comes first by its
  coordinates in turn, each difference read for its sign alone. It picks
  the vertex that a shell is read about and the point that a torus loop
  is read from. An order an enclosure leaves open is handed back as `None`,
  and the reader then picks by its own rule. Logged, it would leave an
  escalation there beside a volume.
  - *A shell's vertex.* Either gives one volume: every loop is closed
    through its vertices' stored points, so a closed shell's vector areas
    sum to zero (`crates/geom-brep/README.md`
    `[geom-brep.face-anchored.closed]`).
  - *A torus loop's point.* Either gives one number on a loop on its torus.
    *Not yet* off it: there the two part by about the stand-off times the
    area, until the face reads its strip
    (`work/nearpoint/a-torus-face-off-its-surface-reads-each-loop-without-a-strip.md`).

  **Carried as
  `k_stats::unlogged("F73", ..)`**, F31's compound form. Not a
  `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not move.

  **Kind: search.** Either point gives the one number, but for the loop
  above, and an order left open is said to be.

- **F74** (added by SCALAR's curved side reader)
  `topo/src/spline_trim/side.rs`, one choice: whether a piece of an edge
  is cut again (`CurvedSideRead::Piece`, a clearance less ε or a length
  less a share of it). What keeps it off the logged doors is that no
  answer rests on it: the pieces kept are held to ε together by
  `CurvedSideRead::Clearance`, and a piece given up passes its point over.
  Logged, a wide piece would leave an escalation beside a side that its
  halves read.

  **Kind: search.** Each piece kept carries a bound that holds of every
  member, and the least of them is decided; a point passed over leaves the
  side to another point or to a refusal.

  **Carried as `k_stats::steer(.., "F74")`**. Not a
  `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not move.

- **F78** (added by PERF's near-faces unit) the boundary pass of
  `topo/src/solid_contain.rs` `before_rays`: whether the point is on a
  face of the selection, or of those near it where the selection holds its
  body's face boxes.
  Every row keeps its own dimension.
  - What keeps it off the log is that **which faces it reads turns on how
    wide the point is**. A box of points reaches the padded box of a face
    that its nominal does not, decides that face off, and answers as the
    nominal does. Logged, its verdicts and the query's marks would part
    the two lanes' vectors where nothing turned. Over every face the pass
    stops at the first that holds the point, and a box undecided at that
    one goes on to a later face that its members do not reach.
  - What building a face decided goes with the readings, whether a spline
    face's chart closes (`ChartClosure`): decided over a box it is decided
    so at every member, and only the readings that answer here read it.
  - The answer is logged, once, under the question's name
    (`SolidPointRead::Read`): `Zero` on the boundary here, and a side
    where a ray reads it. So a point that leaves a face is a turn.
  - A pass that refuses forwards its escalations. One that passes decided
    every face it read off the point: an elevation in band whose foot is
    decided outside the face is such a decision. What building a face left
    undecided stands after a pass that answers or passes, since the
    geometry it made is what was read (`QueryFaces::stand`).

  **Carried as `k_stats::unlogged_but_escalations("F78", ..)`**. Not a
  `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not move. Rows, in
  `topo` `solid_contain::near_rows`:
  `a_box_that_reaches_a_faces_box_records_as_its_point` and
  `a_boundary_answer_is_recorded_and_a_refused_pass_keeps_its_escalations`.

  **Kind: answer.** Whether the point is on a face is the answer, logged
  once; a pass that refuses hands on its escalations.

- **F101** (added by BYPIECE's per-solid unit) the solids of a body asked
  for a point, in `topo/src/solid_contain.rs`
  `BodyMaterial::place_reached`, over a body of several solids that holds
  its face boxes. Every row keeps its own dimension.
  - What keeps them off the log is F78's reason, one level up: **which
    solids are asked turns on how wide the point is**. One ray's boxes name
    the solids that can hold it, and a box of points reaches a solid that
    its nominal does not, reads it off, and answers as the nominal does.
  - The answer is logged, once, under the question's name
    (`SolidPointRead::Read`), as F78's is.
  - Where no solid holds the point past a refusal, the escalations are
    forwarded. What a solid that the answer rests on left undecided stands
    after the answer, as it does after one solid's.

  **Carried as `k_stats::unlogged_but_escalations("F101", ..)`**. Not a
  `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not move. Rows, in
  `topo` `solid_contain::near_rows`:
  `a_body_of_several_solids_asks_those_a_ray_reaches` and
  `a_box_that_reaches_another_solid_records_as_its_point`.

  **Kind: answer.** Which solid holds the point is the answer, logged once;
  what a solid left undecided is handed on where the answer rests on it.

- **F102** (added by BOXFINISH, for PR 11671's escape) where each member's own
  meeting of two curves can be, in `geom-brep/src/curve_pair.rs`
  `own_meeting`: `PolishRead::Placed`, `PolishRead::Closed` and
  `PairWalkRead::SpeedNear`. Every row keeps its own dimension.
  - What keeps them off the log: **they are a box's alone**. A point scalar
    has the meeting that it found and proves nothing. Logged, they part every
    leaf that reads such a place from its witness, at zero width too.
  - What they choose is the place that a reader asks a face at, and that
    place encloses every member's own meeting to within the zero. A caller
    takes the place and reads nothing else off them.
  - What the caller builds from is the face's answer there, which it logs in
    both lanes. So where a member's face, asked at the place that the member
    found, answers otherwise, its record says so.
  - Where no such place is proved, an escalation says so and is forwarded, so
    the box is left open and nothing is taken for an answer.

  **Carried as `k_stats::unlogged_but_escalations("F102", ..)`**. Not a
  `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not move. Rows:
  `geom-brep` `curve_pair::own_meeting_rows`:
  `a_step_not_shown_to_close_gives_no_place` and
  `beside_a_tangency_no_place_is_given`; `topo` `census::point::line_rows`:
  `a_box_answers_for_every_place_an_edge_crosses_the_line`; `editor-core`
  `a_touch_beside_a_glued_ruling_certifies_interval`.

  **Kind: search.** Where to ask is chosen off the log, and what is answered
  there is on it.

- **F103** (added by OVOID's sketches over a box) whether a circle's arc stands
  in for a profile's ellipse arc, where none does, in `profile/src/validate.rs`
  `round_legs`: `Gate::EllipseRound`, `EllipseRoundEnds`, `EllipseRoundCorner`
  and what those read of the joints beside the leg. Every row keeps its own
  dimension.

  **Kind: answer.** The choice is a lane choice (DESIGN
  `[verdicts.consumers]`), and the ellipse arc's lane does not rest on it: the
  arc is exact at every ratio of its semi-axes. The form is in the validation's
  structure record, and a replay keeps an ellipse arc with nothing asked. A
  replay that logged the question would be refused over a box that holds a
  nearly round member, for a form that is right at each. Where the circle's arc
  is taken its form rests on the answer: the readings are spliced whole, and
  the replay asks them again.

  **What a dropped question loses** is all it recorded: its verdicts, an
  escalation it left open, and its K samples. The leaf asks nothing there, so
  an open answer at the witness is no reason to refuse it.

  **Carried as `k_stats::Sealed::dropped_under("F103")`.** Not a
  `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not move. Row, in
  `profile/tests/round_leg.rs`: `a_choice_and_its_replay_log_alike`.

- **F104** (added by EMBEDGATE's shared-row fact) `geom-brep/src/off_by.rs`
  `image_off`: a projected image's envelope read again at `Interval`, from the
  brackets of what is stored, for how far the image lies from its edge's
  carrier.

  **Kind: answer.** The row was certified at the body's own scalar, and that
  verdict stands on the record. What this reading hands on is a bound that
  encloses the distance over the whole span, so it holds at every member. A
  reading that refuses, or bounds nothing, hands on a pass, as a row that was
  never read does, and its edge keeps no fact.

  **Carried as `k_stats::Sealed::dropped_under("F104")`.** Not a
  `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not move.

- **F107** (added by SHELL's axial corners) how two moved curves are read
  at a corner, in `topo/src/offset_axial.rs` `meet`, in metres but for a
  cosine:
  `OffsetAxialRead::Tangency` (`near_tangent`), whether the two stand within
  the band of each other between their two crossings, and
  `OffsetAxialRead::PairNormals`, whether their normals point away from
  each other, so that one of them is turned round.

  **Kind: search.** `PairNormals`' two answers part at a right angle, and
  there each writes the one crossing: turning a normal swaps the sum and the
  difference of the two moves, and the sine and the cosine of the half
  angle. `Tangency` steers which reading of the pair is taken first, the
  corner carried or the crossing. Each is decided on its own margins
  (`CornerCarried`, or `Corner` and `BranchSide`), and the corner either
  gives is then read onto every surface that meets there, so
  whichever way the choice went it is within `ε` of each of them. Its place
  along them is weaker near a touch. Moved alike, a carried corner is the
  crossing. Where the two moves differ, by less than `ε`, it can stand
  `√(2rε)` along them from the crossing: `4.7·10⁻⁵` was seen at `10⁻⁹`.

  **Carried as `k_stats::steer_at(.., "F107", band)`**, the linear band: the
  roots stop being placed by the gap within the band of a touch, and not
  within a rounding of one.

- **F108** (added by SHELL's one ball for a moved loop) which reading of a
  loop much longer than its edge a move takes first, in
  `topo/src/replace_face.rs` `read_across`, in metres:
  `ReplaceFaceRead::WholeSectionWidth`, whether the ball that holds the whole
  section is more than thirty-two times as wide as the one about the edge.

  **Kind: search.** It sets the order of the work and no answer. A move that
  refuses with a loop read near its edge is made again with the whole of each
  section read first (`move_charts`), so no refusal rests on the choice. A move
  that goes through has every edge's ends on the section that was read, held
  inside that reading, and its boundary checked as any other's
  (`moved_boundary_holds`).

  **Carried as `k_stats::steer_at(.., "F108", band)`**, the linear band.

- **F109** (added by ONEROUND's face-pair door, PR 9767)
  `geom-brep/src/extent.rs` `Reach::with_inside`, under
  `RegionRead::InsideOnCover`: the gap from a face's
  cover to a point the placement door decided inside the face, in
  metres (the cover's distance range from the point, its lower end). A
  length, so `Margin::of` would fit it dimensionally. What keeps it off
  the logged doors is WHAT it decides: it is asked only for evidence
  that two readings of one face disagree.
  - Decided past the band, the reach refuses as `OffCover`, quoting the
    gap's margin; a gap that is no number refuses the same way.
  - Zero, or in the band, nothing is concluded: the region becomes the
    hull of the cover and the point, which holds both, and the face-pair
    door's claims over that region decide on their own names
    (`CarrierPairRead::EveryPoint`, `CarrierPairRead::SomePoint`), which stay
    on the log.
  - Logged, an in-band reading would leave an escalation where the
    claims later answered, though no answer rests on it.

  **Carried as `k_stats::check_unlogged(.., "F109")`**, read at the
  reach's `T`. Not a `decide_flagged` site; `LEDGER_FLAGGED_SITES` does
  not move. Row: `geom-brep`
  `extent::tests::a_point_inside_a_face_is_refused_only_past_the_band_off_its_cover`
  (its gap leaves nothing on the log, in band and past it).

- **F110** (added by LEVER's merge of main) two margins quoted beside what
  decided:
  - `geom-brep/src/extent.rs` `Reach::with_inside`, under
    `RegionRead::InsideOnCover`: the gap that F109's check decided past the
    band, for the refusal (`InsideRefused::OffCover`) to quote.
  - `geom-brep/src/carrier_eq.rs` `upper_read`, under the reach's row of its
    kind (`CarrierEqRead::PlaneReach` and its siblings): the bound from
    above on how far two carriers part over a reach, in metres, that a
    verdict of two carriers holds beside the datum that decided it. Zero, in
    the band or past it, nothing turns on it.

  **Carried as `k_stats::quote(.., "F110")`**. Not a `decide_flagged` site;
  `LEDGER_FLAGGED_SITES` does not move.

- **F111** (added by LEVER's merge of main) `geom-brep/src/claim.rs`
  `at_least`, under `ClaimRead::Order`: which of two bounds of a claim or of
  an edge's side is the larger, read exactly (`Margin::sign_of` of their
  difference; the two are of one dimension, whichever it is).
  - Shown, it holds at every member of a box, and the bound is taken.
  - Not shown, no bound is taken: the caller halves the run, or reads the
    question another way, or refuses. What it then answers is decided on the
    log under its own name.
  - Logged, an order that a box straddles would leave an escalation at each
    halving of a question that a later one answers.

  **Carried as `k_stats::unlogged("F111", ..)`** round one
  `k_stats::prove`. Not a `decide_flagged` site; `LEDGER_FLAGGED_SITES` does
  not move.

**Every `props/curved.rs` row above is cited BY TARGET NAME, not by
line** (S176(a)). The line numbers they carried were written against a
2026-08 tree and had already rotted at #877's merge base; #877 moved
200+ lines of the file and would have rotted the rest. A row whose
citation cannot be resolved is a row nobody re-derives.

**The audited POPULATIONS move under #877** — recorded here because
this document's rows are about what is recorded, and all audited probe
suites are green:

- **sphere `props_rim_level_group`**: two decides per comparison became
  **one**. The pair was then `(sin v, 0)` (it has carried `cos v` since
  the issue-893 fix — N7's retirement), so the old second component was
  `0 − 0` and always decided `Zero`; the chord folds it away. Same
  verdict, one fewer sample.
- **torus `props_rim_level_group`**: the recorded margin changes from a
  per-component value at `major` to the chord at `minor` (N1's
  retirement). Different number, and it is the exact one.
- **`props_rim_side`**: now records on faces the gate previously
  refused before reaching it — `boundary_material_sign`'s three
  linearly-leveled arms run the premise first, so the population loses
  the non-rectangular faces it used to include and the K stream stops
  carrying sides that were a property of loop-flattening order. It also
  records at the SHAPE door now, once per rim of every rim-bearing
  linearly-leveled face `require_iso_rectangle` is asked about
  (`linear_rims_at_extremes`, which takes the sense-free unanimity
  residue): a population the door contributed nothing to before, on the
  same comparand and lever as the two lanes above.

Notes (verified honest, kept for the design conversation):

- **N1 — RETIRED by S81.** Torus `props_rim_level_group` levered
  Δ(sin v, cos v) at `major` while the induced point deviation levers
  at `minor` (the sibling `props_rim_level` used × minor). It
  overstated by R/r — conservative in the sense that it escalates or
  splits a truly-coincident pair rather than merging a distinct one,
  but conservative is not exact, and the split it produced was a
  **refusal**: on a 1 m / 1 mm gasket, a rim arc whose split vertex sat
  **0.5 nm** off level — half of ε — was metered as 0.5 µm, grouped
  apart, and the face refused `props_du_consistent`
  (`geom-brep/tests/s81_one_rim_level_rule.rs` is that face).
  **The resolution is the one this note named**: `du_of_rims`' single
  `arm` was doing double duty for a minor-circle LEVEL difference and
  for an azimuthal angle difference, and it is now two fields
  (`RimArms { level, azimuth }`). The level rule itself is one function
  (`level_coincides`) for both call sites, so the arm cannot drift
  again without both moving. Deferring this to "when typed margins
  land" is what left the two spellings 90 lines apart for eight months;
  typed margins will still find one rule here rather than two.

- **N2** `props_rim_dir_group` compared a structural ±1 through the
  numeric funnel (margin 0 or ±2·arm), guarded upstream by
  `props_circle_axis_class`. **RETIRED**: the traversal direction has
  one representation now (`Rim::d_u_sign`, a discrete `Sign`) and
  `du_of_rims` compares it as a sign, so no margin is formed and the
  name reaches no funnel site. What the note guarded against was live
  at `props_rim_interior_side` until the sphere's iso flux arm retired
  that name, and was guarded differently there: σ was a product of two
  DISCRETE signs and never became a comparand.
- **N9** `props_rim_only_extent` and `props_face_extent` are ONE
  comparand under two names on the sphere —
  `sphere_extent_margin(lo, hi, R)`, from one helper both call — asked
  at two moments about two level lists: before a pole is folded in and
  after. A meridian-free rim-bearing sphere face therefore records both,
  which is intended and is what tells "the levels alone carry no
  extent" apart from "the face has none". Two names over one comparand
  is the thing the head matter warns about in the other direction (one
  name over two comparands); it is safe here only because the helper is
  shared, and a second spelling of either margin is the defect to watch
  for.
  The sphere's half retired with the sphere's iso flux arm, which
  Gauss–Bonnet replaced: `props_rim_only_extent` is the cone's alone
  (`cone_apex_level`), on the cone's own bare slant comparand.
- **N3** The cone's `du_of_rims` arm is the FIRST rim's radius
  |v|·sinα (bounded below ≳ K·ε by the same axis-class guard). The
  `T::one()` fallback is REACHED — both callers compute the arm before
  they know whether there is a rim — but **never metered against**:
  the one route from it to a margin refuses on the empty rim list
  first, by `du_of_rims`' opening `is_empty` on the flux lane. The
  material-side gate no longer reads rims at all
  (`props_cone_area_side`, the cone's vector area against its axis),
  and refuses an open loop on its closure decision (`ChartLoopOpen`);
  `s58_iso_rectangle::a_rim_free_cone_refuses_at_both_doors` is the
  row for both.
- **N4** `tangent_normal_parallel`'s arm 1/κ_rel is the ratified D4 ¶1
  tangency lever ("normal-parallel within θ ⟺ within ε of the locus");
  unbounded only in the refusing direction, and the second-order gate
  fires first. The fallback lever (the folded arm, where the
  second-order margin refused and `1/κ_rel` does not exist) reads only
  on a path that already refuses.
- **N5** `ps_frame_seam` and `pcurve_sphere_chart_frame` (and
  `split_chart_azimuth_frame`, retired by PCERT B1: its read goes through
  `geom_brep::Azimuth::principal`; and `plane_crossing_phase_frame`,
  retired into `Azimuth::near`, F31) are
  deterministic BRANCH/frame selections whose arms are all documented
  as verdict-neutral; their margins pollute per-predicate K telemetry
  with non-coincidence semantics (frame threshold at 0.5, mixed
  dimensions). Candidate for a separate "structure-selection" funnel
  tag in the typed-margin design.
- **N7 — RETIRED (issue 893 / S-CERT).** As filed (review MINOR-3):
  the sphere's `Unit(sin v, 0) × R` grouping margin metered the AXIAL
  separation `R·|Δsin v|`, which degenerates toward the poles
  (∝ cos v̄ → 0): two distinct near-polar latitude rims grouped as
  coincident although their true point separation is ~`R·Δv` —
  dimensionally honest, but the lever understated the 3-D deviation,
  the same lever-magnitude family as N1 with the opposite direction:
  N1 escalated, this merged, and it merged in the ACCEPTING direction
  (a non-rectangular near-polar domain PASSED `props_rim_level`).
  **The resolution is the torus's own representation**: sphere rims
  now mint the full `Unit(sin v, cos v)` pair (`sphere_boundary`'s rim
  arm reads `cos v = r_c/R` off stored data; the scalar-extreme lift
  completes a sine with its nonnegative cosine), so the chord
  `level_coincides` meters IS the point deviation everywhere on the
  sphere, exactly as on the torus. S81's one-rule/one-arm unification
  is what made this a one-site change. The near-polar refusal row is
  `geom-brep/tests/cert1_sphere_polar.rs`
  (`two_distinct_near_polar_rims_are_not_one_level`, with its
  within-band accepting control beside it); the chord pin is
  `rim_dim_scale_twins.rs`'s sphere twin. **The retirement is scoped
  to the chord** (`level_coincides`, both recording names): the
  sphere's other polar-shrinking margins are note N8's, still open.

- **N8 — open, refusing direction only (recorded at the issue-893
  close-out; outside that issue's accepting-direction ask).** Two
  sphere margins still meter AXIAL sine differences that shrink by
  `cos v̄` toward the poles: `props_rim_side`'s side margin
  (`lo + hi − 2·sin v`, the `Unit` primary component × R) and
  `props_face_extent`'s sphere margin (`(hi − lo) × R`). Neither can
  ACCEPT wrongly — an understated side margin escalates or refuses a
  genuine side, and an understated extent refuses a genuinely thin
  near-polar band as degenerate (a `DegenerateFace` where a serving
  lane could measure) — so both sit in the refusing direction, the
  direction a precondition may err. Retiring them means giving the
  side test a direction-pair comparand and the extent a geodesic
  `Δv`-scaled one; both are lever changes at one site each, N1/N7's
  family. No arithmetic moved here.

- **N10** `session_box_reach` (`topo/src/session_box.rs`
  `in_session_box`, asked at the finished-body gate) is
  `SESSION_BOX_EXTENT − body_reach(body)`, the box's extent less the
  body's largest `|coordinate|` (the box bounds each coordinate,
  `[tolerance.units]`): two lengths in metres, so the margin is a length
  and the band is the linear one, as D4 asks. It
  is a decision measured against a FIXED extent, the session box
  (DESIGN `[tolerance.epsilon]`), not against the model's own geometry.
  So it does not scale with the model: at a millimetre and at a metre
  it reads about `SESSION_BOX_EXTENT` both times, a twin ratio near 1.
  That is its dimension, not a defect. `SessionBoxRead::StoredReach`
  (`geom-brep/src/session_box.rs`, `stored_past_reach`) is the same of
  what a carrier stores: the scaled box's half-extent less how far a
  stored point reaches. The model-scale twin suites
  (`topo`'s `rim_dim_boolean_twins`) list both in `KNOWN_NONLINEAR`,
  citing this note.
- **F75** (added by BOXFINISH's picks off the record, for a draft's wall)
  `topo/src/draft.rs` `Wall::turned_over`, under
  `DraftRead::FeatureSide`: which drafted wall turned over a point that did
  not move, on the sides of the wall's two planes that the point is on and
  the way out along them, each a length in metres. The pass is refused
  before it is asked, and it names a wall in that refusal; where one wall's
  question is open, no wall is named. So nothing that a leaf certifies rests on it, and
  logged, it would leave an escalation beside a refusal that is decided.

  **Carried as `k_stats::unlogged("F75", ..)`**, the sides and then the
  face that holds the point. Not a `decide_flagged` site;
  `LEDGER_FLAGGED_SITES` does not move.

  **Kind: search.** It words a refusal that is made either way.

- **F76** (parted from F31 by BOXFINISH's picks off the record)
  `geom_core::Period::start_is_nearer` (`PeriodRow::NearerEnd`): which end of
  a span a parameter in its gap is nearer, for `curve_pair::Span::past_side`
  to quote that end's chord in a straddle's refusal. A tie takes the stop: the
  two distances are then one.

  **Kind: search.** It words a refusal that is made either way.

  **Carried as `k_stats::steer(.., "F76")`**, at `Band::least()`. Not a
  `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not move.

- **F79** (added by LOFTMATCH's `wrap`)
  `sweep/src/wrap.rs` `picks`: the order in which the sections' directions
  and the points along an arc or a straight run are met (`WrapRead::First`),
  whether two directions are within a quarter turn, or within a step of a
  walk, whose cosine is past 0.7 (`WrapRead::Near`), and whether two things
  are so far apart that no further pair of the first is read
  (`WrapRead::Past`, `k_stats::steer_at` on the run's band).
  - **The order.** Two things that the pick could put either way round are
    one or in the band, and that is decided on the log, of every pair that
    could be one (`wrap/alike.rs`): `WrapRead::Apart` for directions,
    `WrapRead::Ends` for points. Where the pairs do not agree, the match
    refuses.
  - **The quarter turn.** About a quarter turn the sine is near one, so the
    two are told apart whichever way the pick goes.
  - **Past.** The margin is the least that any pair further on could have,
    so where it is past the band those pairs are apart too. A tie reads the
    next pair.
  - Not carried here: `WrapRead::Plainly`, whether the gap square to the line
    between two holes is past a thousandth of that line (`1e-3`, no
    tolerance). It is a `k_stats::one_sided` read that only saves work: the
    gap itself is decided whichever way it goes.

  **Kind: search.**

  **Carried as `k_stats::steer(.., "F79")`**, at `Band::least()`, and
  `k_stats::steer_at(.., "F79", ..)`. Not a `decide_flagged` site;
  `LEDGER_FLAGGED_SITES` does not move.

- **F80** (added with `k_stats::Sealed`) `topo/src/cell_region.rs`
  `lies_within`: whether an edge's carrier, over its span, lies within the
  band of a face's surface, read at the interval scalar.

  **Kind: answer.** `Within` is certified over the whole span, so it holds of
  every member. Anything else gives the caller no bound, as an edge that was
  never read does; logged, the two would part.

  **Carried as `k_stats::Sealed::dropped_under("F80")`.**

- **F81** (added with `k_stats::Sealed`) `topo/src/spline_stops.rs`: the error
  of a trim's joint, read again (`edge_error`), and whether the chart closes
  (`ChartPeriods::of`), each as the trim's own reading decided it.

  **Kind: answer.** The error handed on is a bound that holds at every
  member, and a row that gives none leaves the band. The closures pick
  between copies of a chart point a period apart, which are one point.
  `vertex_errors` reads them by the trim's own door and band
  (`ChartPeriods::of`), so a closure left open there was open to the trim,
  which then took no copy a period off, and each joint lies on the base copy.

  **Carried as `k_stats::Sealed::dropped_under("F81")`.**

- **F82** (added with `k_stats::Sealed`; retired with its site)
  `carriers_crossed` read the tangent lane's rows a second time, off the
  record, for whether the carriers cross. The lane's one reading now says so
  in its refusal (`TangentLocusError::Unsupported`, `crossed`).

- **F83** (added with `k_stats::Sealed`) runs that no kernel answer comes from:
  the evaluation's `f64` runs beside a box (`editor-core/src/eval/mod.rs`),
  the pictures of a wire and of a path as it is drawn (`eval/wire.rs`,
  `profile/src/path/prefix.rs`), the fixtures' mints
  (`geom/src/surfaces/radius.rs`, `ring.rs`, `sheet.rs`) and a debug
  assertion (`topo/src/pcurves/site.rs`).

  **Kind: aside.** A run belongs here where nothing that a leaf hands on,
  certifies or refuses by reads it.

  **Carried as `k_stats::Sealed::dropped_under("F83")`.**

- **F84** (added with `k_stats::Sealed`) a reading that is not taken, another
  taken in its place: a magnitude whose identity is proved
  (`geom-brep/src/contact.rs` `bound_or_identity`), a contact that the turn
  bound reads instead (`contact_over`), the one-curve reading of a pair of
  conics that is not in one plane (`conic_conic`), or that is parted and no
  member of it one curve (`one_curve_left_open`), a refusal of two
  carriers whose spans are then read apart (`curve_pair/plane.rs`
  `closed_or_parted`), a gap that refutes nothing (`locus.rs`
  `definite_over_in_band`), a parameter's place that chooses a road
  (`curve_pair/walk.rs` `place_choosing`), and a corner's two bounds not shown
  to be one edge (`topo/src/boolean/sectors.rs` `one_edge`).

  **Kind: answer.** The answer is the reading's that is taken, by its own
  record, or, where `bound_or_identity` runs inside a question (`contact.rs`
  `touch`), by the question's. The one left was undecided, or does not bear on it. *Not yet*: of two
  spans shown apart it bears on whether they are said to be one curve (`conic_conic`,
  `closed_or_parted`), where a box drops it undecided and a member can say that they are
  (`work/attempts/a-box-says-that-two-spans-apart-are-not-one-curve-where-a-member-says-they-are.md`).
  For the rest it rests on
  another being taken, in each of these: whatever is read after a contact not
  taken is recorded by itself, and the road that a place chooses reads its own: a
  shared run's witness reads its two places again, two spans that share none
  are walked, and a part of one is read by whether it leaves its cut
  (`leaves`) or by where it comes back to it (`returns`). Two bounds not shown
  to be one edge are read by their directions. Where some member of the box may
  show them one, and the directions answer otherwise, `where_one_edge` puts what
  the question left open on the record.

  **Carried as `k_stats::Sealed::dropped_under("F84")`.**

- **F85** (added with `k_stats::Sealed`) a run whose answer is recorded once,
  under its own name, by `k_stats::answered`: the critical gap
  (`geom-brep/src/pair_section/gap.rs` `critical_gap`) and the within-band
  reader's stages and ends (`within_band.rs`).

  **Kind: answer.** Each step decides only what it proves, and how many
  there are is the scalar's. A run that refuses is spliced whole, but for one
  core's sweep of two tori where the other core's answers the same gap
  (`geom-brep/src/pair_section/torus.rs` `torus_gap`). What stands
  on the record is one verdict of the question's own row, for each: a gap's
  sign, `WithinBandRead::Within`, and a line's two ends as one.

  **Carried as `k_stats::Sealed::dropped_under("F85")`.**

- **F86** (added with `k_stats::Sealed`) how a contact's cover is cut, and what
  its pieces read, `geom-brep/src/contact.rs`: a piece's reading and its
  ends' (`classify`, `end_read`), whether halving it could settle it
  (`unread_throughout`), which factor touches (`factor_touch`), one
  decision of all the pieces that does not decide (`take_all`), and which way
  the faces leave a piece, or one point of it that may show a turn
  (`decide_side`).

  **Kind: search.** The pieces that are kept are decided again in the
  caller's frame, in their own order (`record`), and one left undecided is
  the refusal. The one decision of them all is dropped only since the first
  piece's reading is recorded in its place.

  **Carried as `k_stats::Sealed::dropped_under("F86")`.**

- **F87** (added with `k_stats::trial`'s row) `sweep/src/blend/build.rs`
  `what_builds`: the sizes, orders and splits of a refused blend that are
  tried for its refusal to name, and how far across the supports are.

  **Kind: search.** It words a refusal that is made either way: a size it
  names was built, and one it does not name is not said to fail.

  **Carried as `k_stats::trial(.., "F87", ..)`**, which drops the symbolic
  record as well.

- **F88** (added with `k_stats::Sealed`) `geom-brep/src/pcurve_cache.rs`
  `naming`: which check a refused envelope is told at, its terms read again
  against zero.

  **Kind: search.** It words a refusal that is made already.

  **Carried as `k_stats::Sealed::dropped_under("F88")`.**

- **F89** (added with `k_stats::Sealed`) the choices of a projected image and
  of its readings, `geom-brep/src/pcurve_cache/projected.rs`: which quarter
  turn a piece's azimuth and its tube are centred on (`choose_quarters`,
  `ProjectedRead::Sector`), whether a piece lies outside the edge
  (`outside`, `ProjectedRead::Outside`), which piece a refusal names
  (`ProjectedRead::FloorPick`), whether a lever's spread halves a piece again
  (`ProjectedRead::LeverSpreadRatio`), and the first envelope, read at one
  part a turn. Each keeps its own dimension. Logged, a choice would leave a
  verdict, or an escalation, beside the verdict that answers.

  **Kind: search.** A quarter chosen is then decided as the piece's sector
  (`piece_sector`). A piece not proved outside is read as inside, which only
  reads more. A piece left wide gives a wider bound. A first envelope that
  refuses is read again whole, and one that answers is spliced.

  **Carried as `k_stats::Sealed::dropped_under("F89")`.**

- **F90** (added by LEVER's plane-misses unit)
  `topo/src/boolean/trace.rs` `plane_misses`, under
  `TraceRead::PlaneMisses`: by how much a sketch's plane is past any
  meeting with a face's carrier. For a plane or a cylinder that is the
  distance between the two at the sketch's own point, less what a meeting
  in the session box allows it (`past_plane`, `past_cylinder`); for a
  sphere or a torus, how far the plane stands past the carrier's cover.
  A length, so `Margin::of` fits it.
  - **It is asked only for the reason of a refusal**, after the crossings:
    a step (`editor-core`'s `ray_to` and `arc_to`) that would refuse over
    where its piece meets the carrier (no crossing, a graze, a reading in
    the band) asks it, and a shown miss is the reason given. A refusal about
    anything else stands, and no step that builds asks. A display
    (`trace_marks`) asks where no ray read a crossing.
  - What keeps it off the logged doors is that **a miss not shown is no
    reading that failed**: a plane that leans toward the carrier reads in
    band or under it, and the refusal then says what the piece read.

  **Kind: search.** It words a refusal that is made either way: the step
  refuses, and gives `NoTrace` where the miss is shown and what its piece
  read where it is not. A display with no crossing to mark draws none, and
  says `NoTrace` or gives an empty set of marks. A shown miss holds at every
  member of the box, so it is true wherever it is said.

  **Carried as `k_stats::steer_at(.., "F90", band)`**, the linear band.
  Not a `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not move. Rows:
  `topo` `a_trace_reads_a_piece_against_its_carrier`, and `editor-core`
  `intent_s6_c_trace::a_trace_that_is_read_asks_no_miss`.

- **F91** (added by BOXFINISH's aim unit)
  `topo::DepthGapRead::Nearer` — `topo/src/census/depth_gap.rs` `toward`:
  which of two boundary segments of a face is nearer an axis or a centre
  that the other face proposes, a difference of two distances (metres).
  It picks the segment that a direction is aimed at.

  **Kind: search.** The aim only proposes a direction. The gap along it is
  decided on its own for every member, whichever segment that member would
  have aimed at. What it leaves undecided, `DepthGapRead::Toward`, stands only
  where no test parts the pair, and is
  asked of every distance as one question and not of the kept one's, so it
  is true of the member's own nearest segment too.

  On the run's band, and segments within it of equally near keep the first
  at every scalar. On the least band a last place would choose at `f64`
  where a box is tied, and the two would read along two directions.
  Logged, a tie over a box would leave an escalation beside a pair that is
  read along the other directions. **Carried as
  `k_stats::steer_at(.., "F91", band)`**. Not a `decide_flagged` site;
  `LEDGER_FLAGGED_SITES` does not move. Rows: `topo`
  `census::depth_gap::tests::a_tie_between_segments_aims_at_the_first_at_every_scalar`,
  `a_box_logs_an_aim_only_where_every_member_has_one` and
  `a_segment_on_the_axis_by_identity_leaves_its_zero_beside_an_undecided_one`.

- **F92** (added with `k_stats::Sealed`) `geom-core/src/k_stats.rs` `past_by`,
  under every `decide_past` and `decide_past_between`: the sign of a length
  that was read for its side of the band, where it lies within. The margin is
  the question's own.

  **Kind: answer.** The question is whether the length lies past the band, and
  that is on the record. What is handed on beside it is an `InBandSign`: a
  sign that it calls zero is zero at every member, and one that it does not
  is open, never another sign. A reader that stops on an open one has only
  `InBandSign::escalate`, and that puts it on the record.

  **Carried as `k_stats::Sealed::dropped_under("F92")`.**

- **F93** (added by BOXFINISH's ray walk) `topo/src/ray_walk.rs`
  `Crossings::closest`: which crossing of a ray is asked whether it is the
  closest, by the order of two crossings' places along the ray, a length in
  metres. A tie keeps the crossing already held.

  **Kind: search.** The crossing it names is then decided closer than every
  other one, on the record, and a ray where one of those orders is not
  decided answers nothing. Two crossings that are one point, met by two
  ways, tie at every member; logged, their order would stand open beside an
  answer that neither of them is.

  **Carried as `k_stats::steer(.., "F93")`**, at `Band::least()`. Not a
  `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not move.

- **F94** (added by PERF's searches unit) the making of a body's face
  boxes by its finish (`topo/src/face_boxes.rs` `Finishing::made`):
  every decision a face's cover takes. Every row keeps its own dimension.
  - What keeps its verdicts and marks off the log is that **the making
    decides nothing, and whoever decides by a cover logs them for
    itself**, replayed from the record held with the boxes
    (`k_stats::replay_or_derive`), as if it had read the cover there: the
    session box, which admits by every face's (`Finishing::world`); check
    12 at each ball's first asker, in its scan and again in its trial
    merge (`Finishing::ball`); and the first operation that asks the
    finished body for its boxes. Check 7 sizes its rays by the covers
    inside the side reader's attempts, whose verdicts reach no frame.
  - What it **leaves undecided is on the record**: an attempt that
    answers hands on its escalations, so that no leaf certifies on the
    answer, and check 7's rests on the covers. So each reading of the
    boxes there records them (`k_stats::undecided_in`, `Undecided::stand`),
    whichever attempt made the boxes, as a reading of the covers would.

  **Kind: search.** Any cover that holds its face sizes a ray that reaches
  past it, and the side the ray reads is decided on its own. The session box
  is no search: it admits by the covers, and so it logs what reading them
  decided, as above.

  **Carried as `k_stats::unlogged("F94", ..)`**. Not a `decide_flagged`
  site; `LEDGER_FLAGGED_SITES` does not move. Rows, in `topo`
  `face_boxes`: `a_finish_hands_its_boxes_to_the_next_operation` and
  `a_finishs_boxes_leave_their_escalations_and_no_verdict`; and in
  `sweep`, `a_finish_reads_each_faces_region_once`.

- **F95** (added by ATTEMPTS' crease spans) the carrying of a crease's sign
  over one span of its walk (`geom-brep/src/edge_wedge.rs`
  `WedgeWalk::covers`): the turn of the faces' normals on each size of cell,
  and the stations read where the span is halved. Every row keeps its own
  dimension.
  - What keeps its verdicts off the log is that **how a span is cut turns on
    how wide the box is**. A box's bound on the turn is wider than its
    member's, so it halves a span that the member carries whole, and reads a
    station there that the member does not. Logged, those verdicts would part
    the two where nothing turned.
  - The answer is logged, once for each span, as `WedgeChartRead::Span`
    `Positive`: the crease keeps its sign over it. Any cut that carries every
    piece proves that.
  - What a carried piece **leaves undecided is on the record**: what the size
    of cell that carries it read past, as whether a closed wall's seam is
    reached, and what is open at a middle station. A size that does not carry
    leaves nothing where a finer one, or the halves, do. Where the halves
    refuse or leave something open, the span's own reading leads their one
    escalation, since a narrower box may carry the span whole.

  **Kind: search.** **Carried as `k_stats::unlogged_but_escalations("F95",
  ..)`**, its escalations forwarded either way. Not a `decide_flagged` site;
  `LEDGER_FLAGGED_SITES` does not move. Rows, in `geom-brep`
  `edge_wedge/tests/carry_rows.rs`:
  `a_span_carried_in_halves_leaves_nothing_open`,
  `a_carried_span_leaves_one_verdict_however_it_is_cut`,
  `a_carried_span_says_what_its_walls_left_open`,
  `a_box_of_walls_turning_together_answers_as_every_member` and
  `a_box_about_a_walls_seam_answers_as_every_member`.

- **F96** (added by SECTARMS's glued-face unit)
  `topo/src/boolean/reduce.rs` `quoted`: the offset, a length, of a corner
  from the face it is glued on. The glue's record has put the corner there
  (C4), so the reading decides nothing. It is taken for its margin, which
  the corner's row quotes (`[coincidence.door]`), with whether the symbolic
  tier proved it zero. Its sign, or that it did not decide, stays inside
  the door. Nothing is picked by it, so it states no kind.
  - Logged, an offset in band would leave an escalation on a node that was
    never in doubt, and refining could not answer it: the corner may stand
    its own face's error off the partner.

  **Carried as `k_stats::quote(.., "F96")`**. Not a `decide_flagged`
  site; `LEDGER_FLAGGED_SITES` does not move. Row: `topo`
  `a_glued_faces_corners_bound_the_result_beside_a_corner_at_rest`.

- **F97** (added by SHELL's reading of a face that a move uses up)
  `topo/src/replace_face.rs` `is_used_up`, under
  `ReplaceFaceRead::{FaceWidth, MovedFaceWidth, MovedSideRun}`: whether a
  move leaves a face beside a refused edge no width, on the area its sides go
  round before and after and the way each side runs. The edge's corners are
  decided to pass each other before it is asked, and it names a face in that
  refusal; what it cannot decide names none. So nothing that a leaf certifies
  rests on it, and logged, it would leave an escalation beside a refusal that
  is decided, as F75's would.

  **Kind: search.** It words a refusal that is made either way.

  **Carried as `k_stats::unlogged("F97", ..)`**, one scope a face; its K
  samples reach the sink under their own names. Not a `decide_flagged` site;
  `LEDGER_FLAGGED_SITES` does not move.

- **F98** (added by BOXFINISH's reading of a loft's edge that a plane cuts)
  `geom-brep/src/pcurve_cache.rs` `escape`, under `IsoImageRead::Inside`:
  whether a gap past an end is written as zero or as `max(gap, 0)`. It is
  zero where the gap is shown closed, which holds at every member of a box.
  A gap not shown closed keeps the `max`, which is zero at each member whose
  own gap is closed. Whether the escape is within the band is decided after
  it, on the record (`IsoImageRead::Domain`, `ArcSpan`), and reads one
  number either way.

  **Kind: spelling.** The two are one number wherever a member could take
  either.

  **Carried as `k_stats::respell(.., "F98")`.** Not a `decide_flagged` site;
  `LEDGER_FLAGGED_SITES` does not move.

- **F99** (added by BOXFINISH's reading of a tangent contact over a box)
  `topo/src/contact_verify.rs` `at_both_ends`: the tangent table at the
  near end of a run that is an enclosure, where the far end's answers alike and
  records the same verdicts and marks. Logged, the box would hold two tables
  where each member holds one, and no width of box would agree with it.

  **Kind: answer.** The far end's table stands on the record whole, with what it
  left in band, and says what the dropped one said, name for name and sign for
  sign. A longer run moves every reading that the run levers one way, so a member
  whose run lies between the two records that table too. Where the two answer
  alike and record apart, nothing is dropped.

  **Carried as `k_stats::Sealed::dropped_under("F99")`**; the dropped run's K
  samples go with it. Not a `decide_flagged` site; `LEDGER_FLAGGED_SITES` does
  not move.

- **F100** (added by BOXFINISH's reading of a wall image's feet)
  `geom-brep/src/carrier_image.rs` `Proposed::settle`: what the search for a
  curve's image on a spline wall read, where the image's certificate holds. It
  is two things:
  - **the feet that the image is placed at** (`WallFoot::Image`). How many are
    read is the search's route, and a box takes another than its members.
    Logged, a leaf would part from its nominal with every answer the same.
  - **whether the wall closes** (`ChartClosure::UClosed`, `VClosed`), where the
    path came to a side. An image may then lie past that side, so it has to
    stand. It does: the certificate asks it of both channels, first, at
    every member and whatever image it is handed
    (`chart_cover::laps::NetClosure`), of the same net at the same band, so
    what leaves here is a copy.

  **A foot also picks the image's line on a seam.** A point on the seam of a
  closed wall has a foot at each end of the channel, a rounding decides which
  is kept, and both images certify. So the certificate says which end its image
  stands at, for each closed channel (`PlacementRead::ImageAtU`, `ImageAtV`,
  answered and not decided: the image is `f64` structure). A box and a member
  whose images are a lap apart then record apart.

  **Kind: search.** The certificate reads the image against the curve and the
  wall over the whole span, and says what it says however the image was placed.
  The image's lap, its joints and its reach in the chart are read off the
  image, each under a decision of its own. A foot left in band beside a
  certificate that holds goes too. Where the certificate or the search refuses,
  or a caller asks for no certificate, all of it stands.

  The symbolic session's own lists (the shape report, and the re-valuation
  recorder under `sym-revalue-testing`) keep the search's decisions, since the
  certificate's follow them there.

  **Carried as `k_stats::Sealed::dropped_under("F100")`**; the search's K
  samples go with it. Not a `decide_flagged` site; `LEDGER_FLAGGED_SITES` does
  not move.

- **F105** (added by SHELL's words for a flat wall with no place to end)
  `topo/src/shell.rs` `ends_square`, under `ShellRead::SquareEndInside`:
  whether a wall ended square to itself would end inside an opened body, on
  how deep below the opened face that end lies, a length in metres. The
  shell is refused before it is asked, and it says in that refusal whether
  another end has a place; what it cannot decide offers none. So nothing that
  a leaf certifies rests on it, and logged, it would leave an escalation
  beside a refusal that is decided, as F75's would.

  **Kind: search.** It words a refusal that is made either way.

  **Carried as `k_stats::check_unlogged(.., "F105")`**, one a station. Not a
  `decide_flagged` site; `LEDGER_FLAGGED_SITES` does not move.
