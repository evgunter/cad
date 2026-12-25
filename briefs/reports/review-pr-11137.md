# Review of PR 11137 at 998990d4a5e, against 266f793cb0c

**Verdict: APPROVE-WITH-FIXES.** I found no silent wrong answer. Three findings turn the lint job red (1-3). One is a false statement in the PR body and the row file (4). The rest are small.

**Mutants: none has a result yet.** 18 mutants plus an unmutated control are running over topo's `ci` profile now. The first attempt was held up by an instrument of mine: it read every face at every census, under the profile that includes the slow set. I stopped it at 5892 of 7562 rows and restarted with the `ci` profile. Results follow in a second message, with a full clippy listing.

Probes: branch `scalar/review-chart-regions-ordered-by-sense`, commit 331697e7304, `analysis/scalar/review-chart-regions-ordered-by-sense/`.

## Findings

1. **MINOR, blocks CI. DEMONSTRATED, sure.** `cargo fmt --all --check` is red at `crates/sweep/tests/a_loop_round_its_wall_bounds_no_chart_region.rs:232` (the one-line `glued_pair_overlap(...)`). Base is clean.
2. **MINOR, blocks CI. DEMONSTRATED, sure.** `cargo clippy -p topo --all-targets --all-features -- -D warnings` exits 101: unused variable `sphere`, `crates/topo/src/pcurves/pole_slit_tests.rs:1151`. The diff adds the binding and nothing reads it. Clippy stopped at the lib-test target, so more could stand behind it.
3. **MINOR, blocks CI. DEMONSTRATED, sure.** `scripts/gates/system-libm-calls.sh` is red: "crates/topo/src/chart_region.rs: 3 allow/expect scope(s) of clippy::disallowed_methods, pinned at 2". The new scope is the `#[expect]` on `ScaledFace::build` (`chart_region.rs:3673`), and the pin is in `scripts/gates/system-libm-scopes.counts`. It is green on base, and I saw no other red in `scripts/run-gates.sh`.
4. **MINOR. DEMONSTRATED, sure. The prose is false and the code is right.** These say that no area is certified of an outline too thin to check:
   - the PR body: "no area is certified of it", "Over its partner it ends in `Escalated`", "Within it no area is certified";
   - `work/scalar/a-mean-width-or-thickness-is-not-a-distance-margin.md:498-499`, and `:517`;
   - the name and doc of `an_outline_whose_area_shows_no_order_certifies_no_area` (`chart_region_order_rows.rs:167-172`): "gives only the answer that no order enters ... over it, the refusal of its own width".

   The interior witness is still asked, and it does certify. A dumbbell with a neck 0.3 to 1 ε wide and lobes 120 ε by 400 ε has a mean width too small to show its order, and over its partner it reads `PositiveArea`, under a turned sense too. In my fuzz at 1e-9, 220 of 322 sharing pairs with exactly one thin, turned outline read `PositiveArea`. Every one really shares area. `shared_area`'s own doc (`chart_region.rs`, item 4) has it right. The true statement is: no reading that walks the outline by its order certifies anything of it.
5. **NOTE. BY-INSPECTION, sure.** A caller of the public door who misstates the facing gets `SenseInverted`, whose sentence says "face {face} is inside-out: its stored orientation disagrees with its boundary". That is then false, because the face is sound. `CarrierPremise`'s doc (`chart_region.rs:1235`) names the refusal but not that its words blame the face. It also does not say that the facing is ignored where the pair shares one surface key and on cylinder pairs, so a wrong one goes unseen there.
6. **NOTE. BY-INSPECTION, sure.** `a_sense_is_stated_against_the_charts_own_normal_on_every_kind` (`chart_region_order_rows.rs:251-293`) says "every closed-form kind". Its `kinds` are cylinder, sphere, cone (both nappes) and spindle (both sheets). The plane and the ring torus are missing. My own probe covers both and they hold.
7. **NOTE. DEMONSTRATED, likely.** One fixture still has faces wound against their sense. In `census::standing_rows::every_search_names_the_candidates_that_stand`, four cylinder faces read against themselves give `SenseInverted`. By reading, they are the back faces of the sheets `wall`/`walls` build (`census/standing_rows.rs:66-96`). The row passes. The other sheet fixtures got `AGAINST` on the back face in this PR.
8. **NOTE. BY-INSPECTION, sure.** The full-wrap cylinder band path answers before `ScaledFace::build` and checks no sense. A full wall with a wrong sense is not refused there, so the body's table ("the public doors: refuses") is too wide by this case. The answer is a band overlap in heights, which no order enters.

## The seven claims

