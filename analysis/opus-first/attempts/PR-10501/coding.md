# Coding of A and B, PR 10501

"exec" = demonstrated by execution, "insp" = by inspection. "(u)" = unnumbered in the report, outside its Style section; coded NOTE.

## 1. Bilateral

| # | A | B | Finding | Class | Sev A / B | Demo A / B |
|---|---|---|---|---|---|---|
| 1 | MINOR 1 | M1 | `PartnerSaid::says`: a bound coming to lie on the face adds a name instead of turning a sign, so a flip reads as a parting | code | MINOR / MINOR | exec / exec |
| 2 | MINOR 2 | M3 | `PoleSide` doc and audit row give left and right reversed | doc | MINOR / MINOR | insp / exec |
| 3 | MINOR 3 | M6 | `asked`: "a run that refuses never reads as one that answered" is false when the caller goes on to another question | contract-API | MINOR / MINOR | exec / exec |
| 4 | MINOR 4 | N1 | `terminal` change: a sliver beside another undecided reading (poisoned; A also a straddle) is no longer final, so it splits where it refused at once | code | MINOR / NOTE | exec / exec (both at the door; B's base by reading) |
| 5 | MINOR 5 | M2 | `RayWithin`, `CornerMeets` have no `decision_words`, so a flip report reads "an unnamed decision" | code | MINOR / MINOR | exec (`RayWithin` only) / exec (both) |
| 6 | MINOR 6 | N2 | "At 30 sites `Held` never sees the answer" overcounts | doc | MINOR / NOTE | insp / insp |
| 7 | NOTE 9 | header (u) | "gate ok" is green with every test job skipped (draft PR) | test-gap | NOTE / NOTE | insp / insp |
| 8 | Design (u) | N3 | `climb_any` returns a bare `bool`, but several listed yes-or-no sites hand back more | contract-API | NOTE / NOTE | insp / insp |
| 9 | Ratings (u) | Ratings (u), style Q3, Q6 | Five of the six moved sites have no box row in the PR | test-gap | NOTE / NOTE | insp / insp |
| 10 | style 1 | style Q1 (!), Design (u) | `k_stats::asked` and `Span::asked`: one name, nearly one job, differing on silent refusals | contract-API | style / NOTE | insp / insp |
| 11 | style 3, Design (u) | style Q2 (!), Design (u) | The duties on `Answer` / `asked` / `climb_any` are held by prose alone | contract-API | NOTE / NOTE | insp / insp |
| 12 | style 2 | style Q1 (`bool`) | `piece_held` maps bool to Sign by hand despite `Answer for bool`; `PointInLoop` has the opposite polarity | code | style / style | insp / insp |
| 13 | style 4 | style Q7 (small) | `pole_side` converts a `Sign` to a `Sign` | code | style / style | insp / insp |
| 14 | style 8 | style Q2 (small) | `any_corner_meets` doc has a line over 100 columns | doc | style / style | insp / insp |

## 2. Unilateral

### A only

| # | A | B | Finding | Class | Sev A / B | Demo A / B |
|---|---|---|---|---|---|---|
| A-a | NOTE 7 | - | `pole_side` answers while its attempt still holds a `PoleCircle` escalation (also at base) | code | NOTE / - | exec / - |
| A-b | NOTE 8 | - | A debug-only `Held::check` can stand beside `piece_held`'s answer and stop the leaf | code | NOTE / - | insp / - |
| A-c | Ratings (u) | - | `piece_held` is 45 lines with an `unreachable!` | code | NOTE / - | insp / - |
| A-d | style 5 | - | `PartnerSaid::says` has a probably dead `FacesInOnePlane` arm | code | style / - | insp / - |
| A-e | style 6 | - | `climb_any` and `climb_every` are one body written twice | code | style / - | insp / - |
| A-f | style 7 | - | `ladder.rs` module doc holds both the old and the new rule | doc | style / - | insp / - |
| A-g | style 9 | - | `asked`'s doc is far longer than its body | doc | style / - | insp / - |

### B only

| # | A | B | Finding | Class | Sev A / B | Demo A / B |
|---|---|---|---|---|---|---|
| B-a | - | M4, style Q5 | `asked` ends every refusal `Unread`, so a question can be final where an item was `Unsettled` (base final too) | contract-API | - / MINOR | - / exec (at the door) |
| B-b | - | M5 | `piece_held` answers for boxes holding a member that refuses: 61 of 3275, against 16 at base | code | - / MINOR | - / exec |
| B-c | - | style Q4 | `PointInLoop` is missing from the name table in `validate.rs`'s module doc | doc | - / style | - / insp |
| B-d | - | style Q7 | `PartnerSaid.side`: `None` and `On` both say Zero, and `On` cannot occur | code | - / style | - / insp |
| B-e | - | style Q7 | `read_in_turn_with` folds into an unnamed tuple, `held.0` / `held.1` | code | - / style | - / insp |
| B-f | - | style Q7 | `climb_from` takes `caller` in every build and silences the unused warning | code | - / style | - / insp |
| B-g | - | style Q1 (last) | Five audit rows repeat one sentence, to be copied per site | doc | - / style | - / insp |

## 3. Counts

- Bilateral: 14 (MINOR in both 4, MINOR in A and NOTE in B 2, NOTE in both 4, style in A and NOTE in B 1, style in both 3).
- Unilateral to A: 7 (MAJOR 0, MINOR 0, NOTE 3, style 4).
- Unilateral to B: 7 (MAJOR 0, MINOR 2, NOTE 0, style 5).

## 4. Tally candidates

None. Neither report raises a MAJOR.

## 5. Judgement calls and contradictions

Judgement calls:
- #4: A covers a straddle and a poisoned margin, B only a poisoned one. Same change to `terminal`, so one finding. A's remark that no row covers `terminal` for an existing caller is folded in.
- #8: the site lists overlap only at `blocked`. The defect (the signature drops what the site returns) is the same.
- #9: B's Q3 (nothing checks a box that must not certify) and Q6 (the missing measurements are scheduled nowhere) are folded in as the same missing rows. Splitting them would add two B-only style items.
- #10 is kept apart from #3: the duplicate door, not the false sentence. B's M4 and M6 and A's MINOR 3 all cite it.
- #11 is kept apart from #1, though A cites MINOR 1 as its example. Both reports' suggestion of a token type is folded in.
- B-a: Q5 (`ask` claims `Unread` without the argument its doc demands) is merged into M4. A's MINOR 3 says `asked` drops `Refused::escalated`, which is another loss than `Unsettled`, so B-a stays unilateral.
- A-d and B-d both concern unreachable cases in `PartnerSaid`, but different ones, so they are not matched.
- B's rating remark that the final-only-if rule is tested only on margins is folded into B-a.

Contradictions:
- **Writes beside the climb.** A: no type here holds that, and a gate on `&mut` captures would be a heuristic. B: taking `Fn` in place of `FnOnce` refuses it at compile time (a `Cell` still passes).
- **The site table.** A: it can be trusted as a plan, and the one false thing is the sentence over the 30. B: trusted as a list, less as a sort; of about ten ladder sites opened, five are described wrongly.
- Severity only: #4 and #6 are MINOR in A and NOTE in B.
- Not contradictions: A left unchecked whether the `Partner*` names had words before, and B says `PartnerSide` is no regression. A marks `piece_held` as held under claim 1, for members that decide; B-b is about members that refuse.
