# M30: the nominal point, at the scalar a box is read at (BOXFINISH probe lane 5)

Branch `boxfinish/probe-5` (never merged), cut from `origin/main` at
`13a8c849f`. Instrument: `crates/editor-core/src/m30_probe.rs`, switched by
`M30_PROBE_DIR`. Scripts: `probe/m30/`. Outputs: `probe/m30/out/`. Raw lines:
`out/raw-lines.tar.xz`. Every number is **measured** on that tree, locally, at
default eps, CI's profile (opt 1, line-tables-only, LTO off), unless it is
marked *read* (taken from code or a margin, not run).

## The instrument, and what changed from M13's

- **Top-level evaluation**: a call of `eval::evaluate` at `f64`
  (`eval/mod.rs`, the hook sits after the pin) that is not made from inside
  the hook, carries no seed and no `symbols`, has at least one node, and ran
  to its end. That is M13's definition. `evaluate_recorded` and
  `evaluate_running_pass_two` are not hooked; neither is called at `f64`
  in the suites.
- **Zero-width box**: the `f64` run's own box where it had one. Otherwise the
  drive witness's box: `ParamBox::of(analyzed_box(doc, default policy)).at_nominal()`,
  where every toleranced parameter is an axis spanning [0, 0] and every other
  parameter is fixed. A document with no tolerance therefore replays over a
  box of no axes, which is M13's "none". The replay keeps the `f64` run's
  options and runs serially.
  - `Sym<Interval>`: the drive's default dials, with a fresh `DriveMemo`
    under `with_session_memo_retry`.
  - Plain `Interval`: the same box and options (`M30_IV=1`), run in the same
    pass, so both scalars are compared on one tree and one population.
- **Distinct build**: content pin + the box given + whether a resolver was
  passed + the boolean sweep, deduplicated across processes.
  - **Not M13's key** (the `f64` strict log hash + the record hash). The raw
    counts below do not compare with M13's; the rates do.
  - Builds "at the nominal" = no box given, or a given box whose offsets are
    all zero. Some tests evaluate at offsets: the tour's plate-verdict grid
    and Monte Carlo samples, and a few `editor-core` rows (313 builds there).
    Those replay at their own point and are counted apart.
- **Driven**: `drive::witness_build` (drive and range search) writes the
  document's pin.
- **Changed from M13**:
  - Rewritten lean rather than ported. Standing, escalations and the
    symbolic counts are kept per node; M13's record of cells is not.
  - The box is the drive witness's, not "none".
  - The shape report (`sym::report`) is switched on for item 2's
    representatives (`M30_SHAPE`).
  - A third replay over a box of real width (`M30_WIDTH`) serves item 5.
  - Trace prints at three read sites (`M30_TRACE`): `geom-brep`'s
    `curve_pair/pose.rs` `route`, `geom`'s `curves/on_carrier.rs`
    `on_carrier`, and `topo`'s `star/order.rs` `order_sine`.
- **A variant tried and dropped**: making every continuous parameter an axis
  (`M30_BOX=all`). It is about 10x the cost of the `Sym` replay and ran out
  of memory at 3 test threads on a 74-test sample. On that sample it
  escalated in 1 build of 55, the same as the chosen box, but 9 Fillets
  failed with `SurgeryInvariant`. Not taken further.
- **Population**:
  - `editor-core`: CI's set, 3,261 tests. 1,841 of them reach a top-level
    `f64` evaluation. 20 tests are red only under the probe; all 20 pass
    with it off (listed in `out/editor-core-red-under-the-probe.txt`). The
    `m10_5` clearance rows and `product_finishes_once` count evaluations,
    and `seat7_sweep_lowering::one_declared_radius...` was killed for memory.
    Their lines up to the failure are in the data.
  - Tour: CI's set, 99 tests, all green. The `eps_1e_12` row's two child
    processes are excluded (not default eps).
