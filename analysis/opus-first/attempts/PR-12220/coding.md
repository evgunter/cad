# Correspondence of reviews A and B

Labels: `A1`, `B1` are numbered findings. `Qn` is a style item, `claim n` an entry of the claims section, `NR` the "not reached" / "what I did not" section.
*Unrated* means that the reviewer gave the item no severity. exec = shown by a run, insp = by reading.

## 1. Bilateral

| # | A | B | Finding | Class | Sev. A | Sev. B | A shown | B shown |
|---|---|---|---|---|---|---|---|---|
| 1 | 1, Q4 (`WALKED`), claim 1 | 1, claim 1 | A box of two spirics apart or end to end silently says they are not one curve, where a member says they are; `walk.rs` rests `wanting` only on a refusal, and the `WALKED` reason does not cover it. **A adds:** aimed poses at `Sym` too, the middle can agree with the box, the readers that branch on `shared`. **B adds:** an own-pose rate (7 of 26). | code (with contract) | MAJOR | MAJOR | exec | exec |
| 2 | 4, Q5 | 1 ("Not disclosed"), Q5/Q6 | The spiric gap is undisclosed: the tracker row closes wider than its conic cure, the module doc promises for all spans, and the body's draw has no spirics. **A adds:** nothing open now records it. **B adds:** the module doc's list names only `pose`'s two sites. | doc-or-claim | MINOR | part of a MAJOR, no severity of its own | insp | insp |
| 3 | 2, claim 1 | 4, 9 | The members that refuse under an answering box are not as the PR's rows describe; some have a middle that answers, so such a leaf could certify. **A adds:** two *lines*: 6 of 9 boxes say that the edges meet, wrong lengths, `Offset` and `Meter` refusals, ends off their carrier. **B adds:** a *line and circle* refused on `Basin`, against the other row's "none among 16,115" (4), and one two-line case at the threshold, taken as rounding (9). | doc-or-claim (contract) | MINOR | MINOR (4), NOTE (9) | exec | exec |
| 4 | 5, Q6 | 5, Q5/Q6 | The *Not yet* beside the rule names only the conics' touch and not the two-line row. **A adds:** `MeetRead::EndOff` is missing too, and the *Not yet* in `plane.rs` links no row. **B adds:** its findings 1 and 4 are unmarked as well. | doc-or-claim | NOTE | MINOR | insp (`EndOff` refusals: exec) | insp |
| 5 | 8, Q3 | 3, Q3 | The drawn row (`answer_rows.rs:589`) skips open and refusing boxes with no floor on how many were compared, and has only ε 1e-9. **A adds:** so the body's runs at other ε mostly repeat 1e-9. **B adds:** it never compares `.record`, and draws no plane door, spline or spiric. | test-gap | NOTE | MINOR | insp | insp |
| 6 | NR (first meeting) | 7, NR | Callers that take the first meeting can now get another one, and no body was driven to show the effect. **A adds:** `curve_face::boundary`, `loop_crossing::pair`. **B adds:** 3 of about 560,000 pairs differ; `interior_meeting`, `met_contact`, `reduce.rs`. | code | unrated | NOTE | insp | exec (the meeting; effect not shown) |

## 2. Unilateral

### A only

| # | A | Finding | Class | Severity | Shown |
|---|---|---|---|---|---|
| A-i | 3, Q3 | The spiric rows (`one_spiric_rows.rs:230`, `:240`) stand on the failing pose and pass, since they compare the number of meetings and not `shared`. | test-gap | MINOR | insp |
| A-ii | 6 | A member can leave an escalation (`MeetRead::Same`, `SpanRead::EndChord`) where its silent box leaves none, with one answer. | code | NOTE | exec |
| A-iii | 7, claim 6 | Two sketch lines that bend at a shared vertex are left open over any box holding the straight position; the body's "nearly all of it is two arcs" does not hold for A's mix. | code (cost), with a claim | NOTE | exec |
| A-iv | Q1 | `spelled` does not destructure `Meetings`, so a new field would drop out of the check in silence. | style | style | insp |
| A-v | Q8 | The doc of `curve_face::boundary` does not say that crossings now come before touches. | style | style | insp |

### B only

