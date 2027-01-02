---
id: delete-the-box-scalar-sweep-leaf-switch
kind: issue
title: Delete the box-scalar sweep-leaf switch: the sweep doors finish their own result at every scalar
status: closed
opened: 2026-11-02
closed: 2027-01-02
priority: P0
cost: M
refs: [f64-tier-3-reads-volume-uncomputable-in-band-on-hairline-revolves, 6371]
branch: boxfinish/delete-sweep-leaf-switch
---

The final state Ev ruled on PR 6371 (2026-11-02): "keep aiming for
this final state, but … keep it disabled/selectively disabled for now".

**What goes.**

- `topo::AtRestPolicy::leaf`, the `Leaf` type, `AtRestPolicy::take`,
  `topo::take` and `topo::LeafBody` (`crates/topo/src/props.rs`,
  `crates/topo/src/finish.rs`): `T::Leaf` reads as `T::Finished`,
  `T::leaf` as `T::finish`, and a taker takes the finished body as it is;
- `AtRestBody`'s held finish record, `AtRestBody::holding` and
  `relog_held` (`crates/topo/src/validate.rs`), and F34 with its audit
  row (`docs/predicate-dimension-audit.md`);
- `topo::Replay`'s second role: it stays a dual's finished body;
- the `B` parameter on `Lofted` and `Revolved` and their `leaf`
  builders (`crates/sweep/src/loft.rs`, `crates/sweep/src/revolve/mod.rs`),
  which become the doors' finish;
- `sweep::test_support::taken`, and `crates/sweep/tests/a_boxed_motion_moves_a_finished_body.rs`'s
  naming of `topo::Replay<Interval>` as the leaf (it does not compile
  with the leaf finished);
- `LeafBody::moved`'s re-finish at f64 goes with the switch. It is
  the switch's measured price (ONEHOME stage 2,
  `crates/editor-core/tests/corpus_finish_count.rs`): the corpus runs
  662 finishes with it, 389 with the move and no f64 leaf re-finish,
  and 505 on main before a move carried its verdict. Since ONEHOME's
  PR 7088 (readers move no body) it runs 466, and since PR 7099 (a gather
  grafts each copy through its seat, the aggregate finishing once) 445,
  and since the n-ary fold and the at-rest intersection take placed
  operands (fork 288 stage 1: each member finished in its own frame,
  then moved by the door) 390;
