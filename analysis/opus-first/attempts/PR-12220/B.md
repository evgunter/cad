# Review of PR 12220 at a2e317bab5e

**Verdict: APPROVE-WITH-FIXES.** The main contract, "a box that answers with nothing left open owes that each of its members answers, and the same", does not hold for two spirics (finding 1). Main gives the same wrong answers, so this is not a regression. For lines and conics the change holds up well: 47,723 silent boxes on head held no member that answers otherwise, and 632 on main did. At `f64` nothing is answered otherwise.

**Voided runs.** My harness first had a bug: at `f64` a boxed angle did not turn its members. It produced false counterexamples between circles and between lines. I fixed it, threw those runs away and redrew everything. Every number below comes from the fixed harness.

## Findings

**1. MAJOR (code, with a contract sentence): two spirics that stand apart or end to end are said in silence to be two curves, where a member says one.** `crates/geom-brep/src/curve_pair/walk.rs:2628-2650`. Confidence: sure.
- **Cause, by reading.** `one_spiric::one_curve` leaves its undecided `PairWalkRead::OneSpiric` in `wanting`. `walk::meet` puts that back (`one.wanting.rests()`) only when the walk refuses. When the walk answers, nothing is left open.
- **The reason given does not cover it.** `WALKED` in `one_spiric.rs` says the walk "finds what the two ovals share or refuses". For spans apart or end to end, the walk never asks whether they are one curve. This is the fault the PR cures for lines and conics.
- **Shown by a run.** A spiric against itself moved: 7 of 26 silent boxes hold such a member. It appears at all three ε, and main is alike on all 7.
- **Failing input, ε 1e-9.**
  - Both curves: R = 3r, offset -r/2, r = 0.1668854678831881, the same frame.
  - Spans: -0.5147398468400634 to -0.5049894303358289, and -0.5049302780367869 to -0.5014375730401751.
  - Boxed: the first curve's translation along its tangent at parameter 0, `0 ± 1.02e-9`.
  - The box says `Meets` Negative, with nothing open. The member at -8.16e-10 says `Meets` Positive, `Alike`, `Whole`.
  - The end-to-end form is the same: the box says `None` with one `AtEnd`, the member says `Some(Same)`.
- **Consequence.** Records of box and member part with nothing open.
- **Not disclosed.** The body's draw has no row for spirics. The module doc's list of what stands beside an answer names only `pose`'s two sites. The closed row `a-box-says-that-two-spans-apart-are-not-one-curve-…` speaks of two spans in general, but only its conic poses are cured.

**2. MINOR (test-gap): half of `whether_one_left_open` is held by no `curve_pair` row.** `pose.rs:4136`, the arm for two lines *not* said to be one. Confidence: sure.
- With that arm emptied, every `curve_pair` row still passes except `two_arc_held_ellipses_through_one_point_meet`. That one also fails with nothing undone, and the body calls it main's.
- I left `a_box_answers_as_its_members_beside_a_turn` out of that run. It draws nothing in one plane.
- `whether_two_segments_that_the_spans_part_…` holds only the other direction. The body's table says "either … the other".

**3. MINOR (test-gap): `a_box_answers_as_its_members_beside_a_turn` can pass without checking anything.** `answer_rows.rs:589`. Confidence: sure, by reading.
- Boxes that refuse or leave something open are skipped, and nothing asserts how many were compared.
- It compares `.answer` and never `.record`, though the module doc says the record is what is held.
- It draws no plane door, spline or spiric, and only ε 1e-9.

**4. MINOR (doc): the members that refuse are a wider class than the two rows say.** Confidence: sure that it happens, likely on the class.
- `a-refused-touch-is-on-or-off-the-arc-…` says none among 16,115 boxes of a line and a conic. I found one, and **its middle answers**, so it is the kind that could certify over a value that does not build.
- The member refuses with `Unsettled(Meter { EdgePairPose::Basin })`. Over the box `Basin` decides Positive, and at the member Negative. That is neither filed cause.
- **Input, ε 1e-9, in space.**
  - Line along x through the origin, span 2.2314807382345e-8 to 2.7013520295467517.
  - Circle through (0, 0, -1.3692657582970895e-8), its tangent turned by 0.0011435314937706753 and its plane rolled by 1.489861238436141. Its centre is 1.1462665988480332 from that point, on the inner side.
  - Circle span -0.0002871347003718186 to 0.7817346933192527.
  - Boxed: the circle's radius, by 1.5854006960111775e-6 ± 4.685207096752332e-10.
- Main is alike.

**5. MINOR (doc): the *Not yet* beside the contract sentence names only the conic case.** `curve_pair.rs` module doc, "What the record holds". Confidence: sure.
- The two-line row (`a-short-edge-beside-a-leaning-line-…`) breaks the same sentence and is not linked there. Neither are findings 1 and 4.
- CLAUDE.md asks for the gap to be marked beside the rule.

**6. MINOR (test-gap): the order of a refusal's `found` list is held by no row.** `MeetRefusal::in_said_order`. Confidence: sure for `curve_pair`'s rows.
- With its sort removed, every `curve_pair` row passes but the one that is already red (same omission as in finding 2).
- `validate.rs` `met_contact` takes the first meeting of exactly that list to name a contact.

