# PR 12212, second review, at e3d400e3984c

**Verdict: NOT-MERGEABLE-AS-IS.** The proof looks sound: I found no false clearance, by deriving the lemma or by search. But it refuses a class of ordinary walls that main builds right in every operation, order and pose tried, and neither the body nor a row says so (MAJOR 1). Its answer also depends on the size of the body in metres (MAJOR 2).

Times UTC: 2026-12-29 23:46 to 2026-12-30 00:52. ε 1e-9 and release unless said. Probes: `crates/step-import/tests/review_12212/`, on `splice/review-12212-2`.

## MAJOR

**1. A wall whose chart's two directions meet at about 23° or less is refused; main builds it right.** `one_sheet.rs:236` (`lean = 2·zero/clear` = 0.2), asked at `:417-418`. sure. DEMONSTRATED.
Both `w` and `x` bisect the two tangents, so at a chart angle θ the smaller lean is sin(θ/2). It has to pass 0.2 whatever the cell, so no cutting helps. On a flat parallelogram 24° is shown and 23° is not. A loft's wall fails from a lean of about 66° from upright (2.2 to 1).
Two bodies, cut in two and put together, as drawn and turned (`cuts.rs`):

| body | main, cd1be3b16e | this head |
|---|---|---|
| three square sections lofted, leaning 2.6 to 1 (`c_loft_leans`) | both unions 8.0 = the whole; common part empty; l less r 2.8, its own volume; turned the same | all 8 refuse, `OneSheetUnshown(ComesNear)` |
| a prism with one spline wall, leaning 2.6 to 1 (`c_lean`) | both unions 1.275 = the whole; common part empty; l less r 0.51; turned the same | all 8 refuse, `Spent` after 2.2 s; at 1e-6 the unions refuse `ComesNear` |

The same prism leaning 2.0 to 1 is right on this head in all 8. The wall crosses nothing. The message says that "two parts of this one cross, or come within the tolerance of each other", which is false here. This is not one of the losses that the body states.

**2. The answer depends on the size in metres: a turn is compared with a length.** `one_sheet.rs:273-284`. sure. DEMONSTRATED on the proof alone.
`worst` gives a cell's turn (no unit) or its length (metres), each cell choosing for itself, and `most_x >= most_y` then compares the two. A torus of tube 0.3 on 1, as one rational net, is shown at 1 mm to 3 m and is `Spent` from 10 m up. Scaling ε along with it changes nothing. Dividing the length by 10 in that one line moves the limit from between 3 and 10 m to between 100 and 1000 m. DESIGN `[tolerance.epsilon]` rules out a hidden length scale. In the lofted pipe bends I tried it mostly costs time (0.09 s at 1 m, 1.2 s at 300 m), and one goes to `Spent` at 300 m. I have no Boolean that main answers and this loses for this cause.

