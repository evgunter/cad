---
id: the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build
kind: issue
title: "Finish raises a meeting between two solids that no record backs and no assembly has reported (plan step 5)"
status: open
opened: 2026-11-18
priority: P1
cost: M
---


**What is left (2026-12-24).** Only the meeting between two solids: the
last section says why, and the in-solid counts below are history.

`plan.md`'s step 5, as a row, with the measurement `embed/records`
took when it built the type
(`a-finished-body-holds-its-contact-records-at-every-door`, 2026-11-18).

## Where the code stands

A finished body holds its records and `finish` is its one constructor.
The gate confirms every record it is handed and nothing else: it runs
the census's confirmation direction over those records
(`census::confirm_only`, called from `AtRestBody::validate` in
`crates/topo/src/validate.rs`): a record the census read and did not
confirm refuses at that door, and one no lane reads is held on its
citation with the body at `Bar::Tier3`. It searches for no meeting, so
it raises none that no record backs, and with no record it reads
nothing.

## Measured: the gate flipped on main (2026-12-07)

Hosted `probe.yml` on `origin/main` @ `dd11fe763` (the census meter
added, the flip as a scratch commit on it), the `ci` profile, slow set
included, over topo, sweep, editor-core and pncad-py's Rust tests.
Variants, in `AtRestBody::validate` after `census::confirm_only`:

- **(i)** `census::census_and_certify` over the body and its records,
  refusing every finding;
