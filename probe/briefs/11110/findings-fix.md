# PR 11110 re-read at 2c16ff2ac50, against main 5bcaeca9b82

**Verdict: APPROVE-WITH-FIXES.** M1 is cured. What is left is one test that misses its call site, and some text. I found no box that this PR closes over a member that refuses.

## MINOR

**r1. Mutant (b) stays green at the call site. DEMONSTRATED, sure.** In `by_either_way` I replaced `says_refused(&refusal)` with a bare `k_stats::unanswered()`. All 594 `curve_pair` tests pass. `a_refusal_on_no_margin_says_what_was_found` calls `says_refused` directly, so it guards the function and not its use. It needs a pair that both ways refuse on no margin, with a meeting found, read through `meet`.

**r2. The carve-out in the drawn row can hide one of the question's own. DEMONSTRATED, sure.** It drops a member entirely once an end is open, whatever the member then refuses on.
- One pose in my hunt: the box closes; at each of the 7 members read, by either way, `SpanRead::On` is open and the refusal is `Unsettled(Meter { row: Basin })`, which is the question's reading.
- Main closes the same box at `Sym`, and the middle refuses too, so no drive starts there. Radii 906 and 0.16.
- Likely the open end is the cause, since an undecided end is not divided out of the pose. But the tracker row names only `SpanRead::On`, and says that which conic is read is no part of it.
- Smallest fix: say in both places that such a member's later refusal is passed too, or pass only a refusal on the end's own reading.
- Replay: `CAD_FUZZ_SEED=0x408 SECS=60`, `review_hunt::hunt_refusing`.

**r3. "None is left open by its own pick" is true of the author's draws, not in general. DEMONSTRATED, sure.** Beyond the carve-out, members are open on `EndRunRead::Run` (`joined_to_ends`, inside the question) in 4 closed `Interval` boxes of 17,300. Radii 0.03 to 0.3 m.
- Two of the 4 are also closed at `Sym`, the drive's scalar; in one the middle is open.
- Main's reading closes those two at `Sym` as well. Answers and verdicts are equal, so nothing is certified wrongly, and it is not this PR's.
- It matters for the row, which draws a fresh seed each run and fails on such a member. The author's row at 8 seeds, 24,000 draws and 7,091 closed boxes, stayed green, so a chance red is rare. It has no tracker row that I found.

**r4. A tracker sentence is stale. Sure, by inspection.** `which-conic-is-read-across-...md` still says "**A document certifies by it**", with 4,888 verdicts. That drive was on the head that let the two doubts go. The body says that this head was not driven as a document. The row should say so too.

## 1. The fixes against my findings

| finding | answered? |
|---|---|
| M1, window's doubt let go | Yes. Every doubt stays; both pinned poses answer at every member read. In my replay boxes (±1e-15 to ±1e-10) 126 of 126 member reads answer, and the boxes stay open on the window |
| m1, row skipped refusals | Yes, but for r2 |
| m2, the `Extreme` claim | Yes, the body corrects it; its new sentence is r3 |
| m3, three stale docs | Yes |
| n1, coplanar touch | Filed; the row is accurate |
| n2, a kernel fault in the second way | Said in `by_either_way`'s doc |
| n3, `found` off the record | Yes in code; r1 for its test. I had missed the loft reader (`arc_pair_meets`), and the author is right about it. The record says the ends and whether there is one, which is what it asks |
| n4, old `Basin` counts | Noted in the row |
| Style | `Way` is one job now, the prose reasons are gone, and the lazy filter is explained |

The other new sentences in the code docs, F33 and the tracker rows that I checked against the code are true. I did not re-take the body's tables, times or hosted runs.

## 2. The hunt again

Same seeds, by time as before, so the counts differ a little. At 1e-9 only.

| hunt | read | result |
|---|---|---|
| boxes, general | 40,400 pairs, 10,900 closed | no refusal, no parting; 1 open (r3) |
| boxes, near-level | 6,400 closed | no refusal, no parting; 3 open (r3) |
| from refusing members, general, 2 seeds more | 87,800 members | 2 closed boxes: 1 of the kind your row names (`CarrierRead::Gap`, radius past 600), 1 is r2 |
| from refusing members, near-level | 27,400 members | none |
| `f64`, both ways | 41,200 pairs both answer | same count, order, places and kinds; 125 refusals became answers, none wrong. The oracle's one flag is the pose I cleared last time |

- The first two rows closed 17,300 boxes, fewer than the 22,900 of last time, because the doubts now stay.
- Main's reading closes both of the boxes in the third row.

**Is the carve-out narrow?** It triggers only on ends read before the question, as it says. What it then skips is not narrow: r2.

## 3. Mutants

Baseline: 7 of 7 of the author's rows green.

| mutant | result |
|---|---|
| (a) `Extreme`'s doubt let go | red, `an_answer_over_an_open_reading_stays_open` |
| (a) the window's doubt let go | red, same row |
| `PlaneApart`'s doubt let go | red, same row |
| (b) found meetings left out inside `says_refused` | red, `a_refusal_on_no_margin_says_what_was_found` |
| (b) left out at its call in `by_either_way` | **green** (r1) |
| PR 11154's seam cure off | red, the row of the two poses, as the body says |

For (a) only the fixed row went red; the drawn row stayed green at both seeds I tried for `Extreme` and at the one for each of the others. I took "the stretch's" to be the window's test, as the body describes it, and did not mutate `MeetRead::Stretch`.

## NOTE

- `.config/nextest.toml` still gives the drawn row 4.8 s, the time stamped before it grew from 400 to 600 draws of two kinds. I did not time it alone.

The adapted hunt is on `review/either-conic` (be44e0052e). The mutants were scratch edits and are not pushed.
