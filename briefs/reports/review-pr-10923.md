# Review: PR 10923, `scalar/check-4s-envelope-is-a-bound`, frozen head `7c28d94db99`

**Verdict: APPROVE-WITH-FIXES.** The stored number is a sound bound: I found no consumer that a stored end makes false. Two things need fixing before merge. Check 4 still answers a definite `ResidualExceeded` from a bound alone (1). Three slow rows are red on the merged head, broken by the bound lane (2).

Rows: branch `scalar/review-envelope-bound` at `347f06b7ee0`, one commit on the frozen head, `by_turn_rows.rs` only. Two of the five rows are red on purpose (findings 1 and 3).

## Findings

**1. MAJOR, DEMONSTRATED, sure. Claim 5 is false: the envelope's own divisors refuse as a definite miss.**
`projected.rs`, `projected_envelope`: the closure `reach` (~4845) decides `r − incidence − d` through `require_positive_as`, then `Positivity::positive_held`, then `Margin::held`, on both sides. That floor is a lower bound, since an upper bound on the incidence is subtracted. Below zero it shows nothing, but it is read as `ResidualExceeded { EnvelopeTerm(Fidelity) }`.
- Red row: `a_pair_over_a_box_wider_than_its_chart_is_never_refused_as_a_miss`. The unit's own fixture (`Moved::Together`, unit cylinder) is one shape translated, and the row checks that it certifies at both ends and the middle of each box. Quarter and bulge are `Escalated` up to a box of 0.5 and `ResidualExceeded` at every width tried from 0.6 to 4.
- The threshold is about half the radius, so a small feature should meet it at a small box (by inspection, not run).
- Same class, by inspection: `apex_reading`'s `ApexFloor` (~4171, also `ResidualExceeded`); `net_incidence_past`'s `Lever` (~4313, `SectorRefused`); the torus's `core`.
- Not a regression: the unit's own table has the base answering `ResidualExceeded` from 1e-2. But it is the fault that `an-upper-bound-past-the-band-is-told-as-a-definite-refusal` (P1) names. The PR body says "An envelope passes or is open", and DL5.2's *Not yet* list does not name this gap.
- The bound lane moved the sibling `positive_bound` to `at_least`. `positive_held`, which this unit added, stayed two-sided through the merge.

**2. MAJOR for the merged head, DEMONSTRATED, sure. Three slow rows are red. Owner: the bound lane.**
- `pcurve_cache::closed_seam_rows::a_lifted_copy_on_a_closed_wall_is_refused`
- `pcurve_cache::closed_seam_rows::a_fit_off_its_placed_copy_is_refused_and_not_moved`
- `pair_section::spline_implicit::rest_rows::a_general_row_whose_image_leaves_the_knot_rectangle_is_not_certified`

I ran each on three builds: green at `38d2e339dbf`, red at `6b385b3831c`, red at `7c28d94db99`. Each expects a definite refusal and now gets `Escalated` / `FittedEscalated`. All three are in the slow set, in files this PR does not edit, so neither the fast sets nor "slow rows of the files edited" runs them. The nightly would.
A question for that lane: in the two `closed_seam` rows the refused number is `off`, a placement gap read at `T` with no bound in it (0.08 and 1.12 against 1e-9). Is "open" the right answer there, or did a true miss lose its verdict?

**3. MINOR, DEMONSTRATED at the margin, sure; reach in a real body unsure. A zero by identity is stored as the band's whole zero, which leaves a reader nothing to add.**
`PcurveVerdict::certificate` stores `1e-9` for an identity zero whose enclosure is wider than the band. `one_record.rs` (`SplineCells::run`, the row arm, ~718) now decides `Margin::of(gap + more).less(-limb)` at that same band.
- Red row: `an_envelope_zero_by_identity_leaves_its_reader_the_band`. With the gap also zero by identity, the sum reads `[1e-9, 1.0000000000000017e-9]` and is undecided over a box of 1e-3.
- The base folded `sampled.max(between)` at `T`. In a probe of that form, the same numbers read `Zero`.
- This is the direction the implementer's brief calls a stop (certified, now refused). The PR compared check 4's verdicts at `Sym`, not its consumers'. I did not find or build a body that reaches it.
- The verdict knows more than the record keeps: the decided margin is marked proven, so the true end is 0.