- **Times** (measured; the 4-core box ran nothing else):
  - `editor-core` pass: 1,307 s wall at 3 test threads.
  - Tour: 1,757 s, of which the 1e-12 row took about 29 min.

## 1. Headline

| | editor-core | tour |
|---|---|---|
| distinct builds (at the nominal) | 3,572 (3,259) | 2,119 (583) |
| `Sym<Interval>` holds an escalation at the nominal | **233 (7.1%)** | **3 (0.5%)** |
| ... of which `f64` also escalates (same or another predicate) | 123 | 0 |
| ... `f64` decided, every node built | **110 (3.4%)** | 3 |
| plain `Interval`, same tree and builds | 316 (9.7%; 182 `f64`-clean) | 42 (7.2%) |
| M13 at plain `Interval` (`aebe03a2a`, its key) | 2,394 / 11,028 (22%) | 51 / 95 (54%) |
| a node's standing differs from `f64`'s, `Sym` | 39 | 33 |
| ... the same, plain `Interval` | 27 | 1 |
| M13, plain `Interval` | 246 | 5 |

- **Standing at `Sym<Interval>`, first differing node.** Every one builds at
  `f64` and fails at `Sym`.
  - Fillet 18: `SurgeryInvariant`, "a band reached the mint with no
    spine-regularity token for its own spine, or with one it does not need"
    (`sweep/src/blend/battery.rs:311`). **No escalation is logged, and
    `Interval` builds every one.**
  - Loft 7: `CarrierWeightNotAPoint` / `CarrierKnotNotAPoint`, no escalation
    (M13's A6, at both scalars).
  - Split 7: `OrderEscalated`.
  - Measure 3: `MeasureUnsupported` "gap", no escalation.
  - Profile 2, Union 1, Datum 1.
  - On the tour, all 33 are the Fillet `SurgeryInvariant`, from the teapot
    and gallery documents.
- **Plain `Interval`, first differing node**: Split 14, Loft 7, Profile 5,
  Fillet 2 (`DescriptionUncertified`), Union 1, Extrude 1, Datum 1.
- **How the first predicate changes from `Interval` to `Sym` on one build**
  (`out/iv-to-sym.txt`):
  - `chart_singularity_nearer` (54 at `Interval`): decided at `Sym` in 37.
    In 9 a `Sym` node fails with nothing logged; 4 move on to `germ_side`
    and 3 to `chart_singularity_in_span`.
  - `pcurve_span_covered` (27): decided at `Sym` in all 27.
  - `split_join_order_u` (5): decided in all 5.
  - Every other predicate is the same at both scalars.
- **The tour off the nominal**: the plate-verdict grid's 512 zero-width boxes
  at offsets all escalate (`curve_carrier_gap` on the cut plate's
  `Subtract`) at both scalars.

## 2. By first escalated predicate (`Sym<Interval>`, 233 builds at the nominal, to 95%)

"f64" counts the builds where `f64` is clean / escalates the same predicate /
escalates another. "Tier" is what the symbolic tier did, from the shape
report on the representative (`out/representatives.txt`). Margins are the
`Sym` lane's; the band is zero 1e-9, escalate 1e-8 unless said.

| predicate | builds | f64 | margin held | tier | why not decided at a point |
|---|---|---|---|---|---|
| `curve_pair_pose_parallel` | 126 | 80/6/9 | `Invalid` | not asked (domain violation; form `⊥`) | **traced**, below |
| `germ_side` | 29 | 0/29/0 | [0, 0]: a `Zero` that a nonzero gate refuses | ran, returned Zero (`Symbolic`, enclosure ±7.9e-47) | **traced**, below |
| `curve_carrier_gap` | 20 | 20/0/0 | [0, 0.114] (rep.); [0, 0.424] | ran, proved nothing (`NumericZero`, a form of `sqrt(cos(atan2(...)))`) | **traced**, below |
| `mate_chart_pole` | 15 | 0/15/0 (`f64` fails) | [4.4183e-9, 4.4183e-9], wholly in band (terminal sliver) | ran, proved nothing | read: fixtures at the pole band's edge |
| `link_offset_tie` | 5 | 2/1/2 | `Invalid` | not asked (3 `Invalid`, 24 proofs elsewhere) | read |
| `curve_pair_pose_clear` | 4 | 0/4/0 | [-1e-8, -9.999997e-9], straddles the escalate edge | no decision on the `Sym` path | read |
| `curve_carrier_piece_clear_by` | 4 | 0/4/0 | [-7.8359e-9, -7.8359e-9], in band (sliver) | no decision on the `Sym` path | read |
| `plane_eq_offset` | 4 | 0/4/0 (`f64` fails) | [2.0e-9, 2.0e-9], in band (sliver) | ran, proved nothing | read: "blocks a sliver apart" fixtures |
| `chart_singularity_in_span` | 3 | 3/0/0 | [-1.885, 8.0e-16]; band zero 5e-324 | no decision on the `Sym` path | read: the enclosure spans to the far end of the span |
| `bool_contact_vertex` | 2 | 0/1/1 | [9.9988e-10, 1.0001e-9], straddles the zero edge | ran, proved nothing | read |
| `assert_bound` | 2 | 0/2/0 | [-3.0e-9, -3.0e-9], in band | ran, proved nothing | read: an assertion at its bound, on purpose |
| `split_join_frame_axis` | 2 | 2/0/0 | [-2.53e-14, 2.52e-14]; band zero 5e-324 | ran, proved nothing (form with frozen atoms) | read: a tie against a band no enclosure fits |
| `mate_slides_independent` | 2 | 1/0/0 | [9.99999999999994e-9, 1.0000000000000058e-8], straddles escalate | ran, proved nothing | read: a "nearly parallel" fixture |
| `dihedral_arm` | 1 | 0/1/0 | `Invalid` | not asked; the form holds `sqrt(-1)` | read: a root of a negative |
| `path_corner_reach_arc` | 1 | 1/0/0 | [-9.42, 15.71] | ran, proved nothing | read: an angle reduced by `floor((π + atan2(...))/2π)` whose enclosure straddles a branch |
| `path_junction_turn` | 1 | 1/0/0 | [9.999999999999999e-9, 1.0000000000000004e-8], straddles escalate | ran, proved nothing | read: built to do this (`f64_lane_validates_once::a_margin_definite_at_f64_and_indeterminate_at_interval...`) |
| `kc_sphere_on_axis` | 1 | 0/0/1 | [5.55e-15, inf], a gate that passes only `Zero` | ran, proved nothing | read |

"No decision on the `Sym` path" means the shape report recorded no decision
of that predicate: it is read through another door than `Sym::sign_within`
(not traced which).

**The three traces** (`out/traces.txt`):

- **`curve_pair_pose_parallel`**: `route`, `curve_pair/pose.rs:1448-1451`,
  called from `line_line` with `rate = s / |u1·u2|` (`pose.rs:1567`).
  - The representative (`dm4_reads_key_booleans::a_union_of_a_read_with_itself...`)
    holds two perpendicular line spans meeting at one point: tilt [1, 1],
    `u1·u2` = [0, 0], overlap length 0, offset 0.
  - At `Interval` the rate is 1/[0, 0] = NaN (decoration `Trv`), so the
    margin is `Invalid`. At `f64` the rate is +inf, and the margin, −inf,
    decides Negative; the route then falls through to the gap and the tilt.
  - The node builds anyway (124 of 126): the escalation is an argument that
    fell through, and it stays on the log.
- **`germ_side`**: `order_sine`, `topo/src/star/order.rs:96-104`.
  - The two germs are antiparallel: g = (1, 6e-17, 0), h = −g.
  - (g×h)·n reads exactly 0.0 at `f64` too, and `decide_nonzero` refuses
    the `Zero` in both lanes. At `Sym` the tier proves it zero.
  - The caller then places the germ by its sense (`place`, `order.rs:122-133`).
  - All 29 escalate the same way at `f64`, so this is not a box-lane
    escalation where `f64` decides.
- **`curve_carrier_gap`**: `Foot::on_carrier`, `geom/src/curves/on_carrier.rs:197`.
  - Representative: `lib_g17_shell_node::a_sealed_shell_over_a_revolved_ball...`.
  - The foot's parameter on a circle encloses one whole turn,
    [-3π/2, π/2], at `Interval` and at `Sym`, so the gap is [0, 0.114].
  - The clearance read after it then decides Positive ([0.0806, 0.0806])
    and the call returns `Off`, yet the gap's escalation stays on the log.
  - Why the foot encloses a whole turn: not traced.

## 3. Which documents these are

- **None of the 233 escalating builds is a document any row in the CI sets
  drives.** 66 driven documents (198 builds) in `editor-core` and 1 on the
  tour; none of their builds escalates.
- **None of the 233 has a toleranced parameter**: every escalating replay ran
  over a box of no axes, so no drive can run over these documents as they
  stand.
- **Tour exception**: the cut plate is driven by a nightly row outside the
  CI set (`tolerance::tests::the_cut_plate_evaluates_over_its_study_box...`;
  read from the profile's filter). Its toleranced build escalates at every
  grid offset (`curve_carrier_gap`, 512 builds); the gallery's untoleranced
  copy escalates at the nominal (3).
- **123 of the 233 escalate at `f64` too**: documents built at the band on
  purpose.
  - `germ_side` (29): splits through a notch or pinch tip
    (`split_pinch_keeps`, `union_pinch_member_order`).
  - `mate_chart_pole` (15): poses at the pole band's edges
    (`face_chart_and_signed_depth`, `datum_carriage`).
  - Slivers: `plane_eq_offset`, `curve_carrier_piece_clear_by`,
    `assert_bound`.
  - `curve_pair_pose_clear` (4).
  - 15 of the `curve_pair_pose_parallel` builds.
- **110 are `f64`-decided, every node built.** This is ordinary authored
  geometry.
  - `curve_pair_pose_parallel` 80: profiles extruded, placed and unioned,
    intersected or subtracted, where two line edges meet square at one
    point. 37 files, among them `emit_boolean_vertex_keys`,
    `emit_shared_rim_several`, `union_member_orders_decide_alike`,
    `g_family_review_rows` and `wire_legal_union_refusals`.
  - `curve_carrier_gap` 20: the die's composed selection (12 and 10 tests on
    two documents), a slot across a sunk boss, a shell over a revolved ball
    (`m6_composed_node`, `emit_union_borders`, `lib_u7_select`).
  - `chart_singularity_in_span` 3: a holed plate chamfered all round
    (`edit_bore_chamfer`).
  - `split_join_frame_axis` 2: a split through a reflex corner or a vertex.
  - `link_offset_tie` 2: a `gap` measure on real bodies.
  - Singles.
- Verbs and features per predicate, with 6 test names each:
  `out/item3.txt`.

## 4. Held or new (open rows; `out/item4.txt` lists every open row that names each)

| predicate | the open row that holds it |
|---|---|
| `curve_pair_pose_parallel` | **no row** holds the NaN rate. `cpair/the-pose-screens-clear-and-parallel-record-minus-k-eps...` names the margin's k-lint form only |
| `germ_side` | no row for the refused `Zero` that the caller resolves by sense. Rows naming the predicate are seam-germ and spline-foot readings |
| `curve_carrier_gap` | `boxfinish/a-foots-overruled-gap-escalation-stays-on-the-log-where-its-clearance-reads-the-point-off` (P3): the traced case exactly. Its "none inside a drive" holds for the CI sets, but not for the cut plate's nightly drive |
| `mate_chart_pole` | `msolve/a-mate-just-outside-the-pole-band-moves-its-copy-by-a-sliver-of-tilt` (an authoring lint, not this) |
| `link_offset_tie`, `mate_slides_independent`, `path_corner_reach_arc`, `kc_sphere_on_axis`, `curve_face_pose_kappa`, `trace_reaches` | no row |
| `curve_pair_pose_clear` | `conic/a-far-centred-conics-point-is-decided-against-an-in-box-point...` (not this pose) |
| `curve_carrier_piece_clear_by` | `conic/a-centre-held-far-conics-touch-is-dropped...` (not this) |
| `split_join_frame_axis` | `cleavetail/split-escalations-end-a-poisoned-margin-in-the-plane-lever` names it (a poisoned margin; this one is a ±2.5e-14 tie, so not this) |
| `plane_eq_offset`, `chart_singularity_in_span`, `assert_bound`, `bool_contact_vertex`, `dihedral_arm`, `path_junction_turn` | only fixture or k-lint rows; no row for the escalation itself |
| Fillet `SurgeryInvariant` at `Sym` only (not a predicate) | **no row** |

The two-parameter plate's junction margin (`props_chart_junction_closed`,
`props_meridian_on_surface`; parked row
`boxfinish/the-two-parameter-plates-volume-refuses-on-a-junction-margin-that-is-not-a-number`)
appears on no escalation in either population, in either lane: it is a
drive-leaf margin, not one at the nominal.