**7. NOTE (code): readers of the first meeting do get another one at `f64`.** Confidence: sure on the meeting, unsure on any effect.
- The first *interior* meeting differed in 3 of about 560,000 pairs (circle with spiric, and cubics). In the cubic pose I looked at, main's first is an `Undecided` meeting and head's is a `Crossing`.
- The body discloses this. Readers that take the first: `census/curved.rs` `interior_meeting`, `validate.rs` `met_contact`, and `boolean/reduce.rs` ~5764-5790, which returns the first event on a knot column.
- 466 topo rows gave the same result with head's order and with main's. I did not drive a body through `reduce.rs`.

**8. NOTE (code): where two arcs of one circle overlap at both ends by about 1.5 zeros' escalation, box and member list their `Along` point in different runs.** Confidence: unsure whether it matters.
- One case at ε 1e-9, main alike. The records agree, so nothing ties the two. `in_said_order`'s doc calls such a place "a value".

**9. NOTE: one two-line box answers where its member refuses, on a gap of 1.000000082788e-9 against a zero of 1e-9.** Confidence: likely.
- I take this for `f64` rounding at the threshold, not a fault. Main is alike.

## Claim by claim

1. **Box against members:** false for spirics (finding 1). It held for every line and conic pair drawn, apart from the refusing members in 4 and 9. Too few silent boxes to speak for splines (3 in all) or for spirics against anything else (1).
2. **`f64` as on main:** held over 3.64 million pairs, 2.40 million of them answered. Answers, places and refusals did not differ. Only the order did.
3. **`meet_with_route` and `one_edge`:** all 25 `one_edge` rows pass. By reading, the route handed over is what main's `run.recorded()` held. I made no box draw through `one_edge`.
4. **What came off the record:** a grep of crates, scripts, tools and CI found no production reader left behind. In sweep, `a_pins_gate_decides_over_a_box.rs:156` asserts that `OneCurve` is *absent*, which is now easier to pass (unsure). I did not run sweep or editor-core.
5. **Named rows:** every group in the body's table went red when I undid it, except as in finding 2.
6. **Cost:** 913 of 48,636 of main's silent boxes are left open (net). They stand on `OneCurve`, `Offset` and `StandsApart`, as the body says. No document or Boolean was measured.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Not Q8.

- **(matters most) Q3, sure:** finding 3. The one drawn row that stands for the whole contract has no floor on what it compared.
- **(matters most) Q5/Q6, sure:** findings 1, 4 and 5. The contract sentence is written wider than what was drawn, and its *Not yet* is narrower than the known gaps.
- **Q4, sure:** `census.rs:21018` rests a witness's soundness on "crossings before touches (held by `curve_pair::kind_rows`)". The order now comes from `Meeting::said_key`, which the comment does not name. Undoing the kind order turned `the_list_is_in_the_order_the_record_says_it` red, and I did not run `kind_rows` against that cut.
- **Q1, likely:** `said` and `by_either_way` both ask `MeetRead::Meets`, and both carry the `Meetings` out through a captured `Option` beside an `Answered<Met>`. One question is asked at two depths by the same pattern.
- **Q1/Q7, likely:** `meet_with_route` and `one_edge` each fill a mutable `Recorded` from inside a sealed closure. The route is set as a side effect in two layers, where a returned pair would show the flow.
- **Q2, sure:** `runs_along`'s doc now opens "Which way two spans that `met` so run along each other", which does not parse on first reading. That line is also over the file's width, as is one in `answer_rows.rs` (~341-343).
- **Q3, likely:** `a_part_that_may_be_none_is_left_open` computes two members and asserts on `members[0]` alone. It does not show that the members differ, which is why the box should be open.

## Ratings

- Idiom and structure: **4**
- Test quality: **3**. The rows are sharp where they aim, but the draw has no floor and two sites are not held.
- Honesty of docs: **4**. The body is candid and says what to attack. It loses a point for the unmarked gaps.

## What I ran

  - 165,669 boxes, one to three quantities boxed, set beside turns of the answer. Nearly all are `Interval`, with about 1% `Sym` in the main sweep.
  - Another 1,061 boxes of a spiric against itself.
  - The `f64` draws above.
  - ε 1.37e-12 was drawn at `f64` and over boxes for lines and conics, but not for all the spline and spiric pairs.
- **24 cuts by an environment switch** in a copy of the tree, against the rows of `answer_rows` and its neighbours. Two of them, `segnot` (finding 2) and the refusal's order (finding 6), also ran against all of `curve_pair` less the draw row.
- **topo's lib tests:** `one_edge`, `census::curved`, `validate::tests::two_` and the ladder rows pass whole. A wider run over census, validate and boolean was stopped by my time limit after 473 rows, all passing.

## What I did not

- No sweep, step-import or editor-core run, no document, no Boolean timing, no clippy, no gates.
- No body built through `reduce.rs`'s first event, and no box through `one_edge`.
- The shared-run sign on a refusal, and `Found::passes`'s "window's floor" arm, stayed green against 23 aimed rows. The wider run was stopped, so I do not know whether another row holds them.
- `Sym` boxes are thinly covered.


