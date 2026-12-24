# Carrying a finished operand's checks through a chain of cuts

Code names are main's (`3b9d7d4732` and earlier) unless marked. "Gate" is the finish an operation runs on its result
(`boolean/ops.rs` `gate` → `AtRestBody::validate` → `structural_via` → `tier3_local_checks_marked`).
"Cap" is a plate face that every hole is cut through; "witness" is the row's 110 × 110 × 3 plate with N holes.
Claims are marked **sure** (read in code), **likely** (argued, not run) or **unsure**. Nothing was built or run for this spec.
Instruction counts are the row's profile on `origin/perf/face-extent-once` (PR 10490), one more cut at 99 holes: 2,638M.

## 1. The premise, corrected

1. **"An unchanged face" is the wrong unit.** On the witness both caps change at every cut (each gains a ring), and every
   hole's rim edges border a cap. A carry keyed on whole unchanged faces would free the walls and none of the rims: checks 2,
   4 and 5 of every rim edge would still run. The unit is **one check at one cell, with what it reads of its neighbours
   compared as a value**. A rim edge reads its cap only as a surface, a sense, a farthest distance (`EdgeReach::below`) and a
   run (`WedgeReach::runs_from_edge`), and an interior ring changes none of the four. (sure that these are what it reads
   on main; likely that the two distances keep their bits, since each is a maximum the plate's outer corners hold)
2. **The two costs that grow as N² inside one finish are not repeated verdicts, and carrying is not their fix.**
   `BoundaryStations::run_from` (~330M) and the trial merges' body copies (292M) are 24% of the cut. Both can go in every
   finish, with or without an operand, by reading less (units U1, U2).
3. **Check 12 and the merge scan need no carry on this witness.** A cap and a hole's wall are two surface kinds, and
   `ladder_reading` answers those `TwoKinds` with no arithmetic (sure). What they pay is each face's ball, read before the
   kinds are compared (`carrier_pair/verdict.rs` `read`), and the trial merge. U1 removes both.
4. **What the carry can buy is bounded.** Tier 3 is 990M; without `run_from` about 660M is left, 25% of the cut. If U1 and U2
   removed all of their share and the carry removed all of tier 3, the cut would fall from 2,638M to about 1,360M, i.e. ~1.9×.
   The join and the per-cut passes over the whole body are the rest (section 7). So this work alone **does not meet** the row's
   "100 cuts in proportion to 10".
5. **How the 660M splits by check is not measured, and it decides what is worth carrying.** U1 measures it.

**Recommendation.** Land U1 and U2 first and measure. Then carry checks 2, 4 and 5 per edge (U3, U4), keyed by value, with
the decision record replayed. Carry a face-level check only if the measurement shows it is dear (U5). Do not carry anything
cheaper than comparing its support.

## 2. What each check reads

"Carry" is: may its verdict stand where the listed support is bit-equal. "Yes, no gain" means deriving costs about what
comparing and replaying costs, so it is derived. Decisions run inside `checking`, so they are logged in role `Check`.
"Shared read" is a lazily read value the first asker logs for all; see 3.4.

| Pass (function) | Support: what it truly reads | Carry | Facts to carry with it | Decision log |
|---|---|---|---|---|
| Tiers 1, 2 (`validate_closed`) | the whole body's links; no numbers | no; Θ(N), structural | none | none |
| Session box (`in_session_box`) | whole body's extent, ε, where it lies | **never**: not up to isometry `[topology.tiers]` | none | re-asked |
| 1, surface (`surface_datum_errors`, `surface_crease_errors`) | the face's surface; an `Approx` fit reads its own certificate by support already | yes, no gain | none | none for analytic kinds |
| 1, carrier (`curve_datum_errors`) | the edge's curve | yes, no gain | none | none |
| 2 (`policy_lane::reattach`) | edge curve, span, description; two end points; both surfaces; `EdgeReach::below`, and its bound from above only on a Zero; the stored image (`stated_pair_image`); band | **yes, per edge** | `end_pins` | yes; its limbs 2–3 already replay from `LocusCertificate` |
| 2, runs (`runs_from_edge`) | the carrier; every boundary station of both faces | value, not verdict: read it cheaply (U2) and compare it | `edge_runs` | none seen (likely) |
| 2, naming (`Named::adjacent_at_rest`, scaffold) | description's surface keys, the edge's two sides | no: keys, exact, cheap | none | none |
| 3 (`vertex_on_plane`) | the plane, the point, band | yes, no gain | `vertices_on_plane` | one per corner |
| Fan runs (`Tier3Facts::keep_fan_runs`) | the vertex; every station of each of its faces | value (U2) | `vertex_runs` | none seen (likely) |
| 4 (`edge_wedge_at`, `wedge_reading`) | the edge as in 2; both surfaces and senses; reach; a spline face's image; whether it is a wrap edge | **yes, per edge** | `classes`, `closes`, and the `marks` entry | yes |
| 5 (`edge_on_plane`) | carrier, span, plane, band | **yes, with 4** (one loop) | `on_plane` | yes |
| 6, planar (`planar_loop_winding`) | one loop's edges and points, plane, sense | per loop, if measured dear | none | yes |
| 6, curved (`chart_side`, `flatten_area`, quad lane) | whole face boundary, its pcurve rows, sense | per face, if measured dear | `singular` | yes |
| 6, seam regions (`read_seam_regions`) | **several faces** of one sphere across shared edges | derive; the unit is the region, not the face | `singular` | yes, once per region |
| 7 (`plus_v_by_sign`) | **a solid-level sum**: each face's flux about its shell's reference point (`References`), then aimed rays at all its faces | the verdict: only where the whole solid is unchanged. The per-face term (`FaceRun`): where the face **and** its reference point are | `KeptSign`, re-keyed as `KeptSign::grafted` does | yes |
| 8 (`pcurve_pass`) | per curved face: rows, joints, wrap tips, and **neighbours' extents** (`stored_reach`); planes are skipped | per face with the neighbours' reaches as values, if dear | none | yes |
| Tied vertices (`tied_vertex_errors`) | every edge leaving the vertex and its faces there; writes `handed` | derive: what it hands on must be backed by a record of **this** body | `ties` | yes |
| 9, ring/outer (`ring_outer_contact_about_as`, `ring_nesting`) | the outer loop and that ring | per (outer, ring), if dear; the cap is not the unit | none | yes |
| 9, ring/ring (`ring_pairs`, `ring_pair_nesting`) | two rings; boxes prune the rest | derive: apart rings never reach the test | none | yes |
| 9, crossings and pinches (`loop_crossing_errors`, `pinch_corner_errors`) | the whole boundary, kept ties; writes `handed` | derive, as tied vertices | reads `ties` | yes |
| 9, curved (`one_region::region_errors`) | whole boundary; skips faces check 6 refused | per face, if dear | none | yes |
| 10 (`shell_winding_errors`) | **a solid's shells**, roles and witnesses; one-shell solids skipped | derive | none | yes |
| 11 (`joinable_at_rest`) | a two-edge vertex, both edges, and which points other vertices share (`Pass::of`, body-wide) | derive, cheap | none | rarely |
| 12 and the merge scan (`unmerged_pairs`, `merge_coplanar_faces_staged` over `pair_continues`) | per edge pair: two surfaces, senses, **both faces' balls**; where a curved pair continues, a merge of a copy of the body | derive after U1. If ever carried, the balls are part of the support: a smaller ball can turn "apart" into "one" | none | yes; a ball logs at its first asker |
| Other `finish_output` stages (`close_struts`, `close_cuts`, `merge_slivers`, `join_stage`, `describe_minted_edges`) | what the operation minted, by scans of the body | no: these build, they do not check | none | role `Choice`: may change what is built |
| Pcurve completion (`complete_in_place`) | missing rows only | already carried: kept rows are not derived | none | outside `checking` |
| Census, in-solid pairs (`census.rs` sweeps) | two cells of one arrival, and the records | see section 5 | none | yes |

No tier-3 check reads the contact records: `tier3_local_checks_marked` is not handed them (sure). It writes the coincidences
it meets into `handed`, and `census::unbacked` then demands a record for each. That is why every check that writes `handed`
is derived, always. Checks 2, 4 and 5 do not write it (sure).

## 3. Deciding "unchanged"

**3.1 What is kept.** Beside `Tier3Facts` on the finished body, per edge: `EdgeKept { below, runs, check2, checks45, mark }`,
the two checks each a `geom_core::k_stats::Replayable`. An entry is written only when both checks passed with no finding
and neither read the bound from above. The facts of the table (pins, class, closes, on-plane) stay where they are and are copied over.

**3.2 The comparison.** `edge_stands(result, e, operand, e0)` is true where all of these hold, every number by
`Real::same_value`, every surface by `Surface::shares_content_by`, both on main:
the stored curve, span, turn and whole description (its surface keys compared by the content they resolve to); both end points;
both sides' surfaces, senses and he-slot order; whether both sides are one face; the stored image; and the derived values
`below` and both runs. Each struct is taken apart with no `..`, so a new field does not compile until it is compared or left out by name.
Every finished body in a process is at one `Tol` (committed once), so the band is equal; assert it.

**3.3 Which cell to compare with.** The door names operands and nothing else. Operand A's cells keep their keys in the result
(`KeyView::Direct`), so key `e` is tried in A; B's go through the graft map (`KeyView::Graft`), inverted once per finish.
The key is a **hint with no authority**: a wrong or stale one costs a derivation, never a verdict. One lookup and one comparison
per edge, so Θ(edges) a finish with no allocation. Do **not** copy EMBEDGATE's `Carry::matches`: it finds a face by scanning a
bucket of its surface kind, which for N cylinder walls is N² comparisons. (sure)

**3.4 The log.** The drive certifies a leaf by comparing its decisions with the f64 run's, checks included (`resolve/vdiff.rs`
`compare`). `same_value` is false at `Sym`, `Probe` and duals, so those lanes always derive. An f64 carry that logged
nothing would part the lanes and refuse good leaves (sure). So a carried check **replays its record in its place in the loop**, through
`k_stats::replay_or_derive`, exactly as `LocusCertificate` does.
- **The trap is a shared read.** A face's cover is read once and its decisions fall in the record of whichever edge asked
  first (`WedgeReach::cover`). A kept record holding them would replay them at an edge that is no longer the first asker.
  Hence 3.1's rule: an edge that read the bound from above is not kept and derives at every finish. The reach is shared by
  checks 2 and 4, so this is known only after check 4: write the entry at the end of the check 4 loop.