1. **No area certified and no pair called apart on a wrong order: HELD.** Fuzz of 7,500 random thin pairs at each of 1e-9, 1e-6 and 1.37e-12, in both argument orders and all four sense combinations, against exact rectangle areas: no `Empty` on a pair that shares area, no `PositiveArea` on one that shares none, no sound pair read as inverted.
2. **Sense against the chart's own normal on every kind and map: HELD** on what I ran. 30 bodies (extrudes, revolves, lofts, an elbow, a ball, tori, cone and cylinder wedges), as built, mirrored and mirrored twice, at three ε. No sound face read `SenseInverted`, and every face that could be read refused once its sense was turned (`SenseInverted` on open surfaces, `RestOfSurface` on closed). Plane faces with arcs in their trim refuse `NonPlanarTrim` and are not covered. The folded copy and the cylinder pair I checked by reading only.
3. **`CarrierPremise`'s facing at each caller: HELD, by reading.** `confirm_patch`'s Presence arm covers every `RestVerdict`. For the public misuse, see finding 5.
4. **`area_deduced` turning a touch into an overlap: HELD.** 945 scenes per tree and ε, with gaps from -30 to +30 ε at ends, sides and corners, plus a neck laid along or just off a block's end. Head adds no `SameSideInterference` on a pair that shares no area. The ones my probe flagged are on both trees, and are the neck's own side wall in band of the block's. The finding does change where only a neck 0.3 to 0.5 ε wide crosses a block: base said `CensusUndecidable`, head says `SameSideInterference`. The interiors do meet, so head is right.
5. **The record of decisions: HELD, by reading only.** On an open surface with an undecided turn, the thin outline's own area gate cannot pass, so an escalation is always left on the record. I found no path that loses it. I ran nothing of my own at `Interval` or `Sym` on this.
6. **What moves:** see the next section.
7. **Fixtures put right: HELD, by reading.** The back of a sheet does run the other way round, so `AGAINST` is a correction, and `set_sheet_sense` winds the loop to the sense. I found none that hides a body a user can build.

## Movers (claim 6)

Two solids, a block and a thin prism, resting, flush or sunk, bare and with a record, at 1e-9, 1e-6 and 1.37e-12. The first set is 405 scenes per run. In every group below head is the right one, or the more exact refusal:

- **Thin cap apart from the block, with a record:** `Orientation` escalation or `DegenerateLoop` became `StaleContactDeclaration`. Every one is truly apart, by 12 ε or more.
- **Dumbbell or groove over the block, bare:** a list of edge and vertex findings became one `ConformalPatch`. With a true record, the region's refusal is gone.
- **The same, flush:** `TouchInterference` or `CensusUndecidable` became `SameSideInterference`. All truly overlap.
- **Triangle cap 8 or 15 ε high, inside the block's face, with a record:** `Orientation` escalation became `Area` escalation. Still refused.
- **The same cap straddling or abutting the block's edge, with a record:** `Orientation` escalation became `CensusUnsupported/TouchingBoundary`. On the straddling ones "touching" is not what the pair does, but base says the same of a 21 ε and a 40 ε cap, so this is the existing walk rule and not this PR's.
- **Newly refused, with a sound face: none seen.**

**What these scenes do not cover.** 117 of the 405 panicked at each ε, because my fixture could not describe strips of 1 and 5 ε or triangles of 1 and 3 ε (and sunk ones of 8 ε). In the second set, 393 to 459 of the thin bodies were refused by their own at-rest gate before the pair was asked. Neither group tests anything.

## Runs

- topo fast set (`ci` profile) at head: 6717 run, 6717 passed, 996 skipped.
- `demos/tour` and `demos/wild`, clippy with all targets and `-D warnings`: green.
- `tools/k-lint` tests, `predicate_roster` included: green.
- `scripts/work.py lint`: 0 problems.
- fmt, clippy on topo, gates: red as in findings 1-3.
- Instrumented run: each face read against itself at every census holding a region door, over 5892 rows of topo. The only inverted faces are those in finding 7. Seven rows failed and four were cut off under the instrument. I have not yet separated its own effect from anything else. All of the `ci` set passes unpatched.

## Style

- **Q on readability:** `build`'s seven-arm match (`chart_region.rs:3702-3719`) interleaves `if closed_surface` guards with the open-surface arms. Matching on `(closed_surface, turn)`, or splitting on `closed_surface` first, would show the two rules whole.
- The `disallowed_methods` expectation: its reason is accurate, and needs the pin in finding 3.
- `ChartRegionError::SenseInverted`'s doc (`chart_region.rs:419-421`) has a broken wrap: "its outer loop's" stands alone on a line.
- Tests ask a face against itself with `Facing::Opposite` (`pole_slit_tests.rs:1094`, `:1251`). It is ignored there, but it reads as a claim, and `Same` is what is true.
- Stale mentions: `work/onecopy/chart-region-refusals-that-mix-classes-await-their-split.md:26` still names `chart_region_orientation`; `work/charttail/declared-pair-overlap-takes-door-ones-verdict-from-its-caller.md:47` describes the old premise.
- The row's "Unit 5, where it stands" section (`:506` on) has to come out. The PR body says so.
- The prose on a loop's order in the planar and cylinder lemmas reads right.