## 5. The same documents with a little width (`out/item5.txt`)

**How the ten were chosen**: `Sym`-escalating builds whose `f64` run decided
and built every node (so not band fixtures), ranked by how many tests
evaluate the same document, keeping each predicate's top document. That
gives the die's composed selection (2 documents), the slot across a sunk
boss, the `gap` measure on real bodies (2), the holed plate chamfered all
round, the reversed-via fillet arc, and three box unions meeting square
(`curve_pair_pose_parallel`).

**The replays**: each document at `Sym<Interval>` over a box of half-width
1e-6 on its first continuous parameter. That parameter is a length (a
placement offset, nominal 0, -1 or 0). Every document has one, but it is not
chosen for its relevance to the escalating site.

- **Control**: the same parameter as an axis at width 0 (a symbol, no width)
  reproduces the zero-width replay exactly in all 10. What changes below is
  the width.
- **Nothing decides at 1e-6 that escalated at zero width.**
  - 3 keep the same escalation set: the `gap` measure (2) and the
    fillet-arc profile.
  - 3 add predicates: the three unions add `curve_pair_meet_same`, and one
    also adds `curve_pair_pose_gap`, `bool_overlap_cut_order` and
    `curve_pair_span_end_chord`.
  - 4 change and **fail a node that built at zero width**:
    - the die (2): its `Subtract` fails with `CrossingInsertion` /
      `DescriptionUncertified`, on `pcurve_closed_bound` and
      `pcurve_closed_miss`;
    - the sunk-boss slot: its `Subtract` fails with `EdgeOnFaces`
      escalated;
    - the chamfered plate: its `Chamfer` fails with `DescriptionUncertified`,
      on `carrier_on_surface_2`.
