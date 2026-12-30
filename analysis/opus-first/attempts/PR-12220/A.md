# Review of PR 12220 at a2e317bab5e

**Verdict: APPROVE-WITH-FIXES.** At `f64` I found no pair answered otherwise than on main. Every undone fault from the body that I tried turns its row red. For lines, circles and ellipses the cures hold in my draws too. But claim 1 is false for spirics: a whole kind was left out of the draw, and neither the module docs nor the body says so. The body's account of the members that still refuse is also wrong in kind. Neither is a regression, since main answers alike in both. Finding 1 needs the reading left open, or an open row plus a *Not yet* beside the rule. Finding 2 needs the row and the body corrected.

## Findings

**1. MAJOR (code, contract). A box of two spirics apart, or end to end, says in silence that they are not one curve, where a member says they are.**
- **Where:** `crates/geom-brep/src/curve_pair/walk.rs:2644` rests `one.wanting` only `if met.is_err()`. The reading is left with nothing at `one_spiric.rs:97`.
- **What it breaks:** the rule at `curve_pair.rs:67`, and its first bullet at 76. That bullet speaks of "two spans that part, or lie end to end", and names only `one_curve_left_open` and `one_line_left_open`. Neither is ever asked of spirics.
- **Failing input (ε 1e-9):**
  - One oval: ring major 2, minor 1, offset 0.25, span [0, 0.5].
  - Its copy: span [1.5, 2.0], moved by `p` in [0, 3e-8] along the first one's tangent at parameter 0.
  - The box answers `shared: None`, no points, nothing open, record `Meets:Negative`.
  - The member `p = 0` answers `Some(Same)`, record `Meets:Positive, Alike:Positive, Whole:Positive`.
- **How often:** all 10 aimed poses of this shape did it (five boxed quantities, each way round), at `Interval` and again at `Sym`.
- **Drawn boxes, at `Interval`:**

| ε | silent boxes | hold a member that differs |
|---|---|---|
| 1e-9 | 35 (first draw) | 3 |
| 1e-9 | 0 and 13 (later draws) | 0 |
| 1e-6 | 12, 15 and 25 | 1, 0 and 1 |
| 1.37e-12 | 7 | 2 |

- **End to end too:** one of the 1e-6 hits shares a vertex. The box says `None ["STe"]`, the member `Some(Same) ["STe"]`.
- **The middle can agree with the box.** In a drawn case at ε 1e-9 the box, its lower edge and its middle say `None`, and the upper edge says `Some(Opposite)`. Comparing with the middle catches nothing there.
- **Who branches on `shared` (by reading; I drove no body):** `curve_face.rs:795-810` and `topo/src/loop_crossing.rs` (`edge_meets_itself`, `pair`).
- **Main:** the same answers. The `shared` fault is the one the PR cures for conics and lines.

**2. MINOR (doc, contract). The members that refuse under an answering box of two lines are not as described.**
- **Where:** `work/attempts/a-short-edge-beside-a-leaning-line-is-refused-where-its-box-answers.md`, and "Members that refuse" in the body.
- **What they say:** the short line is "some eight zeros long", "the box is right in each: the edges do not meet", and the member refuses for nothing.
- **What I found:** 9 such boxes of 139,501 silent ones (2 of 63,111 at ε 1e-9, 7 of 76,390 at 1e-6), and more in shorter draws. **In 6 of the 9 the box says that the edges meet**, 4 of those also with a place taken in. The short line is about 130 to 1,760 zeros long, and up to 2,260 in the shorter draws. Members refuse on `EdgePairPose::Offset` in the band, with margins of about 1.0 to 1.7 zeros in the cases that meet.
- **The middle can answer.** In two of the 1e-6 cases that meet, the box, its lower edge and its middle all say `["Toe"] took ["oSe"]`, and the upper edge refuses. By the row's own reasoning such a leaf could certify over a value that does not build.
- **Failing input (ε 1e-9):**
  - The first line lies along x, from -3.436e-6 to 0.20284.
  - The second is at (-2.5237e-9, 6.8078e-10, 0), yaw -1.05992e-6, stop 1.2160e-8. Its start vertex is stated (3.03e-10, 4.34e-10, -7.21e-10) off its carrier.
  - Its start is boxed in [-9.451818139586701e-4, -9.451813619710721e-4].
  - The box and its lower edge answer. The middle and the upper edge refuse.
