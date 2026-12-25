# PR 11002 at b8c389a48f, second review

**Verdict: NOT-MERGEABLE-AS-IS**, for one reason, and it is an ordering. This PR's rule is sound as far as I could test it. But alone it hands out answers that silently miss a crossing, where main refuses. **With PR 11050 in first, or merged with it, I would APPROVE-WITH-FIXES**: a trial merge of the two loses none of these.

Probes: `review/walk-answers-second` at 546974b06d (`crates/geom-brep/examples/second_fold.rs`, `crates/geom-brep/src/curve_pair/second_rows.rs`).

## MAJOR

**M1. With the walk's real steps, this head loses a crossing where main refuses.** DEMONSTRATED, sure (my early notice has the pose; `second_fold -- 1e-9 0 0 1028`).
- The hole is the P1 row `shell/a-polished-pair-in-a-found-meetings-ring-is-dropped-unread`. **Main has it with real steps too.** The crossing is on a leg too short to hold any stop's middle, every stop beside it polishes over the fold into a found meeting's ring, and the pair is dropped unread.
- This PR widens it: a pair that main refused because of another, slight-angle meeting is now answered, without the lost crossing.
- eps 1e-9, 8,000 drawn folds, both orders: 138 of 16,000 readings lose it, the same ones on both trees. The 71 losing folds with the line met again far off, 142 readings a slope: at slopes of 0.1 and over both trees lose 34 to 36; at 3e-2 and under this head loses 34 to 36 and main refuses all of those.
- eps 1e-6, 2,000 folds, with the far leg: 606 of 1,584 lost here, 200 on main. At 1e-12, 2,000 folds: none.
- It needs no crease: rounded to C1, 137 of 142 are still lost, on both trees.
- **PR 11050 (at 50e7f66513) alone: 0 lost** on the same folds, far legs and rounded ones included; all refuse. **Both PRs merged: 0 lost.** That was my own quick resolution of two conflicts in `walk.rs`. I ran only the folds on it, and no test rows.
- The folds are tens of nm at 1e-9. I know of no document that meets this.

## MINOR

- **m1. The body's "No loss is known with the steps the walk takes" is false**, and so is the row's "no pose is known to reach it with the steps the walk takes". The fold is the pose that the row wants. DEMONSTRATED, sure.
- **m2. `step_taken`'s doc says that its bound holds the place near the pieces.** Each step stays inside it in the folds, and the place still ends in another meeting's ring. The metres are also read at the iterate's own speed, so from a slow leg beside a fast one a short step can go much further: one draw (family 2, 101530) seems to go about 4 mm. The folds are DEMONSTRATED, sure; the 4 mm is inferred from the log, likely.
- **m3. Faults that leave every row green** (`answered_rows`, `walk::tests`, `joint_rows`). DEMONSTRATED, sure:
  - the proved run kept by its bracket's LOWER end. This one matters: the soundness over a box rests on the upper end, and no row reads it;
  - `at_its_root` asking for the escalation in place of the zero;
  - `witnessed` without its `at_its_root` test, and without its step bound. Both are backstopped, by `Answers::of` and by the walk;
  - the farthest meeting asked in place of the nearest (cost only, as claimed).

## NOTE

- The body's fault table says 1 row red for "its two points are apart". I get 2: `only_an_end_or_a_meeting_at_its_root_answers` goes red as well. DEMONSTRATED, sure.
- `a-bent-corner-refuses-over-a-box-a-tenth-of-its-side`: 13 shapes refuse, but it is done "when the seven answer". Sure.
- The docs say that a witness with no proved root "answers for nothing". Nothing enforces it: `Answers::of` is asked of it like any other. Harmless, since the same tests apply. BY INSPECTION, likely.

## The claims

