# Re-read of PR 11169's fix pass, 1fbc68b90..4ebf452d9

**Verdict: APPROVE-WITH-FIXES.** The code holds everywhere I tried it. The fixes are two test gaps and text, none in the mechanism. It is conditional on your count over the suites, since M2 stands as a stated loss.

Probes: `review/tied-feet-2` at 5da4116d (the fix pass merged under them), `rows/review_fix_pass.rs`.

## What you asked

**1. `nearer`'s bounds: hold.** DEMONSTRATED, sure. 300,000 random folds, box against a member: 2 to 6 feet a level, folds inside folds to depth 2, each foot read by every member or by some at random. Gaps lie on a 1e-10 grid so ties are common, up to 1.3e-9 wide, with reaches of 0 to 1.5e-10 or none. `least`, `most` and the place are wrong in none. The probe can fail: four mutants of the fold turn it red, with thousands of wrong bounds each.

**2. `not_passed_by` and `settle`: hold.** DEMONSTRATED, sure.
- `not_passed_by`, 200,000 draws: 24,278 None, 35,502 Every, 140,220 Some. No member reads what the box dropped, and none skips what the box says every member reads.
- `settle` from a drawn seed gap, 18,000 members: none keeps a place outside the box's foot or its reach. In 1,087 of them the member keeps the seed while the box keeps the admitted foot, and the reach covers it.

**3. No number, or infinite: nothing is dropped.** DEMONSTRATED, sure. A gap that is NaN or infinite, and a near and a far gap with a reach that bounds nothing, in nine fold shapes (some read by some members), at `Interval` and `Sym<Interval>`. `not_passed_by` answers Some for each.

**4. `return_steps`' argument: holds, but for one case it does not state.** BY-INSPECTION, likely. Runs are maximal stretches of uncleared pieces, so a candidate within the zero along the carrier is in the same run. The exception is a clamped loop's seam: the shorter way crosses it, and the runs at the two ends of the domain are two runs. A foot of the run's own is held to the run, so I see no wrong answer; one clause would close the text.

**5. The hunts: clean.** DEMONSTRATED, sure.
- My first hunt, cuts beside the point, 4,000 folds: 0 of 2,827 own-On boxes outside (6 of 2,752 before the fix).
- A new one with a width along the curve too, 3,000 boxes a line and 9 members each, checked by the PR's `holds`:

| | band zero | own-On on main | own-On here | a member outside, here |
|---|---|---|---|---|
| pieces folded | 1e-9 | 1,563 | 590 | 0 |
| pieces folded | 1e-6 | 1,568 | 594 | 0 |
| one hold, its ends about the zero off | 1e-9 | 2,540 | 1,791 | 0 |
| one hold | 1e-6 | 2,539 | 1,794 | 0 |

I set the band directly for these; the suite itself I ran only at the default ε. I did not split the lost boxes into right and wrong ones. In the folds, about 2,120 of 3,000 boxes have `own: None`: a piece whose cut lies within the box leaves its search open. So M2's row reaches further than joins, to any point about a cut.

**Mutants of the new form**, ten, over the 78 `on_carrier` and `one_foot` rows. Seven go red. Three stay green:
- `settle`'s `most` as the lesser of the two gaps. This one is a real fault: a member keeps the admitted foot up to the zero past the seed. Neither your rows nor my `settle` probe checks it.
- n1's drop for an end that some members read, taken away. It only costs certificates.
- `settle` never returning the seed. By reading it costs nothing wrong, since such a foot is past the zero.

## Findings

- **MINOR**, sure: `settle`'s `most` has no row (above).
- **MINOR**, sure: nothing pins n1's gain, so it can be lost silently.
- **NOTE**, sure: the new P2 row says 1e-13 apart is on "at none" from any seed. That is right for the moved boxes I measured, 1e-3 to 1e-13. The no-width exception it gives suggests a box narrower than the 1e-13 may recover, and I did not run one. "At none of the sizes measured" is what the numbers support.
- **NOTE**, DEMONSTRATED, sure, not this PR's: with two pieces that meet exactly at the point, the box keeps an unadmitted seed and is not on at its own foot at any width, 0 included, though the member is. Main does the same. `CarriedComponent::witness` folds just such pieces, so a site exactly on a tube run's cut may never certify there. I looked for no body. It may deserve a row, and it bears on your count.
- **Style**, Q1, likely: `on_carrier.rs` now has two types called `Held`, its own enum and `geom_core::Held`, and `Own` sits between them.
- **Style**, Q7, unsure: in `nearer` the `(every, most)` match packs two questions into one tuple. It is right, but I needed the fuzz to be sure of it.

## The earlier findings

- M1: cured. The shortcut is inside one hold, and its row pins both forms.
- M2: unchanged, and now stated and pinned. Whether a stated loss is acceptable rests on your count.
- m2: `by` is gone, and its replacement is pinned: dropping the reach from the bounds reddens two rows.
- n1: taken, and sound in the folds above.
- n2, n3, m3 and F32: the text matches the code, but for the seam in 4.
- m1: the P2 row has the table. The PR body I did not re-read; you said it follows.

## Ran and read

Ran: the 78 rows on this head, green; the probes above; the ten mutants; the two-band hunt and the cut pose on main as well. Read: the whole delta, and `near_runs`, `returns` and `return_steps`. Not run: anything outside geom.
