---
id: tier-3s-lanes-lift-a-box-value-to-plain-interval-before-reading-it
kind: issue
title: Tier 3's certified lanes lift a box value to plain Interval through its value channel, so every read in them is the operation-by-operation interval, out of the read door's reach
status: open
opened: 2026-12-06
priority: P2
cost: H
---


Found by the reach census Ev's question on PR 7852 asked for ("how far
does this reach?"). The reach census (`probe/reach-census.md` on `boxfinish/reach-census` at `365a6b5bc8`, 2026-12-06; read or swept, nothing built) holds the site lists with file and line (its B-topo and B-geom appendices).

**The fact (read at the lifts, swept inside the lanes).** Generic code
runs at `Sym<Interval>` over a leaf's box, but tier 3's certified
lanes take a box value's interval half and go on at plain `Interval`:
- `topo`: the quadrature lane, clearance and `injective` (about 160
  reads in `injective.rs`, swept), `cell_region`, `region`; the
  station separation of `clearance::closest_pair`.
- `geom-brep`: `section_bounds`, `ssi`'s enclose and certify,
  `carrier_net`, `spline_face`.
- `editor-core`: `eval/wire.rs` hands clearance bounds on as plain
  `Interval`.
Past the lift there is no expression, so every read in these lanes is
the operation-by-operation interval and no read door can reach it.
The designers' reach lists file these lanes under what `Interval`
keeps (a box in a chart's own coordinates, an iteration's enclosure).
The census's point is that the chart cell's coordinates are
independent while the geometry bounded over the cell still moves with
the document's parameters, and that dependence is dropped at the lift.

**Not known.** Whether any document's leaf is refused, bisected or
certified wide BECAUSE of a lift (the census set reachability by type,
not by a traced document); what each lane would cost at the pair.
`check-7s-volume-reading-is-loose-over-a-box` is a study of the
quadrature lane's width, and `a-lifted-copy-reads-exact-structure-…`
one site.

