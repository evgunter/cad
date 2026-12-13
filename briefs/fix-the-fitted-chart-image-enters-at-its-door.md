# Fix list — PR 9209, the fitted chart image enters at its door (first half), with the second half (SCALAR)

The review of the first half's frozen head `de9475eb00` is appended verbatim below. Every item is the orchestrator's ruling. Fold them into your second half: same branch, same PR. When both are pushed, the same reviewer does a delta read of the whole. `docs/prompts/implementer-discipline.md` binds, foreground rule included.

## Rulings

1. **Finding 1 (MINOR, demonstrated): `admit_net` takes a vacuous check, and no gate reads its callers. TAKEN; make it a type and a census.**
   - `B` is bounded by a sealed trait that only certificate results implement (the incidence limbs, `SsiCertificate`, `PlaneNurbsLimbs`, and what the second half adds). `admit_net(.., |_| Ok(()))` then does not compile; add a compile-fail doctest.
   - The test helper at `edge_nurbs.rs:4169-4175` stops using the vacuous shape: it uses a real check, or a test-only door that says what it is.
   - A census reads `admit_net`'s callers, by extending `from-computed-sites` or `certification-doors`, whichever already counts doors. A new caller then fails a gate until registered. The reviewer's probe 2 (the mint's marker replaced by a vacuous entry, all 74 gates green) must go red.
2. **Note 2: `entered` / `entered_in_lane` take the lift as a plain `&dyn Fn(f64) -> T`. TAKEN.** The lift is a type only `admit_net` constructs (a sealed token passed to the builder), so building the `T` net outside the entry does not compile. "One door" becomes a type, not a marker convention. When the second half moves the mint through the entry, `general_image_lane`'s marked lift goes with it.
3. **Note 3: at `Sym` the number and order of minted unknowns move. TAKEN.** Run the `Sym` golden and serial slow rows. List the move in the PR body. Re-baseline any row it moves with a sentence saying what moved and that it is right (one lift of the admitted image instead of two).
4. **Findings 4 and 5 (MINOR, stale docs). TAKEN.** `edge_nurbs.rs:51` and `:3244` say the producer lifts. The `in_band_rim_rows` doc comment was displaced by `mod net_entry_rows;`.
5. **Note 6: in the pair lane, the returned bound is not always about the admitted net. TAKEN.** Where a chart's exact image certifies, say in the lane's doc what the bound is about. If that arm cannot reach `Ok`, make it a typed fault rather than a comment.
6. **Note 7: the pair lane's second image is pinned only by slow rows. TAKEN.** Add a fast row in `net_entry_rows` for the pair lane (and one for the residual lane, per claim 7). The mutant "the pair lane enters image A twice" must turn it red.
7. **Note 9: the sweep's producer list. TAKEN.** Add `offset_fit::fit_offset*` and `PeriodicNurbs3::interpolate` to the body's pass 2, with the reviewer's dispositions.
8. **Style.**
   - The in-band row compares the lane against a hand copy of its own closure (`net_entry_rows.rs:109-127`). Compare it against an independent reading, or drop that assertion and keep the `hull_sup ≥ 0.5·off` one that does work.
   - `entered_in_lane`'s mapping of a build failure to `CarrierDomain` (an arm its doc calls unreachable): make it a typed fault or say why it is reachable.
   - The stale `on_carrier_domain` citations in `work/inlane/an-edges-parameter-ends-enter-a-carrier-piece-as-constants.md:30` and `work/scalar/f64-built-data-is-built-at-t.md:21`: correct them.
   - The combinator's ceremony (callers drop the net) stays: DL5.2 puts the value beside its bound, and the entry is what makes the check run on the built net.
9. **Class (the reviewer's note):** a generic door in `solved.rs` exports its lift to callers no gate reads. Item 1's census covers `admit_net`. Make it cover `decide_admit`'s callers too, if 9200 has landed when you get there; otherwise say so in the report, and it rides 9200's own census.

## The review, verbatim

# Review — PR 9209 at frozen head `de9475eb00` (SCALAR, the fitted chart image enters at its door)

## Verdict: APPROVE-WITH-FIXES

No MAJOR. The three edge certificates do lift their fit inside `admit_net`, the check runs on the net the entry built, both fast sets are green, and the PR's mutant and two of mine are pinned. The fixes are one contract hole in the entry (finding 1), stale prose (4, 5), and an understated "what moved" (3).

## Findings

1. **MINOR — DEMONSTRATED — `admit_net` is an unmarked, uncensused re-entry for any `f64`, and its check may be vacuous.** (`sure`)
   - `crates/geom-core/src/solved.rs:317`: `N`, `B` and the check are unconstrained, so `admit_net(&x, |c, lift| Ok(lift(*c)), |_| Ok(()))` returns `Admitted<T, ()>` and `.into_parts().0` is a free `T`. `decide_admit` refuses a check that bounds no reach; this sibling does not.
   - Probe 1 (an example binary in geom-core, since removed): `Admitted<Interval, ()>` compiles and runs with a no-op check and a builder that ignores the lift and the candidate.
   - Probe 2: in `pcurve_cache::general_image_lane` (`pcurve_cache.rs:3673-3677`) I replaced the mint's marked lift with `admit_net(&image, entered_in_lane, |_| Ok(())).map(|a| a.into_parts().0)`. All 74 `scripts/gates/*.sh` stay green, and `from-computed-sites` reports 130 where it reported 131: the owed marker disappears and nothing notices. I did not compile this edit; it has the same shape as the in-tree test helper below.
   - The tree already uses the vacuous shape: `edge_nurbs.rs:4169-4175` (`on_carrier`, test-only).
   - The doc lists "what it does not hold, all of it the caller's", but no gate or census reads `admit_net`'s callers. DL5.2's "a caller cannot have the `T` without its check" holds here by review only.

2. **NOTE — BY-INSPECTION — `entered` / `entered_in_lane` take the lift as a plain `&dyn Fn(f64) -> T`.** (`sure`) `edge_nurbs.rs:3856,3872`, both `pub(crate)`. Any crate-internal caller builds the `T` net without the entry; `general_image_lane` does exactly this (disclosed, marked). Claim 1's "one door" is a marker convention, not a type.

3. **NOTE — BY-INSPECTION — at `Sym`, the number and order of minted unknowns move, which the PR body does not list.** (`likely`)
   - On main, `general_chart_image` lifted `straight` inside `chart_image` and then lifted the climbed image again: two sets of `from_computed` unknowns on a climbed path. The head lifts only the image that is admitted.
   - In `nurbs_pair_limbs`, chart A's net used to be minted before chart B's feet (`measured_foot` in B's hook); it is now minted after them. In `residual_nurbs_limbs` the net is minted after the `reported` gate.
   - `Sym<T>` is `CertifiedEnclosure` (`sym.rs:5627`), so these lanes are reachable there. No fast-set row moved; I did not run the Sym golden or serial slow rows.

4. **MINOR — BY-INSPECTION — two docs still say the producer lifts.** (`sure`) `edge_nurbs.rs:51` (module doc: "in C6's `f64` lane, lifted to the caller's scalar") and `edge_nurbs.rs:3244` (`chart_image`: "is lifted to `T`"). `chart_image` now returns `NurbsCurve2<f64>`.

5. **MINOR — BY-INSPECTION — a doc comment changed owner.** (`sure`) `mod net_entry_rows;` was inserted at `edge_nurbs.rs:5116`, between `in_band_rim_rows`' doc comment (5108-5113) and its module (5120). The "stated arc rim read in band" paragraph now documents `net_entry_rows`, and `in_band_rim_rows` has none.

6. **NOTE — BY-INSPECTION — in the pair lane the returned bound is not always about the admitted net.** (`likely`) `edge_nurbs.rs:1890-1955`: where a chart's exact image certifies, limbs 1 and 2 are the exact cache's and the tube is about its polyline; the fitted net of that chart is read only for its knots. The value in `Admitted` is still the fitted pair. The in-code comment says no such witness reaches `Ok` in this lane, so this is latent.

7. **NOTE — DEMONSTRATED — the pair lane's second image is pinned only by slow rows.** (`sure`) Mutant M5 (`enter` lifts `image_a` for both charts): the geom-brep `ci` fast set is 2892/2892 green. With `--ignore-default-filter`, 5 rows go red (`spline_pair_any_carrier` ×3, `spline_pair_arc_rim` ×2). Those live in `tests/`, which this diff does not edit.

8. **NOTE — DEMONSTRATED — before this PR the incidence lane's check was unpinned in geom-brep's fast set.** (`sure`) Under the PR's mutant `net-entry-unchecked`, exactly the four new rows go red and the other 2888 pass. The new rows are the only fast pin.

9. **NOTE — BY-INSPECTION — the sweep's producer list is incomplete, harmlessly.** (`likely`) Pass 2 omits `offset_fit::fit_offset*` (a fitted surface net) and `PeriodicNurbs3::interpolate` (inside `ssi::fit_loop`). I checked both: the offset fit is `f64`-only (`OffsetFitLane::<f64>::fit()` is the one constructor) and `SsiBranch` holds `f64` throughout. I found no lift the sweep missed.

## Claims

1. **One door for a fitted net — held, by convention.** Certificate-side lifts all go through `admit_net`; the one other production lift is the marked `general_image_lane`. I grepped `interpolate*`, `approximate`, `broken_interpolant`, `fit_*`, `PeriodicNurbs3::interpolate` and `map_scalar` near each across `crates/*/src`, `demos`, `tools`. Not traced: every `map_scalar` in topo; I sampled sweep, boolean/reduce, replace_face and quad_lane, all stated or test data. See findings 1 and 2 for why "one door" is not enforced.
2. **No net leaves unchecked — held for the built net, falsified as a guarantee.** The entry cannot return without calling `check` on the value it built (no `B` otherwise). But the check can be `|_| Ok(())` and the gates do not see it (finding 1). Also, all three consumers discard the admitted net (`let (_, cert)`, `*admitted.bound()`), so nothing downstream relies on `Admitted`.
3. **The bound is the certificate's — held for the residual and incidence lanes; held with finding 6's exception for the pair lane.** `residual_nurbs_limbs` reports `cert.hull_sup`; `plane_nurbs_incidence` reports the tuple `incidence_limbs` returned; neither reads the net past its bound.
4. **Nothing moves — held on what I ran, with finding 3 as a correction.** Fast sets at default ε and at 1e-12 are green. The body's "only possible move" omits the `Sym` mint count and order.
5. **The rung read is a structure choice — held.** `on_straight` (`edge_nurbs.rs:3457`) feeds the stop test and the first rung's nodes (`crossings`, `pieces`, `broken_interpolant`). Both only select which `f64` image is proposed; the image is then certified by `certify_branch` (residual lane) or by the mint's door. No certified number rests on it. The body understates slightly: the first curved rung's nodes can move too, not only the miss. In my differential on one `Interval` fixture (slanted chord on the quarter cylinder, 65 stations), old and new reads were bit-identical at every station.
6. **The type change is safe — held.** The whole fast set builds and passes with `Admitted<V, B = Reach>`. A trial merge with PR 9200's branch conflicts only in `solved.rs`, and 9200 keeps `Admitted<V>` with `Reach`. The `compile_fail,E0277` doctest fails for the right reason (`Dual<f64>: Certifies` not satisfied), and the `Interval` twin compiles.
7. **The rows pin the contract — partly.** The PR's mutant turns all four rows red. What still passes:
   - A wrong entry in the residual or pair lanes: the rows cover only `plane_nurbs_incidence`.
   - A vacuous check at any new caller.
   - The in-band row's first assertion compares the lane with a copy of its own body through the same `admit_net`, so a mutation inside `admit_net`, `entered` or `incidence_limbs` moves both sides together. The `hull_sup ≥ 0.5·off` assertion is the one that does work.
8. **The sweep is complete — held for lifts, incomplete as a list** (finding 9).

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 not done in full: `edge_nurbs.rs` is over 5000 lines; I read the module header, the three consumers, the producers and the test module head.

- **Q7** `solved.rs:317` — the entry is a three-closure combinator whose `candidate` argument is only passed back to the first closure. All three production callers take the result apart on the next line and drop the net. The type adds ceremony and holds nothing a reader later relies on. (`sure`)
- **Q1** `pcurve_cache.rs:3676` and `solved.rs:325` — the entry's lift (`|x| T::from_computed(x)`) is spelled twice, once inside the entry and once at the mint. This is the fix minting a second copy of what it centralises; disclosed as the second half's. (`sure`)
- **Q1/Q3** `net_entry_rows.rs:109-127` — the row restates `plane_nurbs_incidence`'s closure by hand ("The certificate read by hand"). It is a copy of production code that will drift, or stay equal trivially. (`likely`)
- **Q3** `net_entry_rows.rs` off-the-wall rows — green on main as well; they pin the mutant, not the entry. Fine, but they are not evidence of new behaviour. (`likely`)
- **Q2/Q5** `solved.rs:288-296` — the doc's "what it does not hold, all of it the caller's" is an invariant nothing enforces, at the one place DL5.2 says a caller cannot bypass. (`sure`)
- **Q4** `work/inlane/an-edges-parameter-ends-enter-a-carrier-piece-as-constants.md:30` and `work/scalar/f64-built-data-is-built-at-t.md:21` cite `on_carrier_domain`, which no longer exists. The doc rotted; the code is right. (`sure`)
- **Q7** `edge_nurbs.rs:3872-3880` — `entered_in_lane` maps a build failure to `CarrierDomain`, while `entered`'s own doc says it refuses nothing it is handed. It is an invented mapping for an arm said to be unreachable. (`unsure`)
- **Q5** `edge_nurbs.rs:3249-3254` — "They are the same bits" (mint and certificate) now depends on two separate lift sites agreeing. True today. (`unsure`)
- **Q6** Deviations: see below. (`likely`)
- **Class note.** Finding 1 is one of a class: any generic "door" in `solved.rs` whose marker is `door` exports its lift to callers the gate does not read. I would look at `decide_admit`'s callers the same way once PR 9200 lands.

## Executed

- Built the frozen head in `/home/user/review-target`.
- The PR's rows, the renamed rows and the `solved` rows: 14/14. `solved` doctests green.
- Fast sets, `--profile ci -p geom-brep -p geom-core -p topo -p sweep -p editor-core`: default ε 15762/15762; `CAD_TOLERANCE_EPS=1e-12` 15762/15762 (one row slow, >180 s).
- Fitted-lane rows of geom-brep with `--ignore-default-filter` (filter on `edge_nurbs::`, `general_climb`, `pcurve_general`, `plane_nurbs`, `spline_pair`, `m7_8`, `pxn`, `fitted`): 133/133.
- Mutants, each over geom-brep's `ci` set in a separate target dir:
  - M1, the PR's `net-entry-unchecked`: 4 red, exactly the new rows.
  - M2, `entered` perturbs each pole by 1e-9: 23 red.
  - M3, `admit_net` lifts by `from_f64`: 1 red (`the_fit_enters_its_feet_and_its_net_as_computed_values`); run over geom-brep and geom-core.
  - M5, pair lane enters image A twice: fast set green, 5 slow rows red.
- Probes: the vacuous `admit_net` and the dual's compile error; the gate probe (all 74 gates); the rung differential at `Interval`; `work.py lint` ok; `from-computed-sites`, `certification-doors`, `certification-interiors` green at the head.

## Not executed

- The full slow set, the Sym golden and serial rows, and the nightly ε rows.
- A main-versus-head differential (no main build). Finding 3 is by inspection.
- clippy, and the hosted CI state.
- The first default-ε fast-set attempt was OOM-killed while a mutant built beside it; I re-ran it alone, and that run is the result above.
- I did not read the PR's comments (blinding).

## Rows pushed

None. `scalar/review-fitted-chart-r1` was not created; the probes were throwaway and are described above.

## Deviations

- **Mint's lift in `general_image_lane`, not `derive_general_image`** (disclosed). A narrowing, tied to the row's open half and `[ev]` PR 9208; the row file stays open with the dated section, which counts as scheduled.
- **No `.tsv` to edit** (disclosed). Correct: the gate reads source markers.
- **The brief's "mutant that perturbs the lifted net by one band"**: the PR took the brief's other option (unchecked). Acceptable; my M2 shows the perturbation is pinned by 23 existing rows.
- **Silent:** the `Sym` mint count and order (finding 3); the first-rung nodes moving with the rung read (claim 5); the displaced doc comment (finding 5).
- **Brief corrections:** claim 2's "no caller can get an `Admitted` net without the check" is true only of "a check"; claim 4's "only possible move" is too narrow.