- the `⊔` graft's `T::leaf` end, which becomes a finish that reads
  what its finished, moved members carry and derives only what the
  merge adds (`crates/editor-core/src/eval/wire.rs`;
  `the-gathers-finish-re-derives-certificates-its-moved-members-carry`:
  a plain `T::finish` there re-certifies every member from values and
  refuses the tour's chain at plain `Interval`); the twist and the mirror move
  what a value holds (`Held::moved`) and end in no gate;
- `NodeErrorKind::UnfinishedLeaf`: with no leaf, every held body is
  finished and a moved one stays finished, so nothing refuses where an
  operation takes it; the arm goes with its `input`, class, tags and
  rendered rows (`crates/editor-core/src/eval/mod.rs`, `crates/pncad-py`);
- `Held`'s leaf arm, `Held::finished` and `Held::at_f64`/`arc`
  (`crates/editor-core/src/eval/framed.rs`), and `Framed::own_leaf` and
  `in_frame_leaf`: a value holds a finished body again, and
  `Framed::read_in` moves it (`FinishedBody::moved`);
- the `MemberRead::taken_in` and `distribute::Operand::taken`/`taken_in`
  takes of a held body (`crates/editor-core/src/eval/wire.rs`,
  `wire/distribute.rs`): a held body is taken as it is;
- the connectedness check's take of a held body
  (`crates/editor-core/src/checks.rs`);
- the bindings' `HostBody` held arm, which holds the finished body
  (`crates/pncad-py/src/py/value.rs`);
- `topo::test_support::Finishing for Replay` (`crates/topo/src/lib.rs`)
  and the tour's `Operand` impl for `Replay` and its `Scalar` bound on
  `Leaf` (`demos/tour/src/booleans.rs`, `demos/tour/src/scalar.rs`);
- the drive's "what a certified leaf has not had" paragraph
  (`crates/editor-core/src/drive.rs`) and `docs/DESIGN.md`'s exception;
- the rows `onehome_switch_parity_interval.rs` pins, which hold with
  the finish at every scalar too.

**What waits.** It is parked on the three rows that make the box
scalars' tier 3 read what the box studies build. The `f64` row
(`f64-tier-3-reads-volume-uncomputable-in-band-on-hairline-revolves`) is
not a blocker: `f64` is not behind the switch.

**The test that says it is done.** The rows each blocker names pass with
their main-era assertions after the deletion, and the corpus finish
count (`corpus_finish_count`) falls to the switch-free figure, about
389.

## Slate triage (2026-11-08, ONEHOME split)

- Moved to BOXFINISH (`work/boxfinish/`) by `git mv`, id and body unchanged. ONEHOME measured 78 budget points against 35 after PRs 6371 and 6380 landed, and split along its seams (`work/README.md` Track size): the rows that let the box scalars finish their sweep leaves at tier 3 and so retire Ev's switch (PR 6371) went to BOXFINISH.
- 2026-11-10 — the twist, the mirror and `ReadIn` left the list: a finished body moved by an isometry stays finished (fork 256, the rigid-motion unit). (ONEHOME rigid-motion lane)
- 2026-11-14 — `blocked_on` gains `the-extrude-mints-its-plane-normals-and-a-cylinders-u-ref-through-arithmetic-over-the-box`: M1 measured the slab, the derived-frame cube and the tour's stop as that row's, not the side reader's alone. The boxed-motion sweep test joins the list. (BOXFINISH orchestrator)
- 2026-11-14 — one more pin moves with the deletion: `sweep` `a_loft_computes_its_walls_in_t::a_lofted_arc_wall_is_a_function_of_the_sections_bulge` reads 22 symbolic Zeros against its pinned 11 with the switch off, because the finish runs at the door (measured by PR 6959's review, on that PR's head with the probe's switch-off edit). (BOXFINISH orchestrator)
- 2026-11-14 — the quadrature row closed (PR 6959) and leaves `blocked_on`. Two `Interval` loft walls it left are not blockers by measurement, only by inference, so the deletion's own run with the switch off is where they show: `an-iso-arc-rims-end-reads-through-its-map-at-interval` and `a-re-minted-split-rims-row-reads-its-kept-corner-through-its-map`. (BOXFINISH orchestrator)
- 2026-11-15 — the curved twin closed (PR 6979) and leaves `blocked_on`. Its rule is first exercised on a body a sweep door finishes over a box, so the doors' unit carries the row that goes red on a wrong side. (BOXFINISH orchestrator)

## What stands between the tree and the deletion (2026-11-15, M4)

Measured with the box arm off on the frames' head
(`boxfinish/probe-switch-off`, `probe/M4-REPORT.md`):

1. **An arc wall's and a rim circle's `u_ref`:** the tour certifies 0
   (94.9% with the switch on), two m10_3 rows red, 2108 refusing
   finishes.
   `a-verb-stores-a-radius-as-a-magnitude-and-the-symbolic-tier-cannot-use-the-sign-its-gate-decided`.
2. **Rays on a slab boxed wider than ± 0.215 of its depth, and the
   loose volume behind them:** two red rows.
   `an-aimed-rays-other-readings-still-carry-a-moving-faces-box-twice`.
   (M6, the same day: the slab's volume gives out before its rays do,
   so `check-7s-volume-reading-is-loose-over-a-box` is not in the way
   once the rays read.)
3. **The `Interval` quadrature on an arc-rimmed wall:** one red sweep
   row (`a_seam_in_the_band_takes_its_general_image_at_interval`).
   `an-iso-arc-rims-end-reads-through-its-map-at-interval` (inferred,
   not checked against the row's fixture).
4. **What a finish costs when nothing refuses:**
   `tier-3-at-every-box-replay-leaf-multiplies-the-decisions`.
5. **A line wall that truly turns over the box** (a moving vertex): 4
   refusing finishes, no red row. Not a defect: its normal has the
   width the geometry has, and the drive bisects.

**What the deletion itself re-baselines:** m10_8's decision pins; the
derived-frame row's `frozen == 0` (192 as built); the largest-form pin
(17 terms against 4); the washer's `(501, 461)`; the far-placement
table in `sym11_far_placement_rows.rs` (with the leaf finished at the
door the session box answers first: `OutsideSessionBox` where the
table says `built`, at `Sym<f64>` too); the turned-disc union fixture
(`a_turned_discs_union_refuses_on_the_widened_copy`); and two sweep
files that name `topo::Replay` as the leaf
(`an_aimed_ray_keeps_its_line_over_a_box.rs` among them).

## What stands between the tree and the deletion (2026-11-24, M10)

Measured on main after PR 7394 with the box arm off
(`probe/M10-REPORT.md` on `boxfinish/probe-switch-off` at `7901e1b078`;
PRs 7370, 7480 and 7686 were not on main):

- **Gone since M4 and M9:** the `u_ref` length (kind A) from every
  study and the tour; the turning wall's `side_at_infinity_denom`
  (kind C); every refusing finish in `docm9`.
- **Still there:** every ray set aside on a depth-boxed slab past
  ± 0.215 (kind B; 32 finishes in `m10_3`, 2 in `m10_8`): PR 7480's
  row and what it leaves.
- **New first refusals:** check 7's volume reading on
  `props_meridian_on_surface` (60 finishes; the two-parameter and
  band-parameter plates refuse in every replay), which is
  radial-readers' row (PR 7370), now named in `blocked_on`; one row
  that runs out of memory
  (`a-boxed-rectangles-certification-runs-out-of-memory-with-the-box-arm-off`).
- **Cost:** the tour's first drive is 328 s of wall time, seven times
  M9's leaf time, because the holes now build in every leaf: the cost
  row, re-parked on the store and on the hole finish's ladder climbs.
- **No arc rim reaches the quadrature** in any study, the tour or the
  five crates' suites with the box arm off, so
  `an-iso-arc-rims-end-reads-through-its-map-at-interval` leaves
  `blocked_on` (it was there by inference) and is re-banded P3.
- **Red only with the box arm off, to be re-baselined or explained at
  the deletion (21 rows):** the three `m10_3` rows above, `m10_8`'s
  pin, three `m10_10` pins, three `m10_bulge` rows,
  `m10_9_what_the_registry_buys`, `sym_9`'s ladder receipt, `sym11`'s
  two past-the-ceiling rows, the plains ledger, `decide_3`'s
  no-predicate row, the flagged census, a lofted arc wall's row, the
  two frames rows; and new since M9, `the_plates_largest_form_is_under_the_growth_guard`
  and `sym11`'s far placement at `Sym<f64>`. The report has each by
  name.

- 2026-11-24 — the ray-readings unit closed (PR 7480) and leaves `blocked_on`; the radial readers' row left with PR 7370. In the rays' place stand the three rows PR 7480 measured and left: the aimed face's advance, the wall's aim hanging from its moving edge, and a moving face whose normal has no zero component (a tilted or rotated cap reads its side only over a narrow box). (BOXFINISH orchestrator)
- 2026-11-24 — `blocked_on` gains `a-chains-link-refuses-at-an-edges-stored-curve-with-the-box-arm-off`: M11 attributed the tour command's exit to the box arm (the one-link chain certifies with it on and refuses at an edge's stored curve with it off). (BOXFINISH orchestrator)
- 2026-11-24 — M12 (main with PRs 7370 and 7480, the box arm off): neither PR moved the tour's hole finish or its exit. The chain's link is the plain `Interval` scalar having no tier to answer an identity, a design question on its row; the two-parameter plate now refuses mostly on a junction margin that is not a number (`the-two-parameter-plates-volume-refuses-on-a-junction-margin-that-is-not-a-number`, added to `blocked_on`); and one row is red only with the arm off that was not at M10: PR 7480's `a_ray_whose_own_crossing_is_as_wide_as_the_box_reads_no_pair` (its fixture asks the door for a slab over a wide box, which the door does not finish at the box scalar: the wall's-aim and advance rows). (BOXFINISH orchestrator)
- 2026-11-24 — the gather-carries unit (`the-gathers-finish-re-derives-certificates-its-moved-members-carry`) builds a gather that carries a `Held::Finished` member's certificate at every lane and a `Held::Leaf` member's only where the box scalars' leaf is itself finished, read off this switch's types in one const, so that every lane logs the same. **That const and the gather's `T::leaf` end go with the switch**; after the deletion every member is carried. The alternative, taking every member through `topo::take` at the gather with the switch on, would have added box-lane finishes on main and changed which doors DESIGN `[one-way.places]`' exception covers. (BOXFINISH orchestrator)
- 2026-11-24 — the shape report's bound landed (PR 7704) and its row leaves `blocked_on`: with the box arm off the boxed rectangle's row runs in bounded memory (10 s, 291 MB peak, on the probe tree with the head's renderer) and is green there. (BOXFINISH orchestrator)

**2026-12-05: one blocker dropped.** `the-foots-gap-climbs-the-ladder-where-its-clearance-already-decides-the-point-off`
closed unbuilt: on main the foot's gap ladder is under a second of the
tour drive's 274 to 285 s of leaf time with the box arm off, so it no
longer stands between this row and the switch's deletion. What the
climbs are is held on SYM's slate (the hull row named in that row's
Closed section).

## 2026-12-06: the cost row closed; what the deletion re-cuts from it

`tier-3-at-every-box-replay-leaf-multiplies-the-decisions` closed on M24c and is off this row's blockers. With the arm off the `m10_8` plain pin reads 788 symbolic / 1007 numeric decisions against the pinned 440 / 496 (the finish's own decisions, each named on that row), and the `docm9` search rows take 4.3 to 5.3 times as long (a finish per probe, 17 to 26 ms). Both are re-cut in the deletion's PR and said there.

