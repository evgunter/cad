# Review of PR 10934 at d96dcd13ae (merge base 5a3b804284): full report

**Verdict: APPROVE-WITH-FIXES.** One MAJOR: fix it, or record that it is accepted. Two MINORs.

Rows are on `origin/scalar/review-held`, tip `da19145220`, two commits from the frozen head:
- `bfa7d4e214`: `rigid_motion.rs`, `a_pole_over_a_box_is_not_passed_at_the_longest_members_arm`. Red at the head, so it is `#[ignore]`d under the open row's name.
- `da19145220`: topo `bound_side.rs`, `a_charge_in_band_is_final_only_where_its_lever_is_read`. Green at the head in my working tree. The committed copy has the same text and passes rustfmt, but I did not compile it again on its own.

## Findings

**1. MAJOR, DEMONSTRATED, sure. The least turn's pole over a box now passes where main is undecided and a member is opposed.**
- Where: `crates/geom-core/src/linalg/rigid_motion.rs`, `least_turn_minted` (about 2596-2655), reached through `Chart::charted`.
- The pole's verdict is levered at the box's longest arm. That arm is now a bound the read door takes at its number, so at `Sym<Interval>` it decides.
- Probe at ε 1e-9:
  - base: `Err(Undecided)`, margin enclosure [4.5e-14, 0.010], band 1e-9/1e-8
  - head: `Ok(())`
  - the short-armed member at f64: `Opposed`
- `geom-core/README.md`'s lever rule says a verdict claiming a definite sign reads the extent from below. This one reads it from above.
- The defect predates the PR as the open P1 row `work/onehome/a-charts-pole-verdict-over-a-slide-box-is-levered-at-the-boxs-longest-arm.md`. The PR widens it to `Sym<Interval>` and does not name it. It also rules out that row's second remedy, an arm in `T`.
- Fix: take the definite sign at an arm no longer than any member's. Otherwise name the row in the PR, update its remedies, and record the widening as accepted.
- I did not build an end-to-end document that reaches it.

**2. MINOR, DEMONSTRATED, sure. The doc pass is red.** `crates/geom-brep/src/dihedral.rs:1296`, ``[`Held`](geom_core::Held)``: `error: redundant explicit link target`. Command: `cargo doc --no-deps --document-private-items --all-features -p geom-core -p geom-brep -p topo`, with `-D warnings -A rustdoc::private_intra_doc_links`. Fix: ``[`Held`]``. geom-core is clean. The run stopped at geom-brep, so topo's result is not settled.

**3. MINOR, DEMONSTRATED, sure. Finality is unpinned at the sites that carry the mark.** Each mutant drops the bound mark at one site:

| Mutant | Result |
|---|---|
| `edge_wedge.rs` `crossing_arm` (~1019) enters as a reading | green, 147 edge_wedge/dihedral/curvature_arm lib tests |
| `edge_wedge.rs` `face_turn` (~358) enters as a reading | green, same 147 |
| `bound_side.rs` `ChargeLever::held` enters as a reading | 84 existing tests green; only my new row goes red |

The type's own rows are good, but nothing I ran shows the two `edge_wedge` sites use the type correctly. Each wants a row like the one I pushed for the charge.

**4. NOTE, BY-INSPECTION, sure. A stale premise.** `ArmBound(f64)` in topo's `bound_side.rs` implements `HoldsNoScalar`. That trait's doc (`scalar_map.rs` ~436) says an `f64` is not one and that "The one exception is a `Band`". Amend the doc, or do not implement the trait.

**5. NOTE, BY-INSPECTION, likely. `least_turn` levered at a session box can no longer refuse finally over an enclosure.** The box is a constant, but it goes through a `Scale` allowance, for which `no_smaller_bound_decides` is always false. The session-box callers I read (`mate/turn.rs`, `sweep/src/skin.rs` ~2751) are at f64, where nothing is final anyway. No effect today.

**6. NOTE, BY-INSPECTION, likely. `ChargeLever::Read` is not always a reading.** Its doc says "Read at `T` off an analytic carrier", but `charged_side` (`sectors.rs` ~2087) passes `1/curvature_hi_over`, a bound formed in `T`, or `CREASE_LEVER`. `implicit_turn` is likewise a bound entered as a reading. Finality is the same as main's, so this is a doc fix or a row, not a regression.

**7. NOTE, BY-INSPECTION, sure.** `docs/predicate-dimension-audit.md` F22 (~1495) still says `Margin::levered`; it is now `levered_at`.

**8. NOTE, BY-INSPECTION, unsure.** `IllConditioned.lever` over an enclosure whose chord middle is 0 may now report infinity where it reported NaN. It affects the report only.

**9. NOTE, BY-INSPECTION, sure.** `Held::ends` has no production caller, and no row covers its `Sym` read-door branch.

## Claims

