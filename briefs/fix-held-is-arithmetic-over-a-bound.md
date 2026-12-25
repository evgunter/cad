# Fix pass: PR 10934, `Held<T>` is arithmetic over a bound

The review: `briefs/reports/review-pr-10934.md`, APPROVE-WITH-FIXES at `d96dcd13ae3`; its rows on `scalar/review-held` (`da19145220`). The branch is yours again: merge your `-fixes` branch and the review's two rows into it. Merge main once PR 10933 is on it.

## Finding 1 (MAJOR): the arm has two ends

Decided already, and you are building it: `ArmEnds`, `levered_between`, `arm_of`'s two ends, the coset's two verdicts, the least arm for `IllConditioned`. When main has PR 10933, the product is a variant of its `TwoEnds`, and `less_between` is its door.

- The review's row comes in without its `#[ignore]`, and both tracker rows close here (`work/onehome/a-charts-pole-verdict-…`, `work/onehome/a-cosets-angle-verdict-…`).
- The end-to-end row that the review did not build: the thin plate of the first tracker row, over its slide.
- **Finding 5 falls out of the same rule.** A session box is one number, so its two ends are equal and no split of a box moves them: a refusal levered at it is final where the reading's is. Say so where finality is decided, with a row.
- `past_rounding_reach` (`mate/value.rs`) reads `IllConditioned` as definite per orientation. With the least arm that is true. Check it, and say so in its doc.

## Finding 3: the sites that carry the mark

The type's rows cannot see a site that enters a bound as a reading. A row at each of `crossing_arm` and `face_turn` (`edge_wedge.rs`), in the shape of the review's row for the charge, each red with the mark dropped at its site.

## The rest

- **2.** The link at `dihedral.rs:1296`. Then the whole doc gate, since the review's run stopped there.
- **4.** `HoldsNoScalar`'s doc says that an `f64` is not one but for a `Band`. Say what the trait asks now, so that `ArmBound` is covered by a rule and not by a second exception; if it is not one, take the impl out.
- **6.** `ChargeLever::Read` is given `1/curvature_hi_over`, a bound formed in `T`. If it can go in as the bound it is, do that; if not, its doc says so and the site joins the table on `a-margin-less-a-bound-answers-the-side-the-bound-does-not-show`. The same for `implicit_turn`.
- **7.** `docs/predicate-dimension-audit.md`, F22: `levered_at`, or the door that it becomes.
- **8.** Infinity is the true lever of a chord of zero. Say it in the field's doc.
- **9.** `Held::ends` stays, since PR 10923 reads through it; its `Sym` branch gets a row.
- **`swept_along`'s comment** says that the proof holds "whatever the reach's own form". You have measured it: 37 components in 13 rows, the same 33 proved. Say that in the body, and in the comment only what the code relies on.
- **`filleted_box_verified_and_anchor_on_path`** differed between the trees with the seed pinned. Run it twice on one tree: if it differs there too, it is its own randomness, and that is the answer.
- **Body:** `WedgeChartRead::Span`, `CutOnRay` and `HeldPierceCurved` were compared at `f64` alone. Say so, or run them over a box.

## Style

- **Take S3** (a distance is no `Charge`: name the shared body for what it does), **S4** (`folded(..).below()`), **S5** (a door at concrete `f64` that drops the mark must say so in its name: `held` is the reading's door, so call it that), **S6**.
- **Not S1.** The name is poor to search for, but PR 10923 is built on it, and the module says what it is. Where a file has a `Held` of its own (`vtxfac.rs`), write `geom_core::Held` in full.
- **Not S2.** PR 10923 has four bodies generic over `Arithmetic`.

## Checks

`geom-core`, `geom-brep`, `topo` and `editor-core` fast; the mate and chart rows of `editor-core`, slow ones included; `sweep`'s skin rows; the four slow `geom-brep` rows that PR 10933 moved, against that PR's answer; every gate; clippy; the doc gate. Then the body, with what the fix pass changed.