## 2026-12-06: the moved leaf's re-finish goes in this deletion (M31)

`a-moved-leaf-is-finished-again-at-the-box-scalar-and-the-tours-pin-refuses-at-export` closed as traced and is off this row's blockers; what it asked for is this row's work. `LeafBody::moved_by` at an `AtRestBody` finishes the image again from its moved values, and over a box that turns the image that finish reads a wide `dihedral_sign` and refuses. With the leaf finished at its door, the move is `FinishedBody::moved` (carry, ask the session box).

- **Acceptance added to this row:** `demo-tour certified` passes its pins' export (`certified_pin_boxes`) at `Sym<Interval>` with one decision a pin; a row that a leaf's move at the box scalar makes no tier-3 decision.
- **Red with the arm off on main `13a8c849fd` + PR 7723 (16 rows, none through a leaf's move):** `m10_3` ×3, `m10_8`'s plain pin, `m10_bulge` ×3, `m10_9_pins` ×2, `m10_10_pins` ×3, `decide_3`, `m10_sym_profile` ×2, `sym_9`'s retry row. Against M10's 21: gone are `sym11`'s past-the-ceiling pair and far placement, the plains ledger, the flagged census, the lofted arc wall's row, the two frames rows and the growth guard; new are `m10_sym_profile` ×2 and one more `m10_9_pins` row. With the arm on, the same tree (measured, `boxfinish/probe-6` at `f0f65e15e3`): 15 of the 16 pass, so they are the arm's and are re-cut or explained in the deletion's PR; the sixteenth, `sym_9`'s ladder receipt, is red either way (1492 against its pin of 1436) and is `work/green/main-red-sym-9-the-ladders-receipt-reads-symbolic-1492-against-its-pin-1436.md`.
- **With the read door merged on top** (the probe's local tree), the pin's `dihedral_sign` decides by its expression, at 38 s a move against 0.15 s. That is the read door's cost to answer, not a route for this row: the carry is one decision.

(BOXFINISH orchestrator)
- 2026-12-13 — the line pair closed (`a-door-reading-the-minted-axis-loses-identities-with-quotient-minted-partners`: a line records its director and length and every door reads them) and leaves `blocked_on`. (BOXFINISH line-pair lane)

**2026-12-20.** Re-taken after the read and reader doors: two of the
four blockers closed (the aimed face's advance, the tilted cap's side);
it waits on the walls' edge gap and the plate's junction, whose rows
carry the measurements.
- 2026-12-20 — the wall's-aim row closed (`boxfinish/form-remainder-bound`) and leaves `blocked_on`: every face's own ray on the door's slab reads at `± 0.25`. (BOXFINISH form-remainder-bound lane)
- 2026-12-21 — the plate's row closed (PR 9719: check 7 reads an enclosing scalar's own sum, and the plate certifies whole with the box arm off), so its last blocker leaves `blocked_on` and the row is open. Dispatch is the orchestrator's. (boxfinish/plate-past-the-junction lane)

## 2026-12-22: step 1 measured, the deletion written, parked on two rows

Main is `325afd1c27`, default ε. "Arm-off" is main with the box arms'
leaf finished (`boxfinish/probe-arm-off-*`, `50407aaae7`): it holds the
finish off the log and finishes a moved leaf again. "Deletion" is
`boxfinish/delete-sweep-leaf-switch`, which does neither, so the two
part where that matters.

**Two defects the switch hides, both in the `⊔`'s census, which every
`⊔` door runs at the box scalars once the switch is gone:**
- `a-boxed-lofts-census-walks-its-spline-edge-pairs-past-any-practical-memory`:
  two rows run out of memory. On main too, where something reads the census.
- `a-chart-region-pair-logs-its-carrier-tilt-at-sym-and-not-at-f64-so-a-finished-census-parts-the-lanes`
  (CHARTTAIL): `msolve14_run_scalar::a_part_instancing_document_is_admitted_to_the_range_search`
  proves no ground (green on main). The lanes agree at the nominal (13,492
  decisions each at the `⊔`) and part over `± 1e-9`.

**Figures.**

| | main | deletion |
|---|---|---|
| corpus finishes | 372 | 318 |
| tour, first drive, alone on a 4-core box, two runs each | 39 s, 38 s | 55 s, 55 s |
| tour, certified | 211 leaves, 94.9069% | the same |
| tour, decisions (symbolic of all) | 102,663 of 275,407 | 200,900 of 568,466 |

Why 318 and not the 389 above: 389 was measured before main's own later
savings, which had main at 372. Arm-off reads 320, so 52 of the 54 are the
gathers of sweeps, which now carry their members' verdicts, and 2 are
`symmetric_plate`'s mirrored sweep, no longer finished again (6 to 4).

**Red list.** `a` a pin the deletion re-cuts, `b` fixed, `c` a hidden
defect, `=` the same failure on main.

| row (`editor-core` unless said) | main pin | now | class |
|---|---|---|---|
| `m10_8_the_shipped_set_is_inert_on_straight_geometry` | 440/601 | 789/1207 | a, re-cut: the slab's finish. With the read door shut the finish leaves a reading undecided and the drive splits to 8 leaves (11723/17447), so the door joined the plain side |
| `asm2a_instantiate::the_instantiate_node_records_..`; `kstats_bracket_rows::every_decision_..` | 1036; 929 | 1897; 1790 | a, re-cut: +861, the extrude's finish on its own node |
| `corpus_finish_count` | 372 | 318 | a, not re-cut yet |
| `product_finishes_once::localizing_takes_each_copy_once` | 26 | 25 | a, not re-cut; cause inferred (a leaf finished again) |
| `a_dual_build_runs_its_plain_builds_finishes` | 0 apart | 7 documents, the dual one more each | a, not re-cut: `a-duals-gather-derives-the-verdicts-its-finished-arrivals-hold` at more gathers |
| `a_drive_serves_a_node_result_once::two_nodes_with_one_records_content_..` | equal | `roots` differ | a, needs another fixture: a value with no expression is named under its node (`eval::node_mints`), and the finish now freezes forms over such values at the extrude; counts, identities and brackets are equal |
| `m10_6_.. the_certifying_filter_moves_the_witness_key_..` | golden | both keys move | a by inference (added verdict rows); the rows are not diffed |
| `m10_9_the_plates_registrants_..`; `m10_10` ×2; `sym_9` ×2; `decide_3_no_predicate_..`; `sweep` `a_revolves_latitude_identity_..` | 32; 196 and 16; 1638 and 1437/2166; 180; 291/570 | 56; 232 and 32; 3140 and 2717/4434; 198; 534/1813 | a by inference: the finish's decisions beside the build's. None re-cut, none traced predicate by predicate (`decide_3` and the sweep row are arm-off figures) |
| `m10_10_the_plates_ceiling_is_the_flip`; `m10_3 the_certification_width_..`; `m10_sym_profile` ×2; `revalue_declared_tangency` | green | red | **cause not named**: not to be re-cut before it is |
| `sweep` `each_arc_verbs_slab_..`, `a_ray_whose_own_crossing_..` (arm-off) | leaf built, taken after | the door refuses | a, the rows' harness: the first is re-spelled, the second needs a slab in construction state |
| `onehome_switch_parity_interval` ×2 | under 1 s | out of memory | c |
| `msolve14 a_part_instancing_document_..` | green | no ground | c |
| a moved `⊔`'s lanes | parted | one vector | b |
| `m10_4 a_loft_section_seed_..`; `revalue_cut_cylinder`; `m10_bulge` ×3 | red | red, with other text | red on main; `m10_bulge` gains the finish's counts, the other two's new text is not traced |
| `loft_prism` (lanes at the nominal), `wavy_loft`, `m10_2` cusp loft, `coincidence_door` coaxial, `revalue` boss and plate apart | red | red | `=` |

Arm-off over the other crates: `topo` 18 red of 6,119 (4 name the leaf,
now re-spelled or gone; each other one is in the 12-21 nightly or has a
`main-red` row), `sweep` 29 of 4,635 (28 names read off the
log: the three above, 16 in that nightly, 9 others not run on main), the eleven lower crates 7 of 8,442 (5 in the nightly,
2 with a `main-red` row).

**Not finished.** The deletion's slow a–l shard lost its runner at 86 of
403 with the loft rows running; its m–z shard at 386 of 402; arm-off's
m–z log is lost. The two `a_fillets_spine` rows pass 540 s and time out on
main's nightly as well. The deletion's `sweep` run (50958473918) had not
ended.

**The deletion's `topo`, whole with its slow set:** 12 red of 6,112, all
red arm-off too, so none is the deletion's. Of the converted rows of
`topo` and `sweep`, run apart: 105 pass of 108, and the three reds are the
washer pin and the ray row above and one in the 12-21 nightly.

**Done on the branch.** Everything under "What goes", and
`CheckEvidence::NotAtRest` with its Python tag, which only the switch
could raise. A placed operand's refusal that is not the session box's
reads `NotFinished` (`NodeErrorKind::placed_in`), as a `⊔`'s graft does.
`B` on `Lofted` and `Revolved` stays, defaulting to `T::Finished`: it also
carries the builders' construction state. The acceptance rows:
`a_gather_records_its_gate_at_its_door::a_mirrored_gather_under_a_union_driven_certifies_in_one_leaf`
(the gather row's, driven), `topo`
`a_moved_gather_logs_one_vector_at_f64_and_interval`, `sweep`
`a_boxed_turn_decides_the_session_box_and_nothing_of_tier_3`. All three
pass; none has been run under its mutant.

**Left.** Name the five uncaused reds; re-cut the rest and
`.config/nextest.toml`'s times; run each new row's mutant (each row's doc
names it); `demo-tour certified` through its pins' export; `viewer`,
`pncad-py`'s Python suite and clippy with all features, none of which was
run; merge main; open the PR.

## 2026-12-22, later: main merged, the five causes named

Main `070c2daef1` (PRs 9750 and 9751) is merged at `9b416b0b89`. Measured on a 4-core container, the
test profile at opt-level 1, default ε, both trees; 170 rows run on the branch, its reds and three more on main.

**The two class-c defects are gone.** The two boxed-loft rows pass (13.4 s and 8.9 s), all 21
`msolve14_run_scalar` rows pass, and PR 9751's gather row passes, re-aimed at the gather node's own record.

**The five causes.** Each is a predicate the extrude's or the `⊔`'s own finish asks at its node, which
main asked nowhere on that document.

| row | predicate and door | trace |
|---|---|---|
| `m10_3` the certification width | `bool_ring_run_winding`, check 6, the slab's four side walls | The reading is `2A/P`, and over the box `A` takes the depth's low end where `P` takes its high end, so it clears from a low end of `(1 + depth_hi)·10ε`. Predicted 20, 30 and 40 ε for high ends 1, 2 and 3 m; measured 20.000, 30.000, 40.000. The gate exempts an undecided winding, but its escalation is on the node, so the leaf bisects. The true margin clears at 10ε. |
| `m10_10` the plate's ceiling is the flip | `side_at_infinity_winding`, the side reader, the two holes' finishes | 14 of 38 windings undecided or invalid at `s = 0.624875` and `0.63`, none at `0.2`. Each is an aimed ray set aside; a later aim reads the side. No node holds an escalation and nothing refuses. |
| `m10_sym_profile` the plain's ledger | `props_meridian_on_surface`, check 7, the two holes | 16 residuals, only with `decision_read` off (two of the four dial sets); each is a zero within 2.2e-19 that the decision read proves. None under the shipped set. |
| `m10_sym_profile` the growth guard | `side_at_infinity_winding` 256, `side_at_infinity_vertex` 24, `bool_wall_turn_true` 14, `curve_carrier_clear` 4: the side reader's rays, all checks | They sum to the 298 frozen early forms, each on the coefficient bound. The instrument alone builds them, for definite margins; the replay's own receipt has `frozen 0`. |
| `revalue_declared_tangency` | `curve_pair_walk_held_end`, the `⊔`'s census | Choice 5028 of 7824 reads 0 at `p0` and `4.2e-16` at `p1`, so the apart move parts there, as `cut_cylinder`'s does at its period mark. A second assertion stands behind it: 188 `curve_carrier_piece` and `_clear_by` readings of the point walk have no sign (in band, so the walk halves), where the row pins none. |

None is a defect the switch hid. `m10_3`'s is a loose reading over a box: sound, and it costs the
range between 10ε and `(1 + depth_hi)·10ε`.

**A sixth, not on that list: `revalue_cut_cylinder`.** It is red on main with another count (3081 against
its pin's 2569) and compares in step there. Here the in-step move parts too, at choice 3108 of 139,977,
in the `⊔`'s census: `curve_foot_on` asked at `p0` (`-5.6e-17`, zero) and not at `p1`.

**One hidden defect, on a row main has red for another cause:** `m10_4`'s boxed loft
(`a-boxed-lofts-finish-reads-no-crease-beside-its-spline-walls-and-leaves-check-4-undecided`).

**Red list, merged tree (26 of the 170, and `m10_4` run apart).**
- Green on main, 16, the deletion's: `decide_3`; `m10_10` ×3; `m10_3`; `m10_6`; `m10_9`; `m10_sym_profile` ×2;
  `localizing_takes_each_copy_once`; `corpus_finish_count` (318); the dual build's finishes;
  `two_nodes_with_one_records_content_..`; `revalue_declared_tangency`; `sym_9` ×2. The counts are those in the table above
  (`m10_9` 56, `m10_10` 232 and 32, `sym_9` 3140 and 2717/4434, `decide_3` 198). Main's `corpus_finish_count` passes at 372.
- Red on both: `m10_bulge` ×3; `revalue` boss, plate and `cut_cylinder`; `m10_2`'s cusp loft; `wavy_loft`; `loft_prism`; `m10_4`;
  `a_filleted_box_refuses_..` (`a-filleted-boxs-verdict-over-its-box-depends-on-the-machine`: it builds in this container).
  Boss (2969/4779) and plate (3861/4061) read the same numbers on both trees.
- No result: the rest of `editor-core`'s slow set, `topo` and `sweep`, on the merged tree.

## 2026-12-23: main certifies a box over which parts come apart and interfere

Measured at `f64` on main `070c2daef1`. Corpus document `pin_in_bore`,
variable 18 (38 is alike): a mate's slide along the pin's axis, 1 m. At
the nominal the underside of the pin's head rests on the housing. Main
certifies `± 1e-4` m in one leaf. Every member from `± 1e-9` out builds
and passes its gate, but none has the nominal's record of the `⊔`'s
finish (first at entry 3957, `plane_eq_parallel` against
`census_aligned_axial_overlap`), and from `-1e-7` down the document's
own checks report an `Interference` that the nominal has not. The box
lane never asks the `⊔`'s census, so the leaf matches on what was asked.

This is the ratified exception's price, not a break of it, and the
deletion ends it: with the gate at the node the leaf refuses. So the row
is P0, and **a certificate main gives over members that are built
differently, or whose checks find something different, is not one the
deletion loses.** A record that differs only because a containment ray
grazes an edge at the nominal (`blocks_on_one_floor`, eight variables)
is no such case: there the reader records too much, and the certificate
is still owed. The drive's paragraph on what a leaf has not
had now names the `⊔`.

## Closed (2027-01-02): the switch is gone

Every sweep, loft and `⊔` finishes at its own door at every scalar. What went is the list at the top, less one
item: the `B` parameter on `Lofted` and `Revolved` stays, and `Extruded` gains it, since a builder makes a sweep
around a body in construction and the type says which of the two it is. `corpus_finish_count` reads 316. The price,
what main certified and is refused now, and what holds the claim of each test that went are in the PR's body.