**4. MINOR, DEMONSTRATED, sure. Two guarantees of `certificate` had no pinning row.**
- Storing the **lower** end turned red only 2 of the 551 rows I ran, both `a_line_near_a_ruling_*`, which are `f64`/`Interval` sampling rows. The unit's own row stays green.
- Dropping the cap at the band's zero turned **none** red. That is also the "ignore the band" mutant.
- `a_record_holds_the_upper_end_and_no_more_than_its_bands_zero` (8 ms, green) turns red on both.

**5. MINOR, BY-INSPECTION, sure. The band is passed twice.** `PcurveVerdict` does not hold the band it passed at, and `certificate(band)` takes it again. A smaller band there would store an end below the bound, silently. All six production calls pass the checks' own band, so nothing is wrong today. The doc's "which passed at `band`" is held by convention, and so is `closed`'s "which check 4 has passed".

**6. MINOR, DEMONSTRATED timing, likely. The new row may fail the gate's fast-set check.** `a_record_holds_the_end_its_check_decided_on` takes 2.1 s alone on my debug build and is not in `.config/nextest.toml`'s slow set; the bar for an added row is 0.25 s. The bound lane's `a_pair_translated_over_a_box_...`, which this unit edits, takes 3.6 s. Three of my rows take 1.0 to 2.6 s and need the same entry if kept.

**7. NOTE, BY-INSPECTION, sure. "The end that was decided" is not exact.** `sym::read::read_in` may settle a `Zero` on the normal form's enclosure. `Held::ends` (`read::bracket`) reads the first-order one only. The record then holds `min(first-order end, zero)`: sound, but not the end that decided. The field's doc and `certificate`'s say otherwise.

**8. NOTE, sure. `spiric_rim.rs` lost part of what it asked.** The old row asked that the bracket reach down to zero. The new one asks for an end in `0..=1e-13`, so an image certainly off by 1e-14 passes now.

## Claims

1. **Held, on the merged head.** I ran 600 random nets (cylinder, sphere, cone, torus; band zeros 1e-8 to 1e-1) through `certify_projected` on base and head. 115 stored ends at `f64` and 115 at `Interval` are identical to the bit, and all are hull-bounded. Every refusal is of the same kind. `topo` and `sweep` not re-run.
2. **Held.** `Zero` bounds the envelope by the band's zero at every member, and the read door's end encloses it, so the lesser of the two is a bound. Consumers read: `quad_lane` (4), `measured_allowance`, `one_record`, `certify` (2), `edge_nurbs`, `ssi/pair`, `trim_error`; none is made false. `boxes` reads it in a test only. The cost is finding 3: too large, not too small.
3. **Held today, by convention** (5). A record from a verdict that did not pass: no production path. Correction to the brief: at check 4 a number with no bound in it is never final either, because `Margin::upper_bound` drops `HeldTerms`. Finality survives only at the levers and floors of finding 1. A bound times zero is zero by identity and passes (by inspection).
4. **Held.** Green rows: `a_records_end_holds_at_every_member_of_its_box` (9 members, 401 samples each, boxes to 1e-1 along the axis and 1e-4 across) and `a_pair_off_by_twice_the_band_refuses_over_every_box` (0 to 1e-1).
5. **Falsified** (1). No lane goes round `envelope_verdict` for the total. `closed_bound::verdict` decides under its own name, and its definite answer is a located miss, which is right.
6. **Held.** `Held::bound` never yields a `T` (its compile-fail docs), and `certificate` needs `CertifiedEnclosure`, which no dual has.
7. **Held.** It is a bound, not a place or data. `RowAllowance::measured` is on `T: Certifies`, which is sealed. P3 is right: at `Sym` the number is an unknown and proves nothing.
8. **Held**, with note 8. The cone row still fails on a wide enclosure. No third row newly passes emptily. Rows asserting `envelope <= band.zero()` cannot fail once certified, but at `f64` and `Interval` the verdict already implied that.
9. **Partly held.** Red rows out of 551, before mine:

| Mutant | Red |
|---|---|
| store the plain bracket's end | 1 (the unit's row) |
| store the lower end | 2 |
| no cap / ignore the band | **0** |
| bound enters by `from_computed` | 1 (the unit's row) |
| a bound does not mark `Held` (finality) | **0** |
| drop `incidence` from the total | 27 |
| drop the apex parts' bound | 2 |
| read `ρ`'s upper end as its floor | 7 |
| drop `incidence` from the cylinder's or sphere's Lipschitz floor | **0** |
| drop `incidence` from the cone's drift or the torus's core | **0** |
| drop the apex pole term | **0** |

The last three lines are second-order terms that this unit moved and did not write. I did not check whether they were pinned on the base.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. The first two matter most.

- **`positive_held` beside `positive_bound`** (`projected.rs` ~3332-3365). Sure. Two siblings on one type, whose docs say "the same rule"; since the merge one is one-sided and the other two-sided. A reader choosing between them is told nothing of that. It is where finding 1 lives.
- **Which way in, at each lane.** Likely. In `projected_envelope` the comment "From here a term is a net's … or a closed form's" is good, but it comes after three arms that wrap by hand. `run_iso_checks`, `run_iso_arc_checks`, the focal and the spiric lanes shadow `envelope` with `Held::read(envelope)` and no word on why no bound is in it. The audit row calls the seam class a hull, so a reader will ask. `Held::read` on a number that did hold a bound would mark it final-capable, and nothing would catch it: the `unmarked` mutant is green.
- **`over_at(f, rho, axial, zero, positive)`** (~3607). Sure. The caller hands in the scalar's zero because `Arithmetic` has no constant, so calls read `over_at(1e-3, 0.5, 0.0, 0.0, ask)`. `mutant::scalar(a, b, two)` does the same. Two spellings of one gap in the trait.
- **`use geom_core::Arithmetic as _` inside five function bodies.** Likely. It suggests that the trait's names clash with `Real`'s at file level. The next lane's author will meet that with no note.
- **`harmonic_sup_scalar` and `harmonic_sup_held`.** Likely. One body and two doors, differing only in how the test mutant gets its `two`.
- **`let decided = band.zero()`** (`certificate`). Sure. The name says it is what was decided; it is the cap.
- **`PcurveVerdict`** is also the name of a thing made before and without a verdict (`closed` takes any `Held`). Unsure.
- **The unit row's table** gives the "together" case only to a box of 1e-1, just short of where the answer turns definite again. Likely.

## Executed

- Built `geom-brep`'s lib tests at `7c28d94db99`, `6b385b3831c` and `38d2e339dbf`.
- 551 `geom-brep` lib rows (`pcurve_cache` and neighbours, each under about 4 s) for each of 16 mutants. The mutants were compiled in once behind an environment switch, never committed. One timeout under load is not counted.
- 78 slow rows of the same area on the unmodified head: the 3 reds of finding 2, and 4 that hit my 60 s limit and are **not settled** (`a_leaning_rims_answer_does_not_turn` and three of `speed_net_search`).
- The bit comparison of claim 1, a wide-box probe, and the five rows.

**Not executed**: `topo`, `sweep`, `editor-core`, any demo or drive; `geom-brep`'s integration tests, so claim 8 is by reading; other ε; gates and clippy on my branch. No end-to-end body was run, so finding 3's reach is open.

## Deviations

- `projected_envelope` not bounded `T: Certifies`: disclosed, and right (claim 6).
- The new `from_computed` mark: disclosed and scheduled (P3).
- `one_record` compares the envelope apart from the sampled residual: disclosed as matching the edge arm, but its cost at `Sym` is not. Owes finding 3's fix or a row.
- Silent: the floors of finding 1, and the reds of finding 2. The PR names `free-identity-allowlist` as the bound lane's only red.

## Correction (the reviewer, 02:15Z 2026-12-25)

No change to the verdict or the findings. Five of the 16 mutants ran on the 513 quicker rows only, not on all 551: drop `incidence` from the total (27 red), drop the apex parts' bound (2), read ρ's upper end as its floor (7), and two variants not in the table. The mutants that finding 4 and the zero lines of the table rest on all ran on 551.