| # | B | Finding | Class | Severity | Shown |
|---|---|---|---|---|---|
| B-i | 2, claim 5 | The "not one line" arm of `whether_one_left_open` (`pose.rs:4136`) is held by no `curve_pair` row, though the body's table says "either … the other". | test-gap | MINOR | exec |
| B-ii | 6 | The order of a refusal's `found` list (`MeetRefusal::in_said_order`) is held by no `curve_pair` row; `met_contact` reads its first. | test-gap | MINOR | exec |
| B-iii | 8 | Two arcs of one circle that overlap at both ends: box and member list their `Along` point in different runs, with the records agreeing. | code | NOTE | exec |
| B-iv | claim 4 | `a_pins_gate_decides_over_a_box.rs:156` asserts that `OneCurve` is absent, which is now easier to pass. | test-gap | unrated | insp |
| B-v | NR | The shared-run sign on a refusal and the "window's floor" arm of `Found::passes` stayed green when cut, against 23 aimed rows. | test-gap | unrated | exec (incomplete) |
| B-vi | Q4 | `census.rs:21018` rests on the order "held by `kind_rows`" and does not name `Meeting::said_key`, where the order now comes from. | style | style | insp |
| B-vii | Q1 | `said` and `by_either_way` both ask `MeetRead::Meets`, by the same captured-`Option` pattern. | style | style | insp |
| B-viii | Q1/Q7 | `meet_with_route` and `one_edge` fill a mutable `Recorded` from inside a sealed closure. | style | style | insp |
| B-ix | Q2 | The first line of `runs_along`'s doc does not parse; it and a line of `answer_rows.rs` are over width. | style | style | insp |
| B-x | Q3 | `a_part_that_may_be_none_is_left_open` asserts on `members[0]` alone and does not show that the members differ. | test-gap | style | insp |

## 3. Counts

| | Total | MAJOR | MINOR | NOTE | Style | Unrated |
|---|---|---|---|---|---|---|
| Bilateral | 6 | | | | | |
| Unilateral to A | 5 | 0 | 1 | 2 | 2 | 0 |
| Unilateral to B | 10 | 0 | 2 | 1 | 5 | 2 |

Bilateral severities, A / B: MAJOR/MAJOR (1), MINOR/part of a MAJOR (2), MINOR/MINOR (3), NOTE/MINOR (4, 5), unrated/NOTE (6).

## 4. Tally candidates

Unilateral, raised as MAJOR, class code, test-gap or contract-API, shown by a run:

| Row | Finding |
|---|---|
| none | Each review raised one MAJOR, and it is the same one (bilateral row 1). |

## 5. Doubtful

None of these changes the tally: no alternative coding makes a unilateral MAJOR.

| Row | Doubt |
|---|---|
| 1 and 2 | Both trace to the spiric gap and could be one row. Kept apart because A numbers the disclosure separately (A4) and its remedy is in docs. Merged: 5 bilateral. |
| 3 | The match is of class, not instance: A's cases are pairs of lines, B4's is a line and a circle with another cause and another tracker row. B4's heading speaks of both rows, and B9 is a two-line case. Read by instance, B4 would be unilateral to B (MINOR), and A2 would pair with B9 (MINOR/NOTE) or, if B9 is only rounding, be unilateral to A (MINOR). |
| 4 | A's `EndOff` part is not in B. Coded by the shared core. |
| 6 | A states it only as something not reached, with no severity, and the two name different readers. If that is not a raised finding, it is unilateral to B (NOTE). |
| A-iii | B's claim 6 also measures boxes newly left open (913 of 48,636) but raises no defect, does not mention the bend, and says the sites are "as the body says". Coded unilateral. The two reviews partly disagree here. |
| A-v | Follows from the same order change as bilateral row 6, and could be folded into it. |
| B-i | A's claim 5 says that all 12 faults it undid went red. A does not say whether this arm was among them, so this is not a mention. |
| B-v | B does not know whether another row holds these, since the wider run was stopped. It may be a limit of the review and not a finding, and it names two sites in one row. |
| B-x | Raised under style, but in substance a test-gap. Counted under style by where B put it. |
| Not coded | Limits of the reviews themselves (thin `Sym` draws, suites not run), faults of their own harnesses, and A's claim 2 remark that a refusal on no margin now leaves something open, which A reports as a difference and not a defect. |