- **Times** (measured, alone): 0.3 ms to 2.1 s per widened replay.

## 6. Standing that differs at `Sym<Interval>` with no escalation logged (the orchestrator's addition)

Trace prints are in `geom`'s `SpineRegular::certifies` (`surfaces.rs`),
`geom`'s `net::weight_channel`, and `sweep`'s `skin.rs` arc weight. Outputs
are in `out/fillet-loft-traces.txt`.

**Fillet, `SurgeryInvariant` "no spine-regularity token" (18 in
`editor-core`, 33 on the tour). One cause, traced.**

- **Measured in 10 of 10 `editor-core` test files** (one test each: the
  `blend5_*` rows, `edit_ladder_rim`, `edit_bore_two_rims`, the die's
  composed selection, `m6_composed_node` and others). Not traced on the
  tour's 33 (teapot and gallery), which only share the refusal text.
- **Where the lanes part**: predicate 3 (`spine_regularity`,
  `sweep/src/blend/battery.rs:736`) mints a `SpineRegular` token at every
  scalar. The post-battery mint (`ArmRecord::mint`, `blend/arms.rs:443-460`)
  takes the token only if `token.certifies(spine, tube, band)`
  (`geom/src/surfaces.rs:659`), which compares the record's spine and tube
  with the token's by `same_number`: `Real::same_value`, else `a − b`
  read ≤ 0 both ways.