1. **No meeting lost**: false because of M1, and the rule itself never did it. About 119,000 readings outside the folds, with crossings known by sign changes: near-stops, creases, rational and uneven nets, loops, circles and spirics over a seam, endless spans; mostly 1e-9, some at 1e-6 and 1e-12. None lost. Every piece pair that the rule settled was checked too: none held a crossing that is not joined to its meeting.
2. **The proof**: I checked each step by hand and found no gap, one-sided too. A meeting at one span's end only reads two-sided, so a crease there proves nothing. A kink inside a piece makes the curvature infinite.
3. **Which meetings answer**: found none that should have been barred. A window that is proved excludes a second root by itself, so the `2e` ring is only about where the meeting is named.
4. **Witnesses**: found nothing dropped.
5. **The memo**: sound by reading, and "nearest alone" only costs work. Untested over a box (m3).
6. **Kinds**: the same as main's wherever both answer. `Root::Beside` is not missed: by reading, a witness left where it stands is within the escalation of its root, or the pair refuses.
7. **Boxes**: at bare `Interval`, about 340 answered readings over 7 shapes, each against 17 members: none differed and no member refused. At the drive's scalar I have only 6 answered readings, all agreeing. My boxes there ran out of the 4 to 6 GB that I allowed, on main too, so **claim 7 is weakly tested at `Sym`**.
8. **Against main**: 18,600 readings at 1e-9: 0 that main answers and this refuses, 0 answered otherwise, 201 newly answered. I did not compare boxes pair by pair.
9. **The sorting is right**: with wild polishes, all 118 lost crossings (4,026 answers) were at stops taken by a ring, and none by the rule. The second half of the claim fails (M1).
10. **Rows**: see m3. The moved row lost nothing that I could see.

## The first review's findings

- **M1: cured.** Its `witness` and `two` probes name every crossing within 1e-16 m of its root down to a sine of 1e-3, and refuse below. Handing the witness out unpolished turns a row red.
- **m1 (time): cured.** `meet` took 140 s here and 135 s on main over one set of draws, and 96.5 s and 96.2 s over another.
- **m2: cured.** Its `named` probe answers up to 4 zeros between the ends and refuses at 10 and 18. Without the test two rows go red.
- **m4, m5: cured** for the faults they named; m3 above has others.
- **n1 to n3, and the style points**: `golden` and `over_a_box` are shared now. The paragraph on `Found` is not right yet (Style).

## Ratings

- **Idiom and structure: 4.** One place says who answers, and the record is kept clean by one door.
- **Test quality: 3.** The rows pin the contract at `f64`. The box half of the memo is unpinned, and no drawn family has a fold near the band's size.
- **Honesty of docs and comments: 4.** The hole is disclosed and measured. "No loss is known" did not hold up.
- Unreported deviations from the row: none found.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7.

- **(matters most) `at_its_root` and `placed` nearly answer one question** (`walk.rs:992`, `:1072`). Both read `beside` over the box `2e`. One holds the distance to the zero, the other holds twice it, and neither names the other or says why. Q1, sure.
- **(matters most) The paragraph on `Found`** (`curve_pair.rs:1063`) says that four readings "say that a place belongs to a meeting found", and then that `placed` "joins nothing". "The next three ask of a stretch" takes in `placed`, which does not. It also explains the walk's `Answers` on a type that the closed forms share. Q2, sure.
- **`witnessed` repeats the stop's polish**: the `hold` closure, `closest_pair`, then `placed`. The root's `at_its_root` is asked there and again in `Answers::of`, and an unsettled witness is read twice. Q1, sure.
- **`polish.rs`'s module docs name the readers of a polished place**, the walk's stop and the pose. `witnessed` is now a third, and is not named. Q4, sure.
- **`Listed` holds its rule by convention**: "whatever lists a meeting goes through `list`", but `found` is a plain field that `walked` reaches into. `answers` is a second list with no link back to `points`. Q7, likely.
- **`speeds` falls back to 1.0 in silence** (`walked`). It only orders the asking, but nothing there says so. Q7, unsure.
- **The module docs carry about 60 lines of proof for a short rule.** The proof earns its place. The list "It leaves neither span" does two jobs and is hard to follow. Q2, unsure.
- **`a_found_meeting_answers_for_its_own_stretch_alone` passes if every draw refuses.** Its doc says so, and other rows cover it. Q3, sure.

## What I ran, and what I only read

- **Ran**: my draws on this head and on main; the folds on this head, main, PR 11050 and the trial merge; boxes on this head and main; 11 faults, switched at run time, on 39 rows (all 39 pass without one); the first review's `witness`, `two`, `named` and `cost`.
- **Only read**: the proof, `pose.rs`'s two sections, `tangent.rs`, `span.rs` in part, `k_stats.rs`'s doors, the tracker rows. I did not check the hosted runs or the body's 168,000-reading table.
- My test builds left out about 100 unrelated row modules, for time.


---

# PR 11002 at 01cb23afef, last check of the delta

