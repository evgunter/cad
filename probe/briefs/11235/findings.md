Review of PR 11235 at a97da85e8ea (merge base cd0996b5fc7).

**Verdict: NOT-MERGEABLE-AS-IS.** One MAJOR: pairs that main answers are now refused. The fix looks small. I found no wrong answer that main does not also give.

## MAJOR

**M1. Two edges that meet at a corner are refused where main answers, since two lines have no joint rule.** DEMONSTRATED at `meet`, sure. (Sent earlier; the second table is new.)
Two arcs drop the overlap's copy at a joint (`runs_along::joint`, in `copies`). `RunRead::Lines` always asks the length, and refuses where the box or the rounding hides that it is nothing.

(a) A corner that the box moves, edges stated by `geom_brep::line_through`, which is how `topo` reads a straight edge (`straight_edge::course`, `carrier_read`). Vertices at 0, 2+s, 5; `Sym<Interval>`; eps 1e-9; 8 readings a cell (4 ways round, 2 orders); lines at angle 0, 0.7, 2.1:

| box | main | head |
|---|---|---|
| ±1e-7 to ±1e-5 | 8 of 8 | 8 of 8 |
| ±1e-4 to ±0.1 | 8 of 8 | 6 of 8 |

- At ±1e-3 the way that refuses is the second edge stated from its far end. I printed the way at that width only.
- It is the same with or without the planes' direction, and with or without `Span::joined`.
- The PR's row passes because it writes both directions as one constant. In that form, five spellings of the corner all answer up to ±1.

(b) No box: two `f64` edges on one stored corner, joined, 60 readings a cell. At eps 1.37e-12, edges 1000 m long that start 1000 m from the origin: main 60, head 10. Every other cell (1 to 1000 m long, 0 to 1000 m off, both eps) is 60 on both.

- Prototype: ask `joint` for `RunRead::Lines` and answer "no run" there. It brings back every answer in (a) and (b). I did not test it for soundness beyond that. `two_edges_split_at_a_corner_the_box_moves_meet_there_alone` then goes red, as it asserts that the length was asked.
- Not shown: a whole document that refuses.

## MINOR

**m1. The body's account of "answered and refused now" is incomplete.** DEMONSTRATED, sure. My long-line draws at `f64`, 360,000 readings per eps: 742 answers became refusals at 1e-9, and 2,104 at 1.37e-12. By cause, over the first 6,000 draws:
- At 1e-9 all are the body's first kind (a span about 2 eps long over an end, refused by its end). It also happens with the second line about 0.45 eps off, not only 0.9.
- At 1.37e-12 most are the length's rounding. The body says overlaps of 8.9 to 9.97 eps. With spans 800 m from the origin or 400 m long I saw it from about 5 eps up, and M1(b) is the same at no overlap.
- Boxes move too: at 1e-9, 44 of 40,000 box readings went from one meeting to refused (36 `Interval`, 8 `Sym`). The body has 0. I did not sort these by cause.

**m2. "A smaller box may decide it" is not always so** (`run_of`'s docs and its comment "Never final"). BY-INSPECTION, likely. Where the length is constant and its rounding charge spans the escalation, no split closes it. The body says this of ellipses only.

**m3. Three mutants survive all five of `two_line_rows`.** DEMONSTRATED for that file; whether another file catches them, unsure (I did not run the rest).
- The run's middle put 50 nm before the overlap: survives. My hunt sees it outside a span.
- The ends' open readings dropped on `Ok(None)`: survives. It turns refusals into answers. `an_overlap_a_box_leaves_open_refuses_and_is_not_read_as_none` lost its "Red where the ends' reading is dropped" sentence here, so claim 7's second half may have no row.
- The sense turned over in `one_curve`: survives. My hunt sees it.
- No rounding charged: caught by `an_overlap_at_the_escalation_refuses`.

## Claims

1. **Lengths true of every member**: held in what I ran, with a caveat. Tilted short spans measure up to about 0.07 eps longer along one line than the other, so `below` can pass `above`. `run_of` asks `below` first and says a run. By reading, a box could then say "none" (its `above` short, its `below` open) where a member says a run. I did not produce that; 20,000 draws aimed at it gave no clash.
2. **Box against members**: no clash on long lines (20,000 draws, each eps). On short tilted pairs there are 106 clashes at 1e-9 and 147 at 1.37e-12, **the same counts on main**; so are the clashes between the two orders (135 and 128). They predate this PR; I did not trace them. No run's middle lay outside a span.
3. **Dropping the witnesses**: fails by M1 and m1. No run became none, and none became a run.
4. **Corner over `Sym`**: fails, M1.
5. **Finality**: held. No refusal by the length was final, in the fault or in the last logged escalation, for lines or arcs (main had 2 on the same arcs). Cost for lines over intervals, bisecting to depth 9: 160,941 boxes against main's 160,837 on long pairs, 484 against 490 on short. I did not measure the ellipses' cost.
6. **`plus_reach` for the arcs**: by reading, plus a small run: 50 draws, 100 box readings, the same counts of runs, meetings and refusals.
7. **Nothing open lost**: the code does so by reading; see m3 for its row.
8. **Docs**: m2, and S3 to S5.
9. **Rows can fail**: m3.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7.

- **S1 (matters most; Q1, sure).** `runs_along::read` and the `RunRead::Lines` arm of `posed_meetings` are two readers of one question that share only `run_of`. The joint rule is in one of them, and M1 is what that costs.
- **S2 (matters; Q1/Q4, likely).** `pose::run_left_open` still reads the overlap along the first line alone, beside `Laid::length`, which reads both. In my long draws `meet` said "no run" while `run_left_open` left the overlap open 270 times at 1e-9 (263 on main). `segments_share_a_run` in `topo` asks both, so it refuses there and the new measure does not reach it. `beside` decides the overlap a third way.
- **S3 (Q2, sure).** In `Found::finish`'s doc, "On one spline that is what reads a short overlap" has lost what "that" refers to, now that a paragraph on lines and conics stands before it.
- **S4 (Q5, likely).** `Pose::Coincident { run }` is documented as "Whose run it can be", and `RunRead::Lines` carries a middle and a length that often turn out to be no run. The name says a run was read. `RunRead::Arcs` carries nothing, so the enum is half a result and half a request.
- **S5 (sure).** `Span::witness_params`: the edited doc line is far over the file's width.
- **S6 (Q7, likely).** `swapped`'s arm for `RunRead::Lines` looks unreachable: only `line_line` makes one, and I saw no caller that swaps its pose.
- **S7 (Q3, sure).** `what_a_box_says_of_two_lines_is_every_members_answer` divides its lean by at least 1 m, so its lines are never tilted by more than about 2e-9, and the case in claim 1 is never drawn.

## Ran and read

- Ran: the probes on main and head, linked to the library; `two_line_rows` in a small crate, unmutated (5 pass) and under five mutants.
- Only read: the diff, its callers in `topo`, C5's section on two curves, the audit entry (the rows it cites exist).
- Not run: the crate's own test binary (its build passed my time limit), clippy, any suite, and the arcs' hunt beyond 50 draws.
- Pushed to `review/short-overlap` (b14b4080d7): `probe/review-11235`, with a README and the mutants as a patch.
