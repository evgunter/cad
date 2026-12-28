# Blind coding, PR 12071

Coding choices:
- protocol.md does not say style answers are findings, so A's S1 to S6 and B's Q1 to Q8 are not coded. It refers to `docs/DUAL-REVIEW-PROTOCOL.md` for the full coding rules, which was outside the permitted files.
- Only items in each review's Findings section are coded. B's finding 4 bundles separate defects at separate places and is split into three rows (4a, 4b, 4c). A numbers 6 findings, B numbers 6 (8 after the split).
- "Run" is the reviewer's own claim that the finding was run.

## Findings table

| id | finding | A | B | class | demonstrated by a run |
|---|---|---|---|---|---|
| F1 | The tracker row's whole-body argument misses a closed crossing, which has no ends. | MINOR (A1) | NOTE (B5) | both | neither |
| F2 | `present_chart`'s doc (`injective.rs:10848`) still says a cell is not presented where a facing line may stand; it now is when the line cuts nothing and is unshared. | MINOR (A2) | MINOR (B4b) | both | neither |
| F3 | On a spline chart, a valid two-arm pair that main certifies is split at every depth tried, a cost the row calls "not known". | NOTE (A3) | MINOR (B1) | both | A and B |
| F4 | The PR body's mutant table is stale: main's rule reds four rows, not three, and "`CutsNothing` never used" two, not one. | NOTE (A4) | NOTE (B6) | both | A and B |
| F5 | A collapsed side merged onto a line clip keeps the line's `behind`, so an unshared `CutsNothing` clip can become a zero side through a shared pole. | NOTE (A5) | — | A only | no |
| F6 | `end_of_chart`'s doc overstates for a cone, whose chart does not stop at the apex. | NOTE (A6) | — | A only | no |
| F7 | "It only narrows" is false: where `beyond` returns `None`, main refused the cell and the PR presents it. | — | MINOR (B2) | B only | B |
| F8 | `CutsNothing`'s "one of two ways" misses a reader, `Along::stops`, and `shared` and `zero_of` differ on what a shared vertex is. | — | MINOR (B3) | B only | B (existence; harmlessness by inspection) |
| F9 | `Clip::behind`'s field doc (`injective.rs:8067`) is false for a whole patch and for a collapsed side merged into an existing clip. | — | MINOR (B4a) | B only | no |
| F10 | `run_on` and `sides_are_the_faces` docs omit "only with the proof". | — | MINOR (B4c) | B only | no |

Near matches, not merged:
- F5 and F9 cite the same merge, but F5 is about the clip's behaviour and F9 about a field doc. B's uncoded Q4 is the closer partner to F5.
- F8's `shared` / `zero_of` mismatch also appears in A, only as style answer S1. If style answers were coded, F8 would be partly shared.

## Contradictions

1. **Does the PR ever present what main refused?** A: the PR "differs from main only by 686 cells turned `Local`", and "the new grant is a subset of main's". B: where `beyond` returns `None`, "main refused the cell. Now ... the cell is presented", hit 2 to 10 times per run.
2. **Cost on a cylinder.** A: "On the cylinder the PR certifies once the cell is about ±1e-5; main certifies at every size." B: "On a cylinder nothing is lost."
3. **Is a cone's apex an end of the chart?** A: "The chart does not stop at the apex"; what holds is `nappe()`. B: of the `end_of_chart` callers, "each is a true chart end", the cone case because "a cone face on both nappes returns `None`". Both treat the outcome as safe.
4. **Effect of the collapsed-side merge** (B's side is a style answer). A, unsure: an unshared `CutsNothing` clip "can become a zero side". B, likely: "It can only refuse."

Differing measurements, not denials (the set-ups may differ):
- `end_of_chart` given to a plain side: A 4 red rows, B 6.
- Main's rule in the oracle: A saw no wrong side from random draws alone; B saw 286 to 635 wrong-side readings per run, on a shape set that includes two-arm shapes and a torus.

## Ratings

| | A | B |
|---|---|---|
| Idiom | 4 | 4 |
| Tests | 4 | 4 |
| Honesty | 4 | 3 |
| Verdict | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |

## Counts

10 distinct findings; no MAJOR in either review.

| class | total | severities |
|---|---|---|
| both | 4 | MINOR in both: 1 (F2); NOTE in both: 1 (F4); A MINOR, B NOTE: 1 (F1); A NOTE, B MINOR: 1 (F3) |
| A only | 2 | 2 NOTE |
| B only | 4 | 4 MINOR |

| review | MAJOR | MINOR | NOTE | total | demonstrated by a run |
|---|---|---|---|---|---|
| A | 0 | 2 | 4 | 6 | 2 (F3, F4) |
| B, split | 0 | 6 | 2 | 8 | 4 (F3, F4, F7, F8) |
| B, as numbered | 0 | 4 | 2 | 6 | 4 |

Demonstrated findings raised by one review only: A 0, B 2 (F7, F8, both MINOR).