## Deviations, judged

- `DegenerateLoop` kept for closed surfaces: right. Read on, all but a sliver could be called apart from a face inside it.
- A ring's sign no longer checked: sound, since a ring only takes area away. By reading.

## Not done

- Mutants (running), and the full clippy listing after finding 2.
- `sweep` and `editor-core` suites, `revalue`'s slow rows, the doc gate, topo's slow set.
- A torus or sphere with a small patch, and a chamfer strip, through the whole census. Those kinds were read at the region door only.
- Any run of my own at `Interval` or `Sym`.


# PR 11137 at 998990d4a5e, second message: mutants and clippy

**The verdict stands: APPROVE-WITH-FIXES.** Six mutants stayed green (finding 9). Six slow-set rows are red at the unpatched head (finding 10), and I am building base now to see whether they were red before this PR.

## Mutants

18 mutants over topo's `ci` profile (6717 rows, slow set not run). The unmutated control, on the patched source, passes all 6717.

**Red, so held by a row** (count of rows that fail):

- No refusal for an outline against its sense, read on as shown (4) or as thin (4).
- An undecided turn (`Ok(None)`) on a closed surface read on (2).
- A thin outline taken as shown (3).
- A thin outline walked (2).
- A ring's area with its sign (8).
- Facing ignored for the second plane (78); the cylinder pair's sense turned (13); the folded copy's sense turned (13).
- The facing swapped in the record path (53).
- The facing swapped at `confirm_patch`'s Presence arm (1): `vertex_on_edge_records::a_removed_member_consumes_only_where_the_touch_is_found_on_it`, whose name is about something else.
- The facing swapped in `pair_region_verified` (1): `census::tests::the_backing_consult_holding_no_region_door_answers_false`, also by its name about something else.

**Green, no row holds it:**

9. **MINOR. DEMONSTRATED that the `ci` set stays green, sure. What each one could change is by reading, likely.**
   - **`closederr`**: on a closed surface, the turn's own escalation (`Err(diag) if closed_surface`) is dropped and the outline read on as thin. This is the one I would add a row for. It is the case the PR body gives for refusing: all but a sliver, read on, could be called apart from a face inside it. The turn is read at `Band::enclosure_sign`, so I expect this arm only over boxes. The row would be at `Interval`: an outline on a sphere or torus whose area box straddles the bound.
   - **`inband`**: `CarrierPremise::InBand(Facing::Same)` at `census.rs:9494` stated the other way round. No row notices, so nothing pins that caller's facing. It is right by reading. A wrong one should refuse a sound pair as `SenseInverted`.
   - **`spliceall`** and **`dropall`**: the turn's decisions always kept on the record, or never. No row holds which are superseded (your claim 5), so that rule rests on reading alone.
   - **`outlines`**: for a thin outline, the outlines' "touching" and "alike" are kept. By reading this changes the refusal from `Escalated` on the area to `TouchingBoundary`, not an answer.
   - **`match`**: matched rotations also tried on a thin outline. By reading this is probably equivalent, since the matched area is gated on the same width.

## Clippy

The full listing with `--keep-going`, all targets and features, no `-D`: the unused `sphere` in finding 2 is the only warning in `topo`. Nothing stood behind it.

## Slow set, partly run

10. **Red at head. DEMONSTRATED, sure. Whether this PR caused it: not settled.** My first report said seven rows failed under my instrument and that its effect was not separated. I reran them on the unpatched head. One passes, so that was my patch. Six fail, all in the slow set, which the `ci` profile skips:
    - `boolean::refusal_routes::offer_rows::every_withdrawn_tolerance_stays_withdrawn`
    - `boolean::section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section`
    - `chord_join::torus_ring_rows::a_run_on_a_spiric_oval_winds_its_island_as_the_oracle_does`
    - `chord_join::torus_ring_rows::a_run_on_the_tubes_top_or_bottom_circle_winds_its_island_as_the_oracle_does`
    - `chord_join::torus_ring_rows::a_torus_ring_run_winds_its_island_as_the_oracle_does`
    - `live::tests::production_reads_an_edges_curve_only_through_the_view`

    The three `torus_ring_rows` fail on a count of recorded verdicts. The `live` row names `topo/src/live.rs:619`, which this PR does not touch. That suggests they are older than this PR, but I have not shown it. The base run answers it, and I will send that result when it is in.

The mutants are in `mutants.py` on my branch. My checkout is reverted, and nothing is pushed beyond 331697e7304.