**What needs deciding (design).** What the final state of these lanes
is over a parameter box: the expression carried through them, a read
at the lift, or the lift as a stated boundary of what E12's decision
covers (and then what a leaf may conclude from a lane's answer).
Weighed by the designers of the wide-support fork with a measurement
of which lifts a document's leaf actually pays for; to Ev if it
changes what E12 says.

**Price.** X, 24 points: twelve lanes, the largest (`injective`) alone
a hard row, and a design question first.

## M29 and the re-cut (2026-12-06)

M29's interim (`probe/briefs/M29-interim.md` on `boxfinish/briefs`) answers "not known" above for three populations (the tour, the `editor-core` corpus, the tilted cut; 36,792 leaves):

- **Crossed at width:** the incidence certificates (four sites, two of them not among the twelve lanes here), the quadrature lane (4,960 crossings in 159 corpus leaves; every leaf of the tilted cut) and the clearance engine (70 in 22 corpus leaves).
- **Never crossed at width:** `injective`, the loop winding, `section_bounds`, `ssi`'s enclose and certify, `spline_face`, `cell_region`, the volume walk's and the quadrature's re-entries (`from_computed`), and the clearance bounds `wire.rs` hands on.
- **What a lift decides:** a bisection whose deciding escalation is a read at plain `Interval` inside a `Sym` leaf is 0 of 813 (tour), 11 of 33,059 (corpus; the clearance margin) and 4 of 161 (tilted cut; `positive_volume_exact` in the quadrature lane, clear of the band at every member).

**The designers** (`probe/briefs/fork-wide-support/A-M29.md`, `B-M29.md`, `C-M29.md`), all three: the state (PR 8421's clause 3: over a parameter box a lane computes at the pair) does not change; the order and size of the work do. The row's price was set by lanes no population crosses.

**Re-cut:**
- The incidence certificates are their own row, first: `an-incidence-certificate-lifts-an-edges-residual-to-plain-interval-over-a-box`.
- **This row keeps the quadrature lane and the clearance engine**, and only if their deciding reads survive the bracket unit: the tilted cut's four are clear of the band at every member, the kind a value's true range cures. It is parked on the bracket row and the count is taken again when that lands.
- **The lanes never crossed stay here as their final state, unbuilt**, each until a driven population crosses it at width; building them now would be building for a case not yet met.
- **Re-priced** from P1 X (24 points) to P2 H: two lanes, conditional on a re-count. One designer would have kept the price with the triggers; the row's band says what is left in it once the incidence certificates are out.

## M29's report (2026-12-06): what a lift costs where it decides

`probe/briefs/M29-report.md` on `boxfinish/briefs`.

- **The quadrature lane:** 4 leaves of the tilted cut (the ±0.2 and ±0.4 roots and ±0.4's halves). `positive_volume_exact` reads one sign, clear of the band, at the centre and both ends of each; subdivision cures it (4 splits, no verdict).
- **The clearance engine:** 11 corpus leaves, all in two `m10_6_clearance_assertion` rows (`clearance_margin`, 54 undecided reads in 21 leaves). Whether the members answer is unknown: the clearance lane does not run at `f64`.
- **The cell region:** `cell_region_vertex_gap` is undecided at plain `Interval` in 62 reads over 21 corpus leaves, none of them the deciding read of a bisection.
- Outside the three rows that drive with the expression off, no other predicate is undecided at plain `Interval` inside a leaf, and the tour has none.
- Not run: the slow set and the ignored probes, the nightly's longer chains, and members past the per-drive budgets (1,565 corpus leaves, 137 tour leaves).

Signed: (BOXFINISH orchestrator)

## Weighed (2026-12-06, rounds 7 to 10 of the wide-support fork)

The same three designers; reports under `probe/briefs/fork-wide-support/` on `boxfinish/briefs` (`round-7-tier3.md` to `round-10.md`, `{A,B,C}-round-7.md` to `-round-10.md`). They crossed twice (round 8 on which lanes; round 9 on what a comparing reader gets) and hold one state after round 10:

- **A value that moves has one view of its ends.** For a value whose expression holds a parameter bracketed with real width, its ends, its certified bracket, its validity and a reported range are all the read door's enclosure, computed once per node per leaf. A reader that only compares (a box tree pruning) gets that same view; a second, cheaper projection was held by one designer and withdrawn (it brings the per-site question back). If pruning makes the door's cost material, the door's first method gets cheaper; no second view.
- **The lanes run at the pair.** A lane computes on geometry before it concludes; over a parameter box the only value to compute on is the pair, the chart cell's coordinates read as further bracketed symbols beside the parameters. The lift (`Interval::from_certified`, `lift::Certified*`) is not offered at the pair, by its bound. No lane is sorted into "may keep lifting": the line between cost and defect falls on quantities inside lanes (`ssi::certify` bounds a curve and also certifies a residual that is zero at every member). A pure pruning structure is not a lane: it takes ends and compares them. Until the lanes are generic, a lift at the pair reads the door's bracket: an interim, to be named one in the bracket unit.
- **Any other value is one real.** A value whose expression holds no parameter of real width (every node of a zero-width replay; fixed geometry inside a wide leaf) is read on its operation-by-operation interval alone. E6's "a witness and its zero-width replay record alike" then holds by construction. "Apply Ev's 2(a) to the zero-width record" was held by one designer and withdrawn: at a point the replay certifies the nominal build's own arithmetic.

This makes the census's reported-range, bracket-read and validity rows one change to the pair (the bracket unit), and makes this row and `param-box-certification-of-implicit-quantities` one design. M29 (crossings per lift by kind; bracket reads per leaf, pruning readers apart) orders the work and sizes the door's first method; all three say the state does not wait on it.

The text is on `[ev]` PR 8421 for Ev to see: E12's Decision (the condition, "any bracket taken of the value", and the sentence on any other value), E12's structural-question bullet, and `[scalars]`' roles sentence.

## Decided (2026-12-06, Ev on `[ev]` PR 8421)

Ev: "the concept is good, and i'm glad that the early numbers look alright!", with a request to reword E12's passage, which read badly as a sentence updated in place. The passage that landed is two paragraphs: a value that moves (its expression contains a parameter whose bracket in the box is wider than a point, even where the parameter cancels) is read through its expression, at one door; a value that does not move is read on its interval alone, and is one real except where it contains a value found by iteration in a box of real width (E12's frontier). All three designers signed the rewording; the iterated-value exception is a correction all three made to a defect the earlier text shared (`probe/briefs/fork-wide-support/reword-for-ev.md`, `reword-final.md`, `{A,B,C}-reword.md` on `boxfinish/briefs`).

The design question on this row is closed. What it waits on is the bracket unit (`bracket-reads-decide-outside-the-decision-door-with-the-expression-in-hand`), which brings the lanes' lifts to the door's bracket as a named interim; the lanes computing at the pair is `param-box-certification-of-implicit-quantities` and this row together.

## Built census of the lanes' bracket reads (2026-12-13, two-doors)

Built, not read or swept: `boxfinish/two-doors` sealed the bound of the 22 generic sites that read stored geometry's brackets as `Interval` (then `lift::Certified` and `Interval::from_certified` through `map_scalar`) to `f64` and `Interval` only, and propagated it up through every generic caller, one `cargo check --workspace --all-targets --all-features` per round, until it stopped at concrete trait impls. It stops at `Sym` and at the probe, through these impls:

- geom-brep `within_band.rs`: `ScalarLanes for Sym<T>` (`edge_operand`, then `stages`, then `read`).
- geom-brep `certify.rs`: `NurbsLane<Sym<T>>::admit_stored`; `curve_face/store.rs`: `NurbsLane<Probe>::admit_stored`.
- topo `props.rs`: `AtRestPolicy for Sym<T>` and `for Probe` (`quad_lane()`, `QuadLane::certified()`); `FinishedBody::Scalar` into the clearance engine; `validate.rs` `CertifiedLanes::held` (seven sites).

The functions the bound reached (42 functions and impls: 33 in geom-brep, 9 in topo), by file:

  - `geom-brep/src/carrier_net.rs`: `carrier_net`, `enclosing_net`, `framed_carrier_net`, `framed_span_net`
  - `geom-brep/src/certify.rs`: `at`, `impl NurbsLane<T>`, `run_checks`
  - `geom-brep/src/curve_face/spline_face.rs`: `isolate`
  - `geom-brep/src/edge_nurbs.rs`: `analytic_edge_limbs`, `analytic_rung3`, `curved_nurbs_limbs`, `nurbs_pair_limbs`, `plane_nurbs_incidence`, `plane_nurbs_limbs`, `residual_nurbs_limbs`, `tangent_touch_limb`, `tangent_witness_limb`
  - `geom-brep/src/fitted_lane.rs`: `impl FittedLane<T>`
  - `geom-brep/src/intersect/section_bounds.rs`: `tube_bounds`
  - `geom-brep/src/pcurve_cache.rs`: `impl Limb2Net<'c, T>`, `impl geom_core::CertifyHalf<T> for RowAtRest<'_, T>`, `limb2_offset_sup`, `read`, `touch_enclosure`
  - `geom-brep/src/ssi.rs`: `certify_rung3`
  - `geom-brep/src/ssi/certify.rs`: `analytic_limbs`, `carrier_chart_round`, `certify_branch`, `incidence_limbs`, `nurbs_limbs`
  - `geom-brep/src/within_band.rs`: `edge_operand`, `read`, `stages`
  - `topo/src/clearance.rs`: `ask`, `impl Question<T> for Bracket`, `lifted_rows`, `run`, `window_of`
  - `topo/src/props.rs`: `classify_body`, `impl QuadLane<T>`
  - `topo/src/props/quad_lane.rs`: `cut_face_lane`, `material_sign`

The 22 sites, which now read through one named read, `geom_core::scalar_map::Reads::read_brackets` (`CertifiedEnclosure::bracket_read`: the inclusion's point at `f64`, itself at `Interval`, the probe's `f64` point, and at `Sym` the value's own enclosure, marked owed to this row at its definition):

- topo `clearance.rs`: `carrier_lifted`, `posed_extents_holding`, `boundary_of`, `row_of`, `row_at_interval`, `iso_of` (through `certified_lift`'s `Lift::brackets`).
- topo `cell_region.rs`: `cell_region`, `lift_boundary`.
- topo `props/quad_lane.rs`: `closed_form` (2), `rotational_face` (2), `rim_face`, `lift_carrier`.
- geom-brep `carrier_net.rs`: `harmonic` (3); `pcurve_cache.rs`: `projected_hull_lane`, `fitted_lane`; `intersect/section_bounds.rs`: `witness`; `curve_face/spline_face.rs`: `Path::of`; `props/quad/projected_edge.rs`: `of_image`.

Nothing moved: this unit names the read and leaves every lane where it was; the lanes reading at the pair is this row and `param-box-certification-of-implicit-quantities`.

## The lanes' bracket reads, re-listed on the merged tree (2026-12-19, two-doors fix pass)

The list above is from 2026-12-13. This is the same census on PR 9104's head after it merged main at `4e3fa7b13b`. Each site reads through `geom_core::scalar_map::Reads::read_brackets` (or `_whole`), which is now opt-in per record. A loop edge and a traversed carrier are each read by one read of the whole record, no longer the carrier by its brackets beside a closure for the rest.

- topo `clearance.rs`: `carrier_lifted` (2), `posed_extents_holding`, `boundary_of`, `row_of`, `row_at_interval`, `iso_of`, all through `certified_lift`'s `Lift::brackets`.
- topo `cell_region.rs`: `cell_region`, `lift_boundary`.
- topo `props/quad_lane.rs`:
  - `closed_form` (the surface, and its loop edges through `certified_edge`);
  - `rotational_face` (a net, and its spiric and loop edges through `certified_edge`);
  - `rim_face` (its edges through `certified_edge`), which no longer reads a carrier itself;
  - `certified_edge` (one read of a `LoopEdge`), new with main's `certified_edge`;
  - `certified_traversed` (one read of a carrier and its span: the loop winding's, through `QuadLane::lift_traversed`).
  - `lift_carrier` is gone.
- topo `props.rs`: `region_carries`, through `QuadLane::lift_edge`.
- geom-brep:
  - `carrier_net.rs`: `harmonic` (2: a conic carrier, a spiric's frame);
  - `pcurve_cache.rs`: `projected_hull_lane`, `fitted_lane`;
  - `intersect/section_bounds.rs`: `witness`;
  - `curve_face/spline_face.rs`: `Path::of`;
  - `props/quad/projected_edge.rs`: `of_image`;
  - `ssi/certify.rs:2837`: `chart_partner_form` (`read_brackets_whole` of a frame at an `Exact` scalar).
- geom `curves/boxes.rs:172`: `lifted`, a conic carrier projected and then read as its brackets.

## `injective` is crossed at width (2026-12-20, EMBED)

M29 found `injective` never crossed at width. Two `editor-core`
documents cross it: `a_taken_slab_over_a_box_is_never_refused_as_a_flip`
(1 of 24 gate asks refused on the pair budget at `Sym<Interval>`) and
`witness_premises_rows::a_flip_on_a_body_with_a_round_hole_is_refused_named`
(10 of 20), with the embedding question asked at the gate and logged
(`work/embed/a-body-over-a-document-box-spends-the-pair-budget-at-its-plane-corners.md`).

- **The interim at the lift does not cure the slab.** A scratch switch
  that reads each value through the door's bracket at the clearance
  engine's lift (`CertifiedNoting::of` meeting the value with its
  expression's first-order enclosure) moved no verdict: each lifted
  value was tight, and `present_plane`'s chart image subtracted two of
  them (a vertex at the depth, the plane's origin at half of it),
  re-forming the width (`[0.35, 0.65]` where the members span
  `[0.45, 0.55]`).
- **Computing at the pair does.** `embed/docbox-pair-chart` computes a
  plane line edge's chart ends in the body's scalar and reads them
  through the door (`CertifiedEnclosure::door_bracket`): all 24 of the
  slab's asks are `Embedded`. That is this row's state for the one
  quantity, ahead of the lane at large.
- **Beside PR 9104.** Its `CertifiedEnclosure::bracket_read` is, at
  `Sym`, the numeric channel's own enclosure (owed here);
  `door_bracket` is the door's, read only where the value moves. When
  both are in, the bracket read at `Sym` is the place this row's
  interim lands, and the two should be one read.

- 2026-12-20 — moved from BOXFINISH to READREACH now that PR 9104 (the two doors) has landed (READREACH plan, "stays on BOXFINISH while PR 9104 edits that row").

## 2026-12-23: the bracket unit landed; open

`Interval::from_certified` at a moving `Sym` hands a lane the door's
bracket (`readreach/one-view-of-ends`), the interim this row names, marked
owed here at `bracket_read`. The final state, the lanes computing at the
pair, is unchanged and unbuilt. The count this row asked for once the
bracket unit was in is not taken: which bisections are still decided at
plain `Interval` inside a leaf is the unit's first step.
