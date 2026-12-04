# Delta review: PR 8142, second-order-arm, `04fefe7f45..143cc0d38` (single FULL)

**Verdict: APPROVE-WITH-FIXES.** No false certificate found. Every guard mutant reds its row; the
8153-placement pin reds all four witnesses; the moved tie matches a fresh read field for field under five
motions. Owed, text only: the composed exit **fires on no body tier 3 accepts**, undisclosed (MINOR-1).

**Probes** (`review/second-order-arm-delta-probes/run.sh`): mutants/traces `REVD_MUT`; row
`wedge_end_doors::review_probe_every_moved_tie_field_matches_a_fresh_read`; traces over the topo+sweep
fast set (7645 tests) and the census list (148, slow rows included).

## Claims
1. **Composed exit: HOLDS as code; never fires on a body (MINOR-1).** It fires where `Facts::ties[v]` is
   empty: every kept tie's `lever(t.arm())` failed. Trace: `REVD-EXIT` 3×, all in the fixture row
   `a_pair_holding_a_tied_vertex_…`; `REVD-DROP` 0; `EndRead::Never` (no run/carrier) 0. Why: `read_tie`
   keeps a tie only once the funnel decides `Margin::sagitta(size, arm)` Positive at that arm; `f64`
   refuses NaN (`predicate.rs:3828`), `Interval` any decoration below `Def` (`interval.rs:1419`), and
   `lever` drops exactly those. Everything else (`Point`, `Through`) splits, as claimed. Pin: `interim`
   reds the kiss, the tangent hole, the box and the re-pinned row (DEMONSTRATED). Refused though a split
   would read it: none on any body. Split though nothing reads it: the bore rim's lens, half 1 walking
   1536–1815 splits per pose before `{Edge(6v1), Departure}`, where 8153 refused at once.
2. **One spelling: HOLDS.** `ties`' key set is 8153's `tied` (same filter, `injective.rs:602`); the exit
   is its empty-list subset. A dropped tie beside a read one escapes both (list non-empty; `tied_apart`
   finds no tie on its edges): a split to the floor, fail-closed, and unreachable for claim 1's reason.
3. **Census: HOLDS** (`fa0abf4d3`). `none` and `noexit`: 3171 identical `TMPGATE` lines, receipts
   included. No `Crosses` or pinned refusal moves; the 34 cusp gains equal pre-merge `gate-after.txt`.
   Boss refusals 80 → 56; 4v1×11v1@8v1, 7v1×8v1@11v1/12v1, 8v3×10v1 recover. 8153's time saving is gone
   (345 s vs 214 s), as stated. The re-pinned row pins what is true (four poses `Embedded`, lens halves
   typed); 8153's depth pin `refuses_at_its_ties` was deleted, not replaced (MINOR-1).