- **Not all are the row's mechanism.** In 7 of the 9, one end is stated off its carrier by under a zero, as a body's edge may be. The other 2 have no such vertex, and refuse as `Unsettled::Meter`.
- Demonstrated at `Interval`. At `Sym`, 6 of the 7 cases at 1e-6 and the input above answer alike. **Main:** alike on the input above; I did not replay the 1e-6 cases there.

**3. MINOR (test-gap). The spiric rows stand on the failing pose and pass.**
- **Where:** `one_spiric_rows.rs:230` and `:240`.
- They box a lift over 0.5 to 1.5 zeros with the spans apart, which is finding 1's pose. They compare the number of meetings and not `shared`.
- The PR edited both rows, to read off `meet_with_route`, and left that comparison out. By reading, with finding 1 demonstrated by my own run.

**4. MINOR (doc). A tracker row closes wider than the cure.**
- **Where:** `work/attempts/a-box-says-that-two-spans-apart-are-not-one-curve-where-a-member-says-they-are.md`.
- Its title is of arcs, and its two listed sites are cured. The promise in `curve_pair.rs:76` that replaces it is of all spans, and nothing open now records the spirics.
- The body's last draw is of "every kind of pair", with none that differs. Its tables hold no spirics.

**5. NOTE (doc). The rule's *Not yet* is short.**
- `curve_pair.rs:83` lists the conics' touch, and not the lines' row that this PR files.
- Nor does it list `MeetRead::EndOff`. A silent box can hold members refused there. `plane.rs` (`InPlane::span`) says so in its own *Not yet*, which links no tracker row.
- My sketch draws met many `EndOff` refusals, on main too. Their input states a shared vertex off a carrier by up to some bands, so I count none as a fault.

**6. NOTE (code). A member can leave an escalation where its box leaves none, with one answer and one set of verdicts.**
- In a sketch plane with a shared vertex, a member leaves `MeetRead::Same` in the band beside its answer, and the box is silent. At ε 1e-9: 49 of 1,162 silent line–circle boxes, 7 of 1,166 line–ellipse.
- For two lines it is `SpanRead::EndChord`, and rare.
- I found no reader that this harms. Main is alike on the case I replayed. It does strain "leaves the record that each leaves".

**7. NOTE (cost). Two lines of a sketch that bend at a shared vertex are left open over any box that holds the straight position.**
- For (0,0)–(1,0)–(2,y) with y boxed ±1e-8 up to ±0.3, main answers `["TSe"]` with nothing open. This head gives the same answer with `EdgePairPose::Offset` open, at `Interval` and at `Sym`.
- The PR's rule owes this, since a member may read the two lines as one.
- **It looks bounded today, by reading.** Profile validation reads line pairs by its own closed forms, and most topo readers go through the unlogged door.
- **Share of boxes that stay silent at ε 1e-9, main then here:** sketch line pairs 54% to 47%, a sketch line and its moved copy 78% to 65%. The other kinds move by about three points at most.
- The body's "nearly all of it is two arcs that may be one curve" does not hold for my mix.

**8. NOTE (test-gap). The drawn row can pass without testing a box.**
- **Where:** `answer_rows.rs:589`.
- A box that is open or refuses is skipped by `continue`, and nothing asserts that any draw was silent.
- The file's band is a constant 1e-9 (`Z`, line 39). So the body's runs of geom-brep at 1e-6 and 1.37e-12 mostly repeat 1e-9 for these rows.

## The six claims

