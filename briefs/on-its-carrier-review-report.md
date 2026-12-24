ON ITS CARRIER REVIEW
PR evgunter/cad#10569 at 6b52cba86b2.

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. I found no part read clear within the band of its face, and no `off` below the true distance. The fixes are one test gap (MINOR 1) and stale docs (MINOR 3). MINOR 2, the cost of a failed ask, is yours to weigh.

Probes and run-time mutants are on `embed/a-piece-on-its-own-carrier-is-read-in-closed-form-review-85c8a9f7`.

## Claims

**1. `off` bounds the distance: HELD.**
- Probe: random near-carriers, moved by a shift, a tilt, a radius change or all three, 0 to 9 of the asked band. Each was asked of `edge_operand` at `Interval`; every `Within` was judged at 170 bits, at 49 places of its span, against `distance_within`.
- About 4,700 `Within` answers: **none over**. The worst ratio of distance to bound was 0.9975 (cylinder/circle and lemon/circle).
- Pairs: line, circle, ellipse and rational quadratic against plane, cylinder, cone; circle and spline against sphere, ring torus (thin, fat, Villarceau), apple, lemon. Sizes 20 microns to 100 m, up to 100 m off the origin, radii down to a few of the asked band, cones down to about a third of it from the apex. Spindles are thin: about 135 answers.
- Not probed: spiric and periodic spline edges, many-span splines, and a spline carrier (`read` refuses it, so no `off`).
- What each form promises, by reading:
  - line/plane: height at both ends, affine between, so a distance over the span.
  - conic/plane: the height's extremes over the whole turn, a distance.
  - circle/sphere, conic/cylinder: the residual `(q²-r²)/2r` over the whole turn, second harmonic and noise charged. Inside, it is less than the distance; `of_residual`'s `m·r/(r-m)` covers that (`r-sqrt(r²-2rm) <= m·r/(r-m)` for `m <= r/2`; past that it returns `2m >= r`).
  - conic/cone: the form over its floor, so the double cone's residual, which is the distance.
  - coaxial circle/torus: the residual with its spread, at the tube radius.
  - meridian: a sum of three deviations, a distance. It bounds only where the centre is at least R/2 off the axis; nearer, the centre term alone is at least R/2, so it cannot read zero at a band this small.
  - everything else (Villarceau, spindles, splines, spirics): limb 2's enclosure over the whole span, in metres. The five sampled points answer *off* only, never *within*.

**2. The band may be tiny: HELD.** The bands asked ran from about 4e-16 of the operands' scale to 1e-9, both ends scaled together. No false `Within`. Near rounding the reader stops answering.

**3. `off` is used for no more than the distance: HELD, by reading, with claim 4's probe.**
- The flag is right for each set: true for the stretch itself, false for a plane projection and for the box of feet, whose points are not the part's.
- `off` is read of the whole part, so it holds for a sub-piece and for the middle point.
- `one_side_at_the_band` does not depend on length except on a cone, where it takes the whole piece's height off the apex plane.
- Spindles have no reach there, so are not read. Thin tori (from 3 bands), cylinders (from 8 bands) and the other nappe were in claim 4's probe.

**4. No wrong clear: HELD on what I ran.** 1,152 parts in the runs whose tables I kept: 676 clear, 103 refused, 373 handed on. **0 wrong clears, 0 wrong refusals** against a sampled and refined distance. Parts on and off the carrier; across, touching, inside and just past the trim; up to a whole turn; at rest and turned about 90 m out; eps 1e-9 and, for one seed, 1e-12; 238 of them splines.
- One caveat: which side of its loop a cylinder face lies on was calibrated by asking `by_feet` a point.

**5. Nothing main clears is lost: HELD on a small sample.** With the ask switched off as main: 0 lost, 11 gained, over about 275 parts in the three runs kept. I did not rerun the PR's own tables.

**6. It costs nothing where it does not serve: MOSTLY HELD, see MINOR 2.** A failed ask averaged about 2 to 12 ms by run. I did not time trims of many stops, nor the everyday bodies.

**7. The rows can go red: FALSIFIED for `off` itself, see MINOR 1.**

**8. Docs: three stale places, MINOR 3.** Lint passes. The 533 asks, and the PR's timing tables, I did not remeasure.

**9. Would I have built it so?** Yes: asking the certificate's reader beats a new table of kinds. Asking again is reasonable, since a part carries no certificate here and the band may be closer than the certificate's. `Near::off` I would not have added in this form (Style 1).

## MAJOR
None.

## MINOR

**1. No row holds `off`'s value, its flag, or the band it is asked at.** DEMONSTRATED; test gap; sure. Each mutant ran over all 229 `clearance::` rows, and over `cell_region`'s with the feet rows:

| mutant | rows red |
|---|---|
| half of `off` | none |
| `off` = 0 | none |
| `off` = the band asked, not `distance_within` of it | none |
| `off` applied to all three sets (flag ignored) | none |
| asked at eps always, never closer | none |

Three more ran over the feet and `cell_region` rows only. No ask at all, and asking at the second piece, turn `a_part_on_the_carrier_clears_in_one_piece` red. Asking at 100 eps reddens only a budget row (`a_part_of_too_many_pieces...`).
- My brute force also gave no wrong clear under half, zero and the ignored flag (200 parts in the run that finished; a second timed out with none printed). So these look hard to turn into a wrong answer: the middle foot's own distance (`holding`) still floors the reach. But this is the bound the PR says a clear rests on. A row on `on_the_carrier`'s return value would hold it.

**2. A failed ask is outside `FEET_BUDGET` and can take seconds.** DEMONSTRATED; code (cost); sure of the reader, likely rare in use.
- `edge_operand` alone, on a circle about 0.9 to 1.4 of the asked band off a torus, took up to 4.9 s to answer nothing (torus size 2e-2, eps 1e-9). At eps 1e-12, up to 4.0 s, and 2.9 s once on a plane. Over 0.1 s: 16 of 917 asks and 25 of 915. Timed with four processes running.
- Through `by_feet`, on 177 arcs 0.6 to 1.4 eps off a torus: worst +0.6 s (6.0 to 6.6 s), next +0.1 s. In total the head is far faster: 75 s down to 11.6 s.
- `part_distance.rs:572`: nothing is charged to `spent`, and the PR body does not mention it.

**3. Stale docs.** Doc; sure.
- `cell_region.rs:1026`: `Near` says `near_is_free` checks both halves of the premise, the first by `piece_farthest_from_carrier`. With `off` given it takes the caller's word.
- `part_distance.rs:523-528`, "What it costs": credits one piece to a circle that follows carrier and trim (`forms_along`), and does not mention the new ask or that any part on the carrier now mostly takes one.
- `cell_region.rs:845`: "no answer rests on a reading in band". A clear can now rest on this unlogged `Within`. True only if "in band" means the gap; it should say so.

## NOTE
- `within_band.rs`, comment in `stages`: "the closed forms read a plane, a torus or a sphere only". They also read cylinders and cones. Predates this PR; harmless, since a cone's bound is of the double cone and `cuts_in_one_piece` holds the nappe. Sure.
- `pose.rs:2170`: the cone's floor is called one "on `|res|/|F|`"; the code uses it as one on `|F|/|res|`. Predates this PR. Sure.

## Style
Exercised: Q1, Q2, Q3, Q4, Q6, Q7. Q5 and Q8 only over the touched functions.

1. **(matters most) `Near::off` is an option with one production caller, which always fills it.** `cell_region.rs:1035`, `:1146`; `part_distance.rs:882`. `feet_of` sets `within = far.max(holding)` and `off = far`, so `off <= within` is always true there; only tests reach the fallback. The premise check is decorative in the one place it guards. Q7, sure.
2. **"Read within, then metres" is spelled twice**: `EdgeErrors::of` (`cell_region.rs:807-809`) and `on_the_carrier` (`part_distance.rs:657`), each calling `reads_within` then `distance_within`, with the same zero passed to both by hand. Nothing stops the two zeros drifting. Q1, sure.
3. **`(trim_low, off)` travels as an unnamed `(f64, Option<f64>)`** through `read_piece`, `will_fit` and `feet_of`: two lengths told apart by position. Q7, likely.
4. **`read == 1` stands for "the whole part"** (`part_distance.rs:571`), a loop counter as a state flag; asking before the loop would say it. Q7, unsure.
5. **The match merging `far` and `off`** (`part_distance.rs:869-871`) has an arm for `far` missing and `off` held, which no row reaches as far as I can tell. Q3, unsure.

## Spec deviations
- Reported: parts a band or two off the carrier are cut as before. I found no follow-up row in the diff for them.
- Not reported: the unbudgeted cost of a failed ask (MINOR 2).

## Rubric
- Idiom and structure: 4. Reuses the certificate's reader; loses one for `Near::off`.
- Test quality: 3. One good row for the speed-up, none for the bound.
- Doc and comment honesty: 4. Reasons are stated and mostly true; three places lag.

## Executed, against only read
- **Executed**: both probes, eight mutants, the cost probe, all `clearance::` rows unmutated (229 pass), `work.py lint`.
- **Only read**: the closed forms' derivations, claim 3's connectedness argument, the PR's tables and its everyday-body timings.
- Wall clock: about an hour, estimated and not logged, much of it builds.