4. **Guard rows: HOLDS (DEMONSTRATED).** Each reds its row: onside/noonside, along/noalong, opp/noopp,
   slope/noslope, vlever/vbigrun, `parts`, `sideon`, `stuck` (`stuck` pins pure `end_exit`, not
   `departure`'s wiring). `norun` reds **nothing** (MINOR-2). Only `along` is a real-body negative; the
   rest are presentation fixtures tier 3 refuses first, undocumented as such (S-4).
5. **`parts` at the tie's arm: HOLDS.** `parts([x.sine, y.sine], &psi, Some(tie.arm), band)`
   (`injective.rs:1598`): the shorter tied edge's extent from below, no longer than the faces' reach
   from `v`, so it errs strict.
6. **Mirrored `sides`: HOLDS (DEMONSTRATED).** The probe compares sides, edges, signed ray, across,
   parting, `parting_dir`, `kappa_rel`, arm, horn against a fresh read under turn, mirror, mirror·turn,
   turn·mirror, two mirrors: 20 ties, all match. `ray_pair` matches `sides()` in either order
   (`validate.rs:9601`), so reads a moved body as a fresh one. `noswap` reds the PR's row; `nodirneg`
   passes it (S-3) but reds the probe and the tangent-hole witness.
7. **Refactors: HOLDS.** `side_on` is the three copies verbatim, no fourth (grep). `EndRead`/`EndExit`
   map as before except extent None, split → refuse (intended, A S-3). `parting_dir` is tier 3's f64
   unit, not an `Interval` division; no census verdict moved.
8. **Rows and text: HOLDS.** Curved-horn row, P1 `Through`, P2 class and four-site rows, the dated
   stations line, `folded_lever_arm` (`dihedral.rs:1164`), B's stale lines: all present. One stale doc
   came in with the merge (S-1).
9. **CI: HOLDS.** Run 47265699573 kernel: cone-legs ×3 ε, `recourse_roster`, the two inherited slow rows.
   The timing bar is **main's**: the same row costs 1.036 s on `green/p1-batch-a` (47262026679) and
   1.027 s on `scalar/a-value-view-door…` (47250814910), neither holding this PR; 0.82–0.93 s on four
   others, 0.912 s on this PR's `946826cb7`. No `TMPARM` line names it.

## Findings
**MINOR-1 (DEMONSTRATED + BY-INSPECTION): the composed exit is a guard no body reaches, undisclosed.**
- `departure`'s doc (`injective.rs:11990`) and `Facts::ties` (`:535`) speak of "a tie kept with no run"
  as tier 3's output; tier 3 never produces one (claim 1). Only `Boundary::with_tie`, a state tier 3
  cannot make, pins it; no body row reds it since `refuses_at_its_ties` went.
- Per the 22:10Z ruling that goes in the doc beside it; the PR body should say it fires on no body today.

**MINOR-2 (DEMONSTRATED): extent None → `Never` in `second_order_edge` (A S-3's fix) has no row.**
`norun` reds nothing; `an_end_splits_only_where_a_smaller_cell_may_read_it` claims "red if … no run walks
to the floor" but reads `end_exit` alone. `Never` fired on no body in either trace.

**NOTE-1:** between pre-merge `gate-after.txt` and the composed census, `a_tipped_rod_whose_origin…`
(60 → 48 E), `a_wall_through_a_box_edge…` (73 → 65), `rods_across_the_wall…` (84 → 78) lost asks to
`Edge/Departure`; no `TMPARM` line touches them, so main's merge, not the arm (inspection). The PR body's
"go to all `Embedded`" predates the merge.

**NOTE-2:** slow row `a_closed_conic_in_the_partners_face::a_hole_sharing_the_rim_…_leaving_it_tangent` is
red here at tier 3 (`TiedVertexUnread … HigherOrder`) and on main `dca091225` alike (`main-run.txt`);
unfiled.
## Style

Exercised Q1 (copies, constants grep), Q2, Q3 (mutants), Q4, Q5, Q6. Q8 **not** for `injective.rs`
(38k lines); `rest_facts.rs` read whole.
- **S-1** `crates/sweep/tests/a_tied_vertex_is_kept_as_a_fact.rs:11-14`: "the second-order arm not built,
  refuses a solid holding one `Uncertified { Vertex(v), SecondOrder }`": 8153's text, kept by the merge,
  false beside the re-pinned row. **sure**.
- **S-2** `rest_facts.rs:278`: `mate(body, he).unwrap_or(he)` silently keeps an arriving side if a mate is
  missing; fail-loud would refuse. **likely**.
- **S-3** `wedge_end_doors.rs:1368`: the PR's moved-tie row compares the ray by `|dot|` and never reads
  `parting_dir` or `across`; `parting_dir` is what the arm reads, so a dropped negation passes it. **sure**.
- **S-4** `injective.rs:38516` `mod tied_rows`: negatives no body reaches, not called presentation
  fixtures in the doc (the 22:10Z ruling). **likely**.
- **S-5** `injective.rs:38540`, `:744`: two more copies of the `KeyData::from_ffi((1<<32)|n)` constructor
  (8 in the file) beside the shared `pub(super) fn key` at `:35189`. **sure**.
- **S-6** `rest_facts.rs:75-79`: `across`, `parting`, `parting_dir`; for a non-horn tie `across ==
  parting_dir` bit for bit: three homes for "which way it parts" where A S-2 asked for one. **likely**.
- **S-7** `injective.rs:36-42`: the module's arm list names `second_order_edge`, not the vertex reading.
  Predates the delta. **likely**.
- **S-8** `injective.rs:1595`: `Sign` → `±1.0` re-spelled inline. **unsure** (taste).

## Delta check (`143cc0d38..9a930c5c0`): LAND

All nine items verified; nothing more is owed. Mutants were re-applied at `9a930c5c0` (`REVD_MUT`, as before).
1. **MINOR-1: HOLDS.** Disclosed at `departure` and `Facts::ties` as a fail-closed defence that no body
   reaches. The stated reason is the one this review demonstrated: the funnel refuses NaN (`f64`) or
   sub-`Def` (`Interval`) arms, which are exactly the arms `lever` drops.
2. **MINOR-2: HOLDS.** `an_end_with_no_run_is_never_read_at_second_order` calls `second_order_edge`
   (Parted with a run, Never without). `norun` turns it red, and only it.
3. **Moved-tie row: HOLDS.** It passes at base. `nodirneg` and `noswap` each turn it red.
4. **`tied_rows` doc: HOLDS.** The list is right: `along` is the only real-body negative. `norun` is
   rightly a fixture.
5. **Depth pin: HOLDS.** `noexit` reds the refuse cases (":18661, kept on the wall: Split"). `interim`
   reds the split case (":18689, a tie the question reads … splits: Refuse").
6. **NOTE-1: HOLDS**, by my own run of `rods_across_the_wall_join_along_their_rulings` through the
   census door:
   - 84/84 `Embedded` at `f42bbc603`, 8114's first parent, which has no crate diff from `d80b9497d`;
   - 78/84 at `2e60acaa5` (8114), the six lost asks refusing `Uncertified{Edge,…}`.
   The lane's data for all three tests matches this.
7. **NOTE-2 row: HOLDS.**
   - The lane's runs show PASS at `bf5682378` and FAIL from `28c09a070`.
   - The cause is stated truly: `settle` (`tied_vertex.rs:304`) passes only two straight `HigherOrder`
     sides, so two coincident arcs refuse `TiedVertexUnread HigherOrder`. That matches the panic.
8. **Style: HOLDS.**
   - S-2: `moved` returns `TransformError::Corrupt { found }`, which is the documented "reference that
     does not resolve" variant. It is surfaced as `MoveError::Map`, so it is fail-loud and correctly typed.
   - S-6: `across` is now `Horn::across`, and `across()` returns `parting_dir` off a horn. That is what was
     stored before, so it changes no reading.
   - Base runs pass for the moved-tie row (the adopted probe), the tangent hole, the box, the kiss and
     the four tied-vertex rows.
   - S-1 and S-5 are fixed.
9. **CI (run 47285757408, head `9a930c5c0`): HOLDS.** Kernel is red only on cone-legs ×3 ε, the two
   inherited slow rows and the timing bar (main's, claim 9 above). `recourse_roster` no longer reds.