| Claim | Result |
|---|---|
| 1. A silent box answers as its members | **Falsified** for spirics (1), and for refusals beyond those described (2). Held in every draw of lines, circles, ellipses and splines for members that differ. |
| 2. `f64` as on main but for order | Held. 45,000 pairs at 1e-9 (18 families, space and sketch), 22,500 at each of 1e-6 and 1.37e-12 in space, and 480 with splines and spirics. Answers, faults and places are equal. The one difference is that a refusal on no margin now leaves something open. |
| 3. `meet_with_route`, `one_edge` | Held. 6,000 drawn corners of circles, ellipses and cubics at each ε: every answer and count of escalations equals main's, at the point and over the box. No `Shown` box has a member that is not, and no closed `Not` has one that is. Spirics were not in this draw. |
| 4. What came off the record | Found nothing owed, by search and reading. A refusal keeps its own cause. Escalations now filed under `Meets` have words in `decision_words`. |
| 5. Rows go red | Held for all 12 faults of the body's table that I undid by an environment switch, each at its site. |
| 6. Cost | Only the pair-level figures in 7. No document or Boolean was compared. |

## Ratings

- Idiom and structure: 4
- Test quality: 4
- Honesty of docs: 3 (the limits are stated openly, but 1, 2 and 4 say more than was shown)

## Style

Exercised: Q1, Q3, Q4, Q5, Q6, Q8. Not Q2 or Q7 as separate passes. The first two matter most.

- **`one_spiric.rs:76` (Q4), sure.** `WALKED` says that the walk "finds what the two ovals share or refuses for want of it". That was the argument for leaving nothing. The new rule makes `shared` part of the answer, and the walk answers `None` there without refusing. The sentence is now false, and it is the reason given at the reader's door. The class is any one-sided `why` written when only the meetings were owed.
- **`curve_pair.rs:76-77` (Q5), sure.** The bullet promises for "two spans" what two functions do for conics and lines. A reader who searches for the rule finds no sign that spirics are outside it.
- **`curve_pair.rs:83` (Q6), sure.** One of the two rows filed for members that refuse is marked beside the rule and the other is not. The project's convention asks for the mark.
- **`one_spiric_rows.rs:230`, `answer_rows.rs:589` (Q3), sure.** One row compares less than its subject now says. The other can pass with nothing tested. See 3 and 8.
- **`answer_rows.rs:68` (Q1), likely.** `spelled` and `heard` restate the answer beside `Meetings::says`, on purpose, so that the record is checked by something else. Unlike `says`, `spelled` does not destructure `Meetings`, so a new field would be left out of the check in silence.
- **`curve_face.rs`, doc of `boundary` (Q8), unsure.** It promises the first meeting in the walk's order. Within one edge that is now the order said. The words still pass, but the reader is not told that crossings come before touches.

## What I ran

- Box-against-member draws at the three ε, mostly at `Interval`. At `Sym`: the aimed spiric poses, the replays, and lines.
- Undone faults, by a switch in a copy of the tree: `answer_rows` and `found_meeting_rows` for each, and `either_way_rows` for the square planes. With `one_edge` reading the record in place of the route, two of the five `one_edge_rows` go red.
- 187 topo unit rows (carrier crossing, slit, loop crossing, curved census, overlap, face boundary): all pass on both sides.
- **Discarded as faults of my harness:** some apparent spline differences, where a reversed spline was given a span off its knots, and some "refusals" where the member's radius was negative. With valid spans the splines were clean, but few: 136 silent boxes in the last draws.

## What I did not reach

- No Boolean or document was driven to compare certification, and none for finding 1.
- **Callers that take the first meeting were read and not driven on a pose that turns on order.** `curve_face::boundary` and `loop_crossing::pair` now see a crossing before a touch. I expect the same body, since the sweep reads the fragments again, but I did not show it.
- Not read: `ring_path.rs`, `section_loops.rs`, `screw_turns.rs`, `stacking.rs`, `singularity.rs`.
- Circle and ellipse draws at `Sym` were too slow to be worth much. Spiric counts are small everywhere.
- sweep's and editor-core's tests were not run.