**Verdict: APPROVE-WITH-FIXES, to land after PR 11050.** The one fix is a wrong doc comment (new MINOR below). I found no lost crossing, none listed twice, and none named at a wrong place.

Harness: `review/walk-answers-second` at d208b1664a. "11050" below is 036e4bcfc8.

## 1. Folds, draws and boxes again

- **Folds:** 0 lost, all refuse. 1e-9: 8,000 folds alone, and the 71 that main loses with far legs and rounded. 1e-6: 2,000 alone, and the first 500 with every far leg and rounding.
- **Real steps:** 0 lost in about 5,900 answers at 1e-9, 2,000 at 1e-6 and 4,400 at 1e-12. No pieces that the rule settled held a crossing not joined to its meeting.
- **Random polish places:** 0 lost in 666 answers over all families. On the new witness family nearly everything refuses (4 answered of 2,642), so that says little.
- **Against 11050 alone**, 5,400 readings: 0 that it answers and this refuses, 0 answered otherwise, 160 newly answered.
- **Boxes:** 212 answered readings at bare `Interval` and 92 at `Sym`, each against 17 members. None differed, and no member refused.

## 2. `witnessed` without its two checks: sound

- By reading: `crossed_beside` proves one crossing within `r`, on a curvature bound that takes in the change of speed, so the steps converge there. If one did jump, it could list only a true meeting. The witness settles no pieces, so its own crossing is still walked.
- By trying: a new family (9) puts the line's middle up to 1.2 zeros over the sine from a crossing, on curves with creases, near-stops and folds. Of its 3,200 readings against 11050, 11050 names 292 crossings past the zero from their root, and this head none.
- The `is_err` branch does look unreachable, as the lane says: the pieces are the pair itself, so the run is zero and the window bounds a reach.

## 3. `Answers::answer` over a box: found no such box

The window is proved over the whole enclosure of the run, so it holds at each member, and the upper end is the right one to keep. The new row goes red when the lower end is kept.

## 4. Mutants (90 rows: `answered_rows`, `fold_rows`, `walk::tests`, `joint_rows`, `found_meeting_rows`)

| mutant | rows red |
|---|---|
| the run kept by its lower end | 1, the new row |
| no one-sided window | 6 |
| the strayed witness not offered where it stands | 0, as the body says |
| a witness polished without being held to the spans | 0, and no answer of the 3,200 changes |
| a witness polished with no crossing proved beside it | 0, but 90 of the 3,200 change from a refusal to an answer |

## New

- **MINOR, sure, by reading: the paragraph added to `at_its_root` is false.** It says that `placed` "asks for less, the escalation of twice it". `placed` calls `spread_held(two * off)`, which passes only where that reads in the band's **zero**. So it asks for **more**: half the distance that `at_its_root` allows. The reason given after it, two readings on either side, fits the stricter test.
- **NOTE, sure: no row pins the `crossed_beside` test**, and dropping it only added answers: none of the 90 lost a crossing. That is no proof that it can go. It may be worth a row, or a line on what it is for.
- **NOTE, sure: `Fold::read` returns how many orders answered, and nothing reads it.** Every fold that I ran refuses here, so the row passes on refusals alone. It does go red with 11050's cure undone, by the body's table, which I did not repeat.

## My earlier findings

- **M1 (MAJOR): closed**, by holding 11050. It would open again if this landed without it.
- **m1 (the body, and the row with no known pose): closed.** The body now states the fold, and says that the shell row has it. I did not reread that row.
- **m2 (`step_taken`'s doc): closed.** It promises nothing now and says where the step is metred.
- **m3 (faults with no red row): closed.** The upper end and the zero are pinned, and the two backstopped checks are out of the code. The nearest-first choice is still unpinned, which is right for a matter of cost.
- **Notes: the fault table and the witness's "answers for nothing" are closed.** I did not recheck the "seven of 13" in the bent-corner row.
- **Style:** `Listed`, `speeds`, the repeated polish, `polish.rs`'s readers, the paragraph on `Found` and the span bullet are closed. `at_its_root` beside `placed` is **not closed**: they now name each other, but with the wrong relation.
- **Still open, and the body says so:** no crossing inside both spans is answered over a box at the drive's scalar, so claim 7 rests on corners there.

I did not run full suites, and did not check the body's 84,000-reading table, its loft drives or its star plates.