- Use `Replayable`, not a raw `Recorded`
  (`work/boxfinish/three-holders-relog-a-kept-record-without-asking-whether-it-is-exact-here.md` is the open defect of that shape).

**3.5 Why it is sound.** Each check is a pure function of its support (D9; the premise `LocusCertificate` already stands on),
the support is compared by bits, and a neighbour enters only through values in it. A verdict that passed on the same
bits passes again. A moved operand compares unequal and derives; its entries are dropped by the move and its facts kept as today.
Two things stop a support from being understated: exhaustive destructuring, and the pin `replay_or_derive` runs in every test
build, which derives each carried check again and asserts the same value and the same record. So the **whole test suite** checks the
carry, and test builds show no speed-up: measure in release only.

**3.6 What it costs.** A chain's carried entries are shared, not copied, if the two records sit in an `Arc` per edge (do this).
Memory is new: a record per check per edge. Report bytes per edge in U3's PR.
**The gain is not free of doubt**: comparing plus replaying must be well under deriving. U3 reports both. If the ratio is under 3, stop there.

**Rejected: keep the entry on the edge itself, as `LocusCertificate` is.** It needs no operand handed over. But the
gate's result would live in the editable body, be cloned by every working copy, and be a second home for what
`Tier3Facts` already keeps on the finished body.