- **What each scalar answered** (representative
  `blend5_r1_probes::a_cone_on_cone_rim...`): the spine radius encloses
  [0.94572843310698 48, ...884], the token the same enclosure, and the tube
  [0.04, 0.04] in both.
  - `f64`: same bits, true.
  - `Interval`: `same_value` is `same_enclosure`, true.
  - `Sym<Interval>`: `same_value` is false by its impl
    (`geom-core/src/sym.rs:5548`: "a scalar whose derivations are its
    record ... answers false"). The fallback `a − b` reads
    [-3.55e-15, 3.55e-15], which `le_zero` does not decide. The spine does
    not certify, though the tube does ([0, 0]), so the mint refuses
    `Unminted::Unregulated` with nothing logged.
- **Across the 10 files**: every one fails on the spine, with a symmetric
  difference of ±2.1e-16 to ±6.2e-15 (the spine's own rounding width); the
  tube is a point every time. No `Interval` `certifies` returns false.
- **Held**: **no open row.** The row naming the token's refusal words
  (`germ/the-post-battery-mint-and-p3s-spine-refusal-name-their-edge-on-no-row`)
  is about naming the edge. The nearest neighbour,
  `inlane/held-value-equalities-decided-on-the-value-channel` ("at `Sym`
  they hold only at the witness"), is about NURBS value equalities, not
  this site.

**Loft, `CarrierWeightNotAPoint` (6) and `CarrierKnotNotAPoint` (1). It fails
at both box scalars (`Interval` too), so it parts from `f64`, not between the
box lanes. Traced for the weight.**

- **Measured in 3 of 3 weight files** (`loft_section_ids::a_lofted_half_turn...`,
  `e6_split_reads_interval::a_deciding_node...`,
  `eval10_section_reads_the_nominal::...`).
- **What each scalar answered**: an arc section's sweep θ = π.
  - `f64`: θ = 3.141592653589793 and the weight cos(Δ/2) = 0.7071067811865476,
    a point.
  - `Interval` and `Sym`: θ encloses [3.1415926535897913, 3.141592653589795]
    (π's enclosure), Δ = θ/2 encloses
    [1.5707963267948957, 1.5707963267948974], and the weight encloses
    [0.7071067811865468, 0.7071067811865482].
  - `geom::net::weight_channel` (`net.rs:200-216`) takes only point weights,
    so weight 1 refuses (`skin.rs:783-785` says so: "until C6's S4/S5").
- **The knot case** (`names::emit_topo::rim_holding_rows::a_spline_edge_is_a_line_of_its_own`):
  not traced. *Read*: `geom-core/src/spline/knot_values.rs:289`, an interior
  averaged knot wider than a point.
- **Held**: `inlane/an-enclosure-carrier-holds-point-weights-and-knots`
  (open), for both.

## Not measured, and why

- **CI sets only.** The 604 slow `editor-core` rows and the 12 nightly tour
  rows are left out. M13's 3,302 and 98 match the CI sets' sizes.
- **No M13-keyed count**: the record instrument was not ported.
- **Partly traced**: why the circle foot encloses a whole turn; which door
  reads `chart_singularity_in_span`, `curve_pair_pose_clear` and
  `curve_carrier_piece_clear_by` off the `Sym` path; the tour's 33 Fillets;
  and the Loft's knot case.
- **Hosted CI**: local runs only.