- **(ii)** the same, exempting a finding whose two cells lie in two
  different solids (`census_finding_solids`, falling back to the
  finding's own cells);
- **(ii′)** (ii) with the census's shared-bounds exemption off
  (`census.rs` `ee_collinear_lane`, `(low, high) == (Shared, Shared)`
  dropped): step 3's slate under the flipped gate.

Movers are rows red under the variant and green on the base at the
same ε (a row red on both is not counted; the base's own reds are
main's: 6 topo at default ε, 64 at 1e-6, 25 editor-core at 1e-12).

| ε | (i) | (ii) | (ii′) |
|---|---|---|---|
| default | 336 | 89 | 173 |
| 1e-6 | 348 | 109 | 193 |
| 1e-12 (topo, sweep's fast set, editor-core and pncad-py) | 216 | 64 | 126 |

Not run: sweep's slow set at 1e-12 (three attempts lost their hosted
runner to memory or produced no log: the probe builds integration tests
at opt-level 0, where the nightly's 1e-12 priority rows run for hours;
`a-pr-whose-diff-edits-the-cylinder-sphere-frame-rows-runs-its-slow-set-step-for-hours`
in `work/ciw/`). The default row ran in three jobs (topo; sweep; editor-core and
pncad-py); (ii′)'s sweep job reached the probe's 3-hour limit with one
of its 4,310 rows unfinished. One row was measured alone because it takes the runner
down under every variant:
`docm9_range::the_directed_search_proves_ground_on_the_plate_the_level_drive_cannot`
(`under-the-flipped-gate-the-plates-interval-range-search-exhausts-the-runners-memory`,
closed as moot: the test is gone).

**(ii), by cause** (rows; default / 1e-6 / 1e-12), each with the row
that holds it:

- **Curved meetings the census has no lane for** (`CensusUnsupported
  … MeetUnread(Unsettled(…))`, 19 / 39 / 15): the curve-pair meters
  `curve_pair_pose_basin` (20 at 1e-6: `contact_edge_must_carry`
  ×2 and its review probes ×5, `blend_recourse_followability` ×2,
  the band rows' bores and dimples, `must_carry_rule`,
  `bool5r1_probes`' lune) and `curve_pair_pose_level_arc`, held by
  `work/cpair/curve-pair-polish-meters-refuse-shallow-meetings.md`;
  `Exhausted` on lofts, spirics and spline operands (15:
  `a_lofts_chart_ends_read_as_placed` ×3, `spiric_rim` ×5,
  `spline_spiric_operands` ×2, `germ_plane_torus_spiric` ×2,
  `m6_loft_body`, `a_split_and_reminted_loft_holds_its_volume`), held
  by `work/cpair/the-curve-pair-walk-exhausts-on-an-end-meeting-at-a-coarse-band.md`
  and `work/cpair/the-census-meeting-read-exhausts-on-an-imported-spiric-rim-at-a-coarse-band.md`;
  the fillets the same meters stop (`band_planar_oblique_fillet`,
  `contact_edge_must_carry::the_contact_recourse_is_followable_at_each_site_kind`,
  "an edge could not be checked") and the revolved notch at
  `Interval` (1e-12), the same; `review_blend_k_rk_probes` ×2's plain
  extrude. ATREST's curved count
  (`work/atrest/the-census-cannot-settle-a-curved-edge-edge-count-on-a-splits-sliver-sides.md`)
  is the same lane from the split's side.
- **In-band escalations on curved pairs** (20 / 21 / 7):
  `the-census-escalates-in-band-on-curved-pairs-doors-build` (filed
  here, closed as moot; findings between two solids are
  `work/censusread/an-escalated-census-finding-names-no-pair.md`'s).
  The turned sliver at 1e-12 (`a_rigid_turn_keeps_a_slivers_volume`)
  is `a-split-side-whose-census-escalates-in-band-refuses-as-not-at-rest`.
- **A fold on one contact line leaves a vertex on an edge or face
  unrecorded** (13 / 13 / 13; `three_solids_on_one_line` ×12,
  `union_member_orders_decide_alike`):
  `a-fold-of-prisms-on-one-contact-line-leaves-a-vertex-on-edge-unrecorded-in-its-union`
  (filed here).
- **A subtract (or union) leaves a vertex on a face of its own result
  unrecorded** (5 / 5 / 4; the hanging pyramid,
  `rest_zip_admission`'s reflex site):
  `a-subtract-leaves-a-vertex-resting-on-a-face-of-its-own-result-unrecorded`
  (filed here).
- **A union bridging rods leaves their tangent line unrecorded**
  (4 / 4 / 4; `face_face_touch` ×2, `union_fold_face_face_touch` ×2):
  `a-union-bridging-rods-or-a-slab-across-their-touch-line-leaves-the-tangent-line-unrecorded`
  (filed here).
- **A slit's flush partner** (1 / 1 / 1;
  `a_partner_flush_beside_the_keel_unions_with_the_slit_at_tier_three`):
  `a-union-beside-a-slit-misses-an-edge-overlap-record` (closed: both
  witnesses carry their records now).
- **The near-tangent pierce poses** (2 / 2 / 1):
  `work/splitdoor/main-red-near-tangent-pierce-poses-w60-a4-census-undecidable-at-1e-6.md`.
- **A boundary crossing itself, undecided** (3 / 3 / 2; a rod in a
  bore, a ball resting at its pole, a rim flush in its partner's top):
  the rod in a bore is read since 2026-12-23, the ball is
  `work/censusread/two-whole-tangent-planes-on-one-plane-refuse-though-their-bends-part-them.md`,
  `work/parting/a-rim-on-a-spun-balls-seam-ships-one-edge-tier-3-prime-cannot-read.md`.
- **Rows that pin today's gate finishing a self-touching body** (9 / 8
  / 5; the fixtures finished bare, the fin crown, the false record held,
  the chain whose legs meet, the spine past a full turn, an injectivity
  row that pins which finding a failing body is told):
  `rows-that-pin-todays-gate-passing-a-body-that-touches-itself-flip-with-it`
  (filed here). Not defects: the flip PR rewrites them.
- **The census's decisions in a node's verdict log** (11 / 11 / 11;
  `tier3_tests`' decision record, the recourse words, the diagnosis
  digest, the resolve ladders, the interval leaves that now part from
  their witness): `a-census-run-at-a-door-moves-a-nodes-verdict-log-diagnoses-and-witness-replay-parity`
  (this measurement's rows added there).
- Noise, not the gate: `square_search`'s fuzz (a fresh seed each run),
  `review_5956_r2_probes::r2_pit_secants` (1e-6).

**(i) adds** (default / 1e-6 / 1e-12: 247 / 239 / 152) the meetings
between result solids: `CensusUndecidable { MayOverlap }` (125 at
1e-6, REACHHOLD's
`work/reachhold/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`
for the Boolean's own verdict), flush seats and stacked solids read as
an unrecorded `ConformalPatch`, and multi-solid fixtures finished bare
whose solids interfere. The flip as this row defines it (every
finding) waits on that lane too.

**(ii′) adds** (default / 1e-6 / 1e-12: 84 / 84 / 62) only
`UnrecordedContact { EdgeEdgeOverlap }`: the slit, pinch, ring and
split rows whose coincident edges the exemption backs today
(`a_keel_on_the_floor_subtracts_as_a_slit`, `a_ring_crossed_along_its_line_…`,
`a_slit_tip_at_a_cone_apex_…`, `split_pinch_keeps`, `m3_pr3_split`,
`a_doubled_line_does_not_revert`, `edges_lying_in_a_face_part_…`).
Held by `the-booleans-slit-and-pinch-lanes-write-no-edge-edge-record`,
`the-booleans-straight-slit-and-pinch-lanes-record-no-edge-edge-pair`,
`a-splits-curved-pinch-along-a-closed-keel-records-no-edge-edge-pair`;
`heldrecords/doubled-line` measures the same slate under today's gate.

**Gone since 2026-11-18**: the split's own unrecorded touches
(`split_pinch_keeps` ×5, `a_keel_wrapped_at_both_ends_splits_as_a_ring`,
`a_vertex_on_a_grazing_plane`; PRs 7481, 8628 — they return only with
the exemption off), `three_solids_on_one_line::the_plate_joins_an_edge_lying_in_a_face_as_one_body`,
`sliver_shell_role`, `join_pierce_runs_sweep`, and the editor-core rows
`resolve_upstream_scope` ×2 and `edit_ruled_carve`. Still there: the
lane-less extrudes, lofts and fillets, the bridged rods, the
near-tangent pierces, the fixtures finished bare, the verdict-log rows.
New since: the fold on one contact line (12 rows), the hanging pyramid,
the in-band curved escalations, the interval leaves.

**Cost of (ii)**, the cleanest leg (1e-6, all four crates, 13,556
rows, one hosted runner each): test wall 3,184 s → 3,953 s (+24%),
summed test time 12,691 s → 15,727 s (+24%), census
(`census_and_certify`) 60,636 → 415,412 calls (6.9×), its summed time
173 s → 732 s. editor-core and pncad-py at 1e-12: 25,210 → 220,117
calls, wall +6%. sweep, editor-core and pncad-py at default ε:
49,489 → 374,236 calls. Hosted runners differ run to run, so a wall figure
is good to about ±10%.

## Owed before the flip

Each cause above has its row; the flip waits on every one but the
pins and the noise. In order of size at 1e-6: the curve-pair meters
and the walk's budget on lofts and spirics (CPAIR), the in-band
curved escalations, the fold on one contact line, the census's
decisions in verdict logs (words, and whether they belong in the log),
the hanging pyramid's and the bridged rods' unrecorded touches, the
self-touch at a seam. The interval range search's memory
(`under-the-flipped-gate-…`) is a cost, not a refusal, and blocks the
flip the same way. Before the flip as this row defines it (every
finding), the cross-solid lane too; before the shared-bounds exemption
comes out, the slit and pinch lanes' records.

The flip itself is `AtRestBody::validate` running the whole census
(`census::census_and_certify`) where it runs `census::confirm_only`
today, and refusing on every finding (variant (i)); variant (ii) is
the same minus findings between two solids.

**`finish(Built::of(Body::clone(&finished)))` drops true records,
silently** (PR 7124's reviews, 2026-11-23). A finished body's clone
handed back to the gate bare finishes with no record though the body
it was cloned from held some, and the result reads `Bar::Tier3` like
any body with none
(`topo review_7124_delta_probes::probe_d3_ways_round`: a corner kiss's
clone, one record held, none after). Nothing refuses it because no
gate searches a body for a meeting its records do not state, which is
this row; when the gate is flipped, that call refuses
`UnrecordedContact`, and until then it rests on every door spelling
what it hands (`Built::of` is greppable) and on the mutants in PR
7124's body.

## 2026-12-06 — a dropped record passes the Boolean's gate (PR 8487's review)

PR 8487's reviewer showed, under a mutant that drops every record `part_riders`' re-read lands, a Boolean result missing three real contact records (a vertex on the top at the lying end, the lying edge in the top, an apex resting on the top away from the slit) passing `boolean::ops::gate` and returning `BooleanResult::Body`; only tier 3′ (`validate_pseudomanifold`) reported them `UnrecordedContact`. README tier 3 (iii): such a contact inside one op's result is that op's defect, refused typed. This is the flip's population, not a new class: until the gate raises an unbacked meeting, a carry that drops a record is caught only by a row that asserts 3′. Probe: `heldrecords/review-zip-stale-dbec14` @ `71f05b9b7`, mutant M5.

## 2026-12-06 — an operand finished again with no record carries none (PR 8483's review)

PR 8483's reviewer showed, the same on main as on that branch: a body
that holds records, finished again holding none
(`topo::finish(Built::of(body.into_body()))`), reads `Bar::Tier3`, and
`subtract(stripped, plate)` then builds at bar `Tier3Prime` while
`validate_pseudomanifold` on the result reads `UnrecordedContact` for
the contact the stripped operand no longer records. A result's bar
ignores its operands' bars: the op's gate confirms the records it is
handed and searches for no meeting they do not state. Same population
as the section above. Probes: `heldrecords/review-records-on-operand-4577bf`
@ `c6b1973d1`.

## 2026-12-07 — the split's census is scoped to what the split made

The split's census reads only what the split made. Ev's PR 7068
decision 3 (`work/bypiece/an-op-over-an-assembly-answers-only-for-what-it-made.md`)
rules that an op over an assembly answers only for what it made: cells
carried unchanged between two pieces keep their meeting unread. So
the split's door runs its census over the cells the split made against
the rest, as a `⊔`'s gate censuses only between its arrivals
(`AtRestBody::validate_assembled`). It does not run a search over each
whole side. A whole-side search re-raises the assembly's own overlap on
the split's side. Measured 2026-12-07 (`heldrecords/split-3prime-gate-measure`,
every ε): editor-core `ops_over_an_overlapping_assemble`
`a_split_of_the_crossed_bars_keeps_each_bars_pieces_and_the_one_finding`,
`a_split_of_a_tee_whose_end_lies_inside_its_neighbour_refuses_today`
(now `..._splits_each_piece`, which builds since PR 9739)
and `a_whole_body_boolean_of_a_side_holding_both_crossed_bars_refuses`
refuse `InstanceInterference`, `SameSideInterference` and
`UnrecordedContact { EdgeFacePierce }` between the two bars.

## 2026-12-07 — blockers before the flip at the split's door

Measured by `heldrecords/split-3prime-gate` (that row's 2026-12-07
section has the slate).
Each is open, banded P1 or above (a blocker takes the band of the row
that waits on it):

- the operand fixture that touches itself and is finished bare:
  `the-figure-eight-plate-fixture-touches-itself-along-its-pinch-and-is-finished-with-no-record`;
- the vertex-on-face record for a one-run ON vertex inside a section
  face (cause B's residue):
  `a-split-leaves-an-on-vertex-of-one-run-touching-its-section-face-unrecorded`;
- the curved pinch's two closed circles, recorded:
  `a-splits-curved-pinch-along-a-closed-keel-records-no-edge-edge-pair`;
- E, curved faces of two solids within reach:
  `work/reachhold/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`;
- C, a curved edge pair on ordinary curved sections as well as slivers:
  `work/atrest/the-census-cannot-settle-a-curved-edge-edge-count-on-a-splits-sliver-sides.md`;
- D, an in-band escalation typed as an escalation:
  `a-split-side-whose-census-escalates-in-band-refuses-as-not-at-rest`;
- the verdict log's class:
  `a-census-run-at-a-door-moves-a-nodes-verdict-log-diagnoses-and-witness-replay-parity`.

## 2026-11-18 — the gate flipped early (embed/records, one box)

One box, CI's build, the `ci` profile at default ε, 17,185 tests.

- Every finish running the whole of tier 3′: 170 rows refuse. 35 are
  valid disjoint curved unions at the Boolean's gate
  (`CensusUndecidable { MayOverlap }`), 41 are fixtures that finish a
  hand-built multi-solid body bare.
- Every finish confirming its records and refusing an unbacked meeting
  inside one solid (between two result solids unasked): 55 rows
  refuse, +12% wall, +14% test time, the census 6,835 → 59,672 calls.
  By cause:
  - plain extrudes and a loft the census has no lane to read
    (`contact_edge_must_carry`'s fixture profile and five probes,
    `CensusUnsupported … MeetUnread(Unsettled(Meter
    "curve_pair_pose_basin"))`; `a_lofts_chart_ends_read_as_placed`;
    `review_blend_k_rk_probes` ×2, `CensusEscalated` in band;
    `bool5r1`'s lune);
  - a fillet its own recourse says builds
    (`blend_recourse_followability::the_turn_recourse_builds_at_each_end_it_names`,
    `contact_edge_must_carry::the_contact_recourse_is_followable_at_each_site_kind`);
  - the split's own unrecorded touches (`split_pinch_keeps` ×5,
    `a_keel_wrapped_at_both_ends_splits_as_a_ring`,
    `a_vertex_on_a_grazing_plane` in band);
  - Boolean rows: `three_solids_on_one_line::the_plate_joins_an_edge_lying_in_a_face_as_one_body`,
    `face_face_touch` ×2 (the bridged rods' unrecorded tangent line),
    `sliver_shell_role` (its typed `Escalated` becomes
    `ResultInvalid[CensusEscalated]`), `near_tangent_pierce_poses`
    (2 of 6 unions), `join_pierce_runs_sweep`;
  - four hand-built fixtures that touch themselves, finished bare;
  - the census's decisions entering every node's verdict log: six
    editor-core rows diagnose `PredicateFlip pm_census_ef_residual`
    where they diagnosed `GroupResized` or `Upstream`
    (`resolve_piece_ladder` ×2, `resolve_upstream_scope` ×2,
    `edit_ruled_carve`, `edit_refusal_recourse`), and the census's
    predicates have no words in the recourse table.
- The slow set and the 1e-6 and 1e-12 rows were not measured.

Owed then: the census's lanes (`work/atrest/`'s curved edge–edge count,
`work/reachhold/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`,
this program's rows on the split's own touches), words for the census's
predicates where a node's verdict log reads them, and a re-measurement
at three ε with the slow set.

## 2026-12-12 — the gate raises one kind of meeting (EMBEDCORNER PR 8844)

"Where the code stands" above says the gate searches for no meeting.
Since PR 8844 that is true except for one kind. Tier 3 finds a
coincidence, two edges leaving a vertex along one line or one curve, and
hands it to `AtRestBody::validate` beside its facts. The gate refuses
any such pair that no edge–edge record backs (`census::unbacked`,
`UnrecordedContact { EdgeEdgeOverlap }`).

Untied coincidences are still this row's. The unequal-bricks pinch
grafted as a cavity has its two edges on two vertices sharing one point
key, so it is no tie. Handed only its vertex-on-edge record, it
finishes at `Tier3Prime` with its wedges unread (both of PR 8844's
reviewers reproduced it).

## 2026-12-08 — the verdict-log class, resolved but for three leaves (`heldrecords/census-log`)

The census's decisions in a node's verdict log are handled on main
(`a-census-run-at-a-door-moves-a-nodes-verdict-log-diagnoses-and-witness-replay-parity`):
the gate's census confirms run as checks, and its curve-pair meetings
are read off the log (ledger row F54). **The flip must run its census
under `k_stats::checking` as well**, beside `confirm_only`; outside it
the census's decisions are choices and the diagnosis rows move to
`Parted` again (measured: `resolve_piece_ladder`, `m4_pr4_resolve`,
`diagnosis_corpus_is_golden`, `tier3_tests`).

Of that class's eleven rows, four still move under variant (ii) with
the census a check, at default ε and 1e-12, none of them the log.
`shell8_r1_probes::r1_the_roles_read_is_per_hollow_solid` pins a count
of reads the census search raises (base and head alike). Three belong
to the in-band curved escalations above: the plate's narrow
`hole_r` leaf (`docm9_range`, and `witness_premises_rows`' members
row) and the pad's bore at `Sym<Interval>` escalate
`curve_pair_pose_one_curve` over their box (the hole's two arcs on one
circle, the margin's enclosure across the zero bound), so the leaf
refuses and the drive runs out of depth. The diagnosis rows no longer
move to `Parted`.

## 2026-12-21 — from RESTFRONT: a bare finish of overlapping solids

Measured on main `73c398b400` (lane `restfront/two-solids-measure`; pins in `crates/topo/tests/two_solids_whose_material_overlaps.rs`).

- `topo::graft_disjoint_all_keyed` of `cube(0..6)` with `cube(2..4)` as a second solid, or with `brick((4,8),(2,4),(2,4))` crossing it, then `topo::finish(Built::of(b))`, **finishes** at `Bar::Tier3` with no record and no finding.
- Tier 3′ refuses both (`InstanceInterference`; plus `UnrecordedContact` ×4 for the crossing pair). Every finding names two different solids by `census_finding_solids`.
- So **variant (ii)** (exempt cross-solid findings) leaves this door silent. **Variant (i)** would refuse it, but it would also re-raise an overlap a `⊔` already reported, wherever a door finishes a body that carries one, against Ev's PR 7068 rule (report, never refuse).

The flip has to decide what `finish` does with a cross-solid interference that no `⊔` reported. Nothing rides the body but records, so this cannot be a stored flag. The two `…finishes_bare` rows in that file pin today's silence and flip with it. RESTFRONT closed `tier-3-admits-two-solids-of-one-body-whose-material-overlaps` on this evidence. (RESTFRONT orchestrator)

## Within one solid the flip raises nothing (Ev, PR 9621, 2026-12-21)

Within one solid the embedding question is the one search for a meeting
no tie states, and the census searches only between solids
(`docs/DESIGN.md` `[topology.tiers]`, `[topology.census]`). So the
flip's in-solid half is not built through the census: `finish` will refuse
those meetings by asking the question
(`work/embedgate/the-at-rest-gate-certifies-embedding.md`), and the
census's in-solid sweeps go in
`work/embed/the-census-reads-within-one-solid-the-number-the-question-reads-beside-a-shared-cell.md`.
Of the variants measured above, (ii) and (ii′) count only in-solid
findings, so their movers are no longer this row's. What is left here is
the meeting between two solids, which (ii) exempts.

## A touch that an operation drops is silent (2027-01-02)

By run, with every edge-edge row of the
reduction (`boolean::touch_rows`) left out on purpose. `a` is a box with a wedge
under it, the wedge's top edge on the box's bottom, and `b` a prism with an edge
along the wedge's. `a ∪ b` builds at the right volume: three solids, two edges of
two of them on one line over 1/16, and no record of it. With the rows it holds the
record. Two other unions, whose edges are of one solid, refuse `ResultInvalid`.

Nothing on main leaves such a row out, as far as known. It says that an operation
which loses one is caught by no reader, where the two edges are of two solids.