1. **No `T` comes out of a `Held`: held.** All 11 `compile_fail` rows and their 2 compiling twins pass. The way left is `ends()` into a marked `from_f64`/`from_computed`, which the gates police.
2. **f64 unchanged but for the two named: held on what I compared; not settled for `swept_along`.** I logged name, sign, margin digits and finality of every decision, head against base.
   - geom-core, geom-brep, profile: 740 tests compared, 720 identical. The 20 that differed are randomly seeded. With `CAD_FUZZ_SEED` pinned, 26 of 27 rerun tests match. The last, `profile path_property::filleted_box_verified_and_anchor_on_path`, still differs. I take that to be its own proptest randomness, but did not check. 16 tests were left out at my log cap.
   - topo (sector, vtxfac, bound_side, link, pierce, spline): 431 of 431 identical, 10 left out at the cap.
   - Thin coverage: `WedgeChartRead::Span`, `CutOnRay` and `HeldPierceCurved` (2 decisions) ran only at f64.
3. **Dual tangents: held, by inspection.** Every value I traced that loses its tangent goes into a decision, not into a result.
4. **Every bound is on the safe side: FALSIFIED at the pole** (finding 1). It holds, by inspection, at the seam arm, the crossing arm and the charge lever (lower bounds) and at the turn (a subtracted upper bound).
5. **The mark is never lost, and all-reading refusals stay final: held for the type.** Mutants "mark needs both operands" and "no reopening" both go red in `a_refusal_is_final_only_where_no_bound_went_in`. Exceptions are finding 5, and the site gaps in finding 3.
6. **The rounding reach is a constant: held,** by inspection at the callers I read.
7. **The one-sided table: held for what it lists, with one addition.** `cut_ray` and the pole use the same formula on base and head, and `cut_ray`'s row is right. I found no tenth site that goes on with an unshown side. Worth a mention: `past_rounding_reach` (`mate/value.rs`) reads `IllConditioned` per orientation as definite and names a refusal from it.
8. **`Lever<f64>`: held, by inspection.** I found no caller losing a proof or a tangent. A session-box literal is now an unknown to the identity test, but only f64 callers use it.
9. **The rows catch the obvious mistakes: held at the type, falsified at the sites.** Forgetting the mark and rounding down (red in `a_dual_enters_at_its_value`) are caught at the type. Forgetting it at the three sites in finding 3 was not.

**`swept_along` (`coincide/replay.rs` ~789), my view, not run.** The reach is on the correct side for the Zero it acts on, and a component whose form is zero stays zero under a product with an unknown. The risk is the one the old comment recorded: the extra unknown may stop a product from discharging within the budget. If the author's measurement loses any proof, put the power of two back as a constant. The new comment says the proof holds "whatever the reach's own form"; that should wait for the measurement.

## Style

None of these blocks merge. Questions exercised: Q1-Q8.

- **S1, sure.** `Held` is already the name of 40-odd types in the tree. `topo/src/held.rs` is one, and `vtxfac.rs` uses it (3826-3890) in the crate that now imports this one. A name saying "a value a bound went into" would search better.
- **S2, likely.** `Arithmetic` has one generic user outside tests, `Lever::{length,max,min}`. `sagitta_charge` and `all_cross` call it only as `geom_core::Arithmetic::min(..)` on a concrete `Held`. "One body serves a formula" is so far unused; inherent `min`/`max` would read better there.
- **S3, likely.** `link.rs` `settle_reported` wraps a `Distance` as a `Charge` to share a body, so the type's name is false there.
- **S4, likely.** `ReachBounds::below_with([_; 2])` is a near copy of `folded(..).below()` with a fixed arity.
- **S5, likely.** `Lever<f64>::held()` compiles on a bound lever at concrete `f64` and drops the mark, where `held_bound` is meant. The names do not warn of it.
- **S6, unsure.** The link ``[`Margin::<_, geom_core::HeldTerms>::hull_bound`]`` in `contact.rs` (`factor_length`) is hard to read. rustdoc did not reject it.
- **Good:** the docs of `Held`, `Margin` and `Allowance` say when each is the door to use.

## Executed

- The decision comparison: geom-core/geom-brep/profile (884 tests at the head, 879 at base, all pass) and the topo modules above.
- Six mutants (claims 5 and 9, finding 3), the pole probe on both sides, the doctests and the doc pass.
- topo's fence `link::tests::the_link_decides_only_through_its_doors`: passes. The PR said it had not been rerun.
- Gates `from-f64-allowlist`, `hull-bound-allowlist`, `raw-sign-within`: OK. `lever-doors`: OK, but run without a base, so no count was compared.
- topo `offer_rows::every_withdrawn_tolerance_stays_withdrawn`: **fails** at the head. The same failure is already filed on main (`work/green/main-red-a-withdrawn-transverse-frame-offer-now-passes.md`). I did not run it on base.

## Not executed

- editor-core (so none of `swept_along`'s proofs), sweep, the demos, and the slow set as a whole.
- Any ε but the default 1e-9. A 1e-6 pole run I attempted used the wrong variable, so it also ran at 1e-9.
- clippy, the full doc gate, an operand-swap mutant, and full unfiltered suites.

## Deviations

- `swept_along` left open: **disclosed**, acceptable once the measurement is in. It should land before merge.
- One-sided verdicts left to their own row: **disclosed**, acceptable.
- Doc gate not run: **disclosed**, and it is red (finding 2).
- The pole's new pass at `Sym<Interval>`, and the P1 row it touches: **silent**, not acceptable as is (finding 1).