**3. No row holds the lemma's second direction.** `one_sheet.rs:417-418`. sure. DEMONSTRATED.
With `x` dropped for both slopes, all of `one_sheet::rows` stay green, and the proof then clears 4 self-crossing nets of my `diagonal` probe (a cubic loop laid across the chart's diagonals). The unit as it stands refuses all 12 of those poses. So the half of the proof that covers opposite steps can be lost unseen.

## MINOR

**4. Walls that wind twice or more are `Spent`.** `one_sheet.rs:56`. sure. DEMONSTRATED on the proof. One of the four walls of a round bar along a coil (3 by 25 net, rational by cubic) is `Spent` at 2, 4, 6, 8 and 10 turns, and shown at 1, 3 and 5. The whole round wall on one net is `Spent` from 2 turns. A roll of 16 turns is `Spent` and one of 24 is shown. The body names only the roll. On main, the one cut of a 2-turn round spring that I tried refuses its unions for another reason, so no lost union is shown.

**5. The time limit is not what the comment and the body say.** `one_sheet.rs:52-56`: "about three seconds on the slowest net tried". sure. DEMONSTRATED. Work counts coefficients and not the degree. A 20 by 12 rational net took 2.1 s at degree 3, 3.5 at 5, 6.6 at 7 and 9.3 at 9, each ending `Spent`. An 8 by 8 cubic net at 100 times its size took 6.1 s. It is bounded, and nothing keeps the answer between the judgement, the fold step and a cut-in's re-entry, so an operation can pay it several times (by reading).

**6. `ComesNear` is said of surfaces of which it is false.** `boolean/mod.rs:7781`. sure. DEMONSTRATED. Besides finding 1:
- a crease that turns more than about 81° (the 1.3 at `one_sheet.rs:257`; 80° is shown, 82° is not);
- a closed net whose two end rows' weights differ by one factor (`closes`, `:485`). The teardrop is shown, and the same surface reparametrised is refused. So claim 2 fails for a reparametrisation too.

The importer refuses a face that a crease crosses, so I have no Boolean for the crease.

**7. Two seams at once are charged for one.** `one_sheet.rs:69-75` and `:236`. likely. BY-INSPECTION. A rectangle laid over both seams of a doubly closed net crosses two gaps of up to a zero, and the partner's net adds a third. The path is then bounded by 1.5 times the escalation, and not by it as the field's comment says. Nothing grosser than that can hide.

**8. A road beside the gate, already on record, is left out.** `merge_faces.rs:3860` (`pair_continues`). likely. BY-INSPECTION. It takes one carrier for a continuation with no question of the sheet. The open row `work/honeone/two-patches-of-a-spline-surface-that-crosses-itself-are-glued-as-one-carrier.md` says so, and also owes the glue's part, which this PR builds. The PR neither updates nor cites it.

## NOTE

**9.** These single mutants also leave `one_sheet::rows` green: `x` not asked of the `u` slopes, or of the `v` slopes; lean 0, and halved; the partner's zero not charged in the gap; the second piece over a `v` seam not read; `window` a row short; the sides' weights unread; the turn guard off; `rect_slopes` read over half the rectangle; `parted` trusting its guess; wide cells parted however they turn. The nine others go red. I showed a false clearance for none of the single ones, so some may be redundant. sure of the greens. DEMONSTRATED.

## The nine claims

1. **Sound: held, as far as I looked.** Lemma derived: with `S_u·w, S_v·w, S_u·x > 0 > S_v·x`, a step with both parts one way climbs `w` and an opposite one climbs `x`; the lean cone is convex, so coefficients suffice. The ratios are convex combinations over positive weights. A full-multiplicity knot can only crease, since a gap is refused at construction. Cleared nets: 133 random ones with weights to e^±4, none with a double point found. Never cleared: loops down to 1e-12, legs at or under 1e-8, Moebius bands of 1 and 3 half turns, corner touches, flat folds, weights to 1e6 a row. My search for the edge of clearing found too few edges to count.
2. **Pose: held. Size: broken** (2). **Parametrisation: broken** for end weights off by a factor (6). Turning, moving by 1e3 and 1e6, swapping u and v, reversing and affine knots changed no answer among the 15 shapes that finished; three (a steep rough sheet, a skewed square, a thin sheet) were cut off by time, the first after its turns and moves.
3. **Terminates: held. The stated cost: broken** (5). The operations' whole time against main was not compared as such.
4. **Every way in: held for the Boolean, by reading**: `decided_glue` is the one door, and folds in five orders refuse. `Interval` was read, not run. Splits glue nothing, by reading. The merge is beside the gate (8).
5. **Nothing else lost: broken** (1).
6. **`junction_of`: held where tried.** A flare, a neck and a straight on a cylinder, 36 operations, answer or refuse exactly as on main. No pose reaches the new line.
7. **Charges: held for one seam; short for two** (7). The direction is right.
8. **Rows go red: broken** (3, 9).
9. **Words: broken in part.** The losses, the cost and the message are wrong as above. The crossing pose's parts and volumes reproduce at the three ε, and all six operations refuse by name there.

## Style

Questions exercised: Q1 to Q7; Q8 for `one_sheet.rs`, `glue.rs` and the slope code in `nurbs.rs`. The three that matter most are marked **\***.

- **\* Q1, sure.** `nurbs.rs:1935` `cells_met` is a third copy of the walk in `read_rect_net` and `read_rect_jet`: the same `inside`, the same clip, the same double loop. It is written as a helper, and neither older copy uses it.
- **\* Q1, likely.** The question "does this surface have one sheet" now has three homes: `census::one_carrier::may_cross_itself`, `vtxfac::one_sheeted` and `one_sheet`. `injective.rs`'s *Monotone* arm certifies the same property of a rectangle by another lemma, and the new module does not say why that one was not used.
- **\* Q2, sure.** `one_sheet.rs:263-272`: ten lines defend the cutting rule and do not notice that it compares two units. The comment is longer than the rule.
- **Q7, sure.** Bare numbers steer the proof: 1.3, 0.25, 1.0, 800, 20 and 40. Only the first has a reason beside it, and "past a right angle" is not what it tests (a chord of 1.3 is 81°, from the cell's middle to its side).
- **Q5, sure.** `Asked::knots` provides for knots that are not single numbers (`:180`, `:222`). `NurbsSurface::new` refuses such knots (`net::carrier_knots`), so the branch is dead.
- **Q5, likely.** `Singular` is also returned where the surface has no brackets or a rectangle does not restrict. The message then says that the wall narrows to a point.
- **Q3, sure.** "A round wall is shown however long it is" varies the length at radius 1 only, so it cannot see finding 2. Asking the rows scaled, as they are asked turned, would.
- **Q6, likely.** The body's comparison tables and the 58 pairs have no register that takes them again, and the body does not say why not.
- **Q7, unsure.** `HALVINGS` running out answers `ComesNear` and `WORK` running out answers `Spent`. Both mean "not shown", and which one a wall meets depends on its net and on ε (finding 1's prism gives `Spent` at 1e-9 and `ComesNear` at 1e-6).

## Ran, and not

Ran: release builds of this head and of main cd1be3b16e with the same probes; the proof alone in a small crate, with 23 mutants on the unit's rows and 12 on my nets; the pose and its folds at 1e-6, 1e-9 and 1.37e-12; every spline wall of the tree's STEP files asked (29 files; only the two crossed legs and the two domes are not shown); a U prism against areas from shapely, 12 of 12 right.

Not run: the unit's own step-import rows, the crates' test sets, clippy and the gates; `Interval` Booleans; the body's four comparison tables and its 58 pairs; torn-off prisms of a loop, a lap, a teardrop and a crease, which the importer refuses; SECTARMS's lapped net. The 2-turn square spring was stopped before its unions on both builds. My dish probe turned its own box out of the session box and stopped, so it says nothing.