## 4. Where it lives, and what comes from `embedgate/gate`

New module `crates/topo/src/same_support.rs` (`stands.rs` is taken), holding the
comparisons of an edge, an end point and a face side. EMBEDGATE's `same_face` is then a walk of loops over `edge_stands`, plus the facts it adds.

**Lift now, as they are on the branch:** `Built::built_from` and `handed`; `FinishedBody::operand` and `LeafBody::operand`; `FinishedOperand`
(`body: Arc<Body>`, `facts: Arc<Tier3Facts>`, without `image`); `AtRestBody::body` becoming an `Arc<Body>`, which on main is an owned `Body`;
and the hand-over lines at the doors: `boolean/ops.rs` `gate`, `boolean/nary.rs` (two), `boolean/material.rs` `assembled`, `splitting/mod.rs`, `shell.rs`,
`sweep/src/blend/surgery.rs`. Taking them verbatim makes EMBEDGATE's next merge of main a deletion.
**Write new:** the key hints beside each operand, `EdgeKept`, `edge_stands`. `EdgeCurve::reads_as` does **not** serve check 2: it leaves
the description out, which check 2 certifies. Add a full comparison beside it.
**Leave there:** `Carry::asked`, `Asked`, `FaceFacts`, `RecordTies`, `EdgeAlongFace`, the image carry, and `Carry::matches` (its owner should
take 3.3's hint). `Carry` compares tier-3 facts **already derived on the result**, so it runs after tier 3 and cannot spare it.
Its row `the-carrys-face-comparison-is-a-second-list-of-what-the-embedding-question-reads` wants the question's input built as one value; that stays its owner's.

## 5. The copies row

**Not the same mechanism.** A copy's coordinates differ, so nothing compares equal. Copies carry by isometry, and for tier 3
that exists: `Assembled::graft_finished` moves and re-keys `KeptSign` and `Tier3Facts` and `AtRestBody::carried` reads them.
**What is missing is the census.** `sweep_edge_edge` walks every edge against every later overlapping edge (`cands.trees.edges.later`) with no test
of which arrival either is on, so each copy's own edges meet again. `record_at_rest` repeats the census up to several passes, and its `groups`
already discards a pair of one group when minting, after the pair has been paid for. (sure)

**Skipping those pairs outright is not allowed yet.** A single body's finish makes no in-solid search, so this sweep is today the only one.
Ev approved removing it once the gate asks the embedding question (PR 9621); `work/embed/the-census-reads-within-one-solid-the-number-the-question-reads-beside-a-shared-cell.md` waits on that.
**Until then, ask once per part.** The finished part holds, in a `OnceLock`, whether the census of its own cells is **clean** (no finding). A clean
arrival's own pairs are skipped by one group test in the candidate walk; one that is not clean is swept as now, because its findings carry this copy's
coordinates. A rigid motion keeps the verdict (`[one-way.places]`). When the gate asks the question, the lock and the test are deleted with the sweeps.
- The once-per-part census must log alike at every lane. Run it under `k_stats::unlogged` with a ledger row beside F34 in `docs/predicate-dimension-audit.md`; the skipped pairs are then absent at every lane. (likely; the assemble node's log needs checking)
- **The box scalars do not benefit yet**: their leaves are not finished bodies (`BOX_SCALAR_LEAVES_ARE_FINISHED` is false). If they swept and f64 skipped, the logs would part, so the skip must be granted by the same constant, or the lock must hang on something every lane holds. **This decides whether U6 can land now. unsure.**
- It saves the 0.25 s a copy. The 8 to 9 s is `connectedness-counts-outer-shells-where-it-could-count-solids`, in flight.

## 6. Units

Sizes are S/M/L/H, H largest. Each PR reports the 24- and 99-hole cut in instructions.

| Unit | What | Size | Pins, and the mutant that turns each red |
|---|---|---|---|
| **U1** | *Merge reads less, and tier 3 is priced.* (a) `pair_continues` and `carrier_pair` `read` answer two kinds before reading either ball. This retires a refusal: a two-kind pair whose face has no readable ball refuses `Extent` today and would read as apart, which is what it is. (b) `merge_group` splits into a read-only plan that yields the recorded skip, and the surgery; the per-group `(*surgery).clone()` happens only for a plan that passes. (c) `kernel.rs` gains a chain bench at 10 and 50 holes. (d) Post tier 3's split by check at 99 holes. | M | body copies in one finish do not grow with the skipped curved groups (mutant: clone before the plan); a run the merge skips today is skipped for the same reason; a two-kind pair reads no ball (mutant: order restored) |
| **U2** | *A farthest-station read skips loops that cannot hold the farthest.* `BoundaryStations` keeps stations by loop with a ball round each; `run_from`, `run_from_vertex` and `reach_over` skip a loop whose outward-rounded upper bound is strictly below the maximum so far. At `Sym` a `max` is a node of the expression, so keep the full fold there unless the logs are shown equal. | M | station distances read per edge do not grow with rings (mutant: no skip); every run and reach bit-equal to the full fold, over the existing by-cover reference rows, f64 and Interval (mutant: bound rounded inward) |
| **U3** | *The hand-over, and checks 4–5 carried per edge.* Section 4's lift, `EdgeKept`, `edge_stands`, the read tally (model: `offset_read_tally`). | H | below |
| **U4** | *Check 2 carried per edge*, with the full curve-and-description comparison. | M | below |
| **U5** | *Face- and loop-level checks*, only those U1(d) shows dear: likely order 6 planar per loop, 9 per (outer, ring), 8 per wall, 7's `FaceRun`. | M each | as U3, per check |
| **U6** | *The census of a part's own cells once per part* (section 5). | M | in-arrival pairs read do not grow with copies (mutant: no lock); a part whose own edges cross is still reported at every copy (mutant: lock always clean); the logs of f64 and `Sym` agree on an assembly |
| **U7** | *`embedgate/gate` takes `edge_stands` and the hints.* EMBEDGATE's own. | S | its existing plate-slot chain row |

Pins of U3 and U4, on a plate with a chain of holes, at f64:
1. **Count.** At step k, derivations of the check equal the new hole's edges plus the edges that read a bound from above, the same number at k = 3 and k = 12. Mutant: the hint never tried.
2. **A changed neighbour is derived.** A cut that trims the cap so an old rim's reach changes: that rim is derived. Mutant: `below` and the runs left out of `edge_stands`.
3. **A planted defect still refuses.** Take the result body before its finish, move one end point, flip one face's sense, or swap one surface for another, keeping every key; hand over the honest operand. The finish must refuse as it does with no operand. One mutant per field: that field left out of the comparison.
   The plant must bypass the test-build pin to prove the comparison alone, so also assert on `edge_stands` directly.
4. **A wrong hint is harmless.** Hints shuffled: same verdict, same log, more derivations.
5. **The log.** The finish's `Recorded` with operands equals the one without, entry for entry. Mutants: no replay; the "bound from above unread" rule dropped (needs an edge that reads its cap's cover: a cone or a near-flat wedge beside it).

**Order.** U1 and U2 are independent and first. U3, U4, then U5 on evidence. U6 is independent of all.

**Conflicts, seen in the open PRs' file lists:**
- PR 10490 (`perf/cut-cost`): U1 stacks on it (`FaceBalls`, `held_pair_decided`).
- PRs 10099 and 10486 (RESTFRONT's check-4 meter; the line hinge) rewrite check 4's lever, `wedge_reach.rs`, `extent.rs` and the check 2 and 4 loops. **U2 and U3 should land after 10099.**
  There a class reads the shorter face's run, `run_across` and a bound `run_above`, the last two lazily. 3.1's rule then also covers those two: an edge that read either is not kept. Check that this does not exclude most rims.
- `perf/one-table-of-facts` changes `Tier3Facts`' graft (`graft_in`): U3 lands after it.
- `embedgate/gate` and its open PRs edit `finish.rs`, `validate.rs` and every door U3 touches: tell EMBEDGATE before U3 starts, and lift verbatim.
- PR 10416 (check 7 reads check 6's faces) and PRs on check 6's winding: U5 only. PRs 10489 and 10428 (merge, one surface): U1.

## 7. What still grows with the holes afterwards

Each cut still does work on the whole body, so N cuts stay Θ(N²) with a smaller constant:
- the join: `contact_over` 138M → 513M and `bool_connect` 135M → 461M from 24 to 99 holes;
- per finish: `validate_closed` about three times, the session box, `edge_stands` and replay for every edge, check 7's walk, `coincident_wedges_disjoint`, `sort_into_pieces`, the merge scan, one or two whole-body clones;
- each cap's ball, winding and ring nesting, linear in its rings;
- names, `naming-a-boolean-chain-is-theta-names-per-step`.

No carry fixes these. Grouping cuts whose tools are apart into one operation does (the row's answer 2). After U1–U4 the join
is the largest single cost, so price it before U5.

## 8. Ratified text, and Ev

**No ratified decision has to change, and nothing here is a question for Ev.** `[one-way.places]` already says "What a finish has shown is a fact
about its support, so it is carried wherever that support is unchanged and derived wherever it is not", and `[determinism]` that "A bit-key is a proof".
Ev said of the embedding question that "finish can trust other finished bodies' caches" (PR 7101). The in-solid census is settled by PR 9621.
The checkout is shallow (history starts 2026-12-22 for these lines), so the wording's own approval was **not** traced; it is relied on, not changed.
One prose sentence is loose and U3 should mend it: `validate_geometric`'s "Tier 3 is local" says checks 1–6 read "an entity"; checks 2, 4 and 8 also read both faces' extents.
It stays true of what it is used for, that no check reads two solids. It is a doc comment and not ratified.
