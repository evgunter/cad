# Decisions of the orchestrator

No MAJOR, so this is the unit's only review (the protocol's rule 2). One fix pass; the lane runs this reviewer's draws on the fixed head, and the orchestrator reads the whole delta, because M4 and M6 change how a polish is chosen.

1. **M4 and M6 are one fault, and are cured by one form.** TAKEN. "The found place is one place" is ONE question with two attempts: the polish across the knot, and the polish held to the leg. Either that shows it answers; where neither does, both attempts' open readings stand. There is one verdict on the record and it does not say which attempt gave it. So a reach that is bounded no longer keeps the leg-held polish from being tried (M4), and no box chooses one polish while a member stands on the other (M6). The `step` that always drops its readings goes. The lane's own proposal (`Wanting::reading` in place of the `step`) is half of this; do the whole.
   Held to: the reviewer's 204 boxes and the lane's 80, whole records at the corners, the middle and at random: no box answers where a member refuses, and no sign is opposite. An open reading elsewhere does not excuse one.
2. **M1.** TAKEN: a row for each of the three terms, each seen red without it. For `apart` and the bend, a unit row on the bound itself will do.
3. **M2.** TAKEN. The lane's cure of `strayed` (8be9b6d3bbe: the chord bound with the jump in it) goes in with this pass and closes the P2 row, with a row for one of the 8. The reviewer's four smooth sets are then taken again. What is still lost is traced (≤ 30 min), and stands in the body and in a P2 row with its band.
4. **M3.** TAKEN as said: main was right there by luck, and refuses the same line at any other corner. The body says so with the 36 readings, and a P2 row holds it.
5. **M5.** TAKEN: the words, and the row takes the offsets 0.1, 1, 3, 10 and 20 on both sides at the bends that the doc claims. What is claimed is what holds at all of them.
6. **N1.** TAKEN: the premise is what an edge's certificate holds (the ends within two zeros), said where the proof uses it. If `span` in `curve_pair::plane` can ask the ends' distance once, in ten lines, it does; else a P2 row with the two draws. The one wrong answer that this PR gives is there, so the body names it.
7. **N2, N3.** A sentence each in the body. **N4.** By reading, one line: can a polish go past a whole turn? If it can, it is held or refused.
8. **Style.** TAKEN: the onecopy row and `placed`'s doc (the old premise about a crease); the choice of the polish as a function of its own; `in_order` once; `at_one_place`'s wrap; the rule across a full knot stated in one place, with the others naming it. The assertion in `turns_near` is the author's choice.
9. **The body's table**: "the seam is no crease" reds three rows.

**After the fix pass**: both parties' draws again, both ways; new rows at the three ε with their times alone; main merged; `geom-brep` whole, `profile` and `topo` fast. Then the frozen sha.

# The report

# Review of PR 11931 at 9be71349dd7 (full: claims and style)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. The bound and the found-meeting proof hold, by my own derivation and in numbers. On clean input I found no answer that is newly wrong. The fixes are to rows and to the record: three terms of the bound that no row holds, and losses that the body and the P2 row understate.

Probes are on `review/endless-seam` at 087c11a178: `walk/rv_rows.rs`, and `probe/endless-seam/` with a README and `faults.diff`. Draw ids replay with `RV_ID`, `RV_Z`, `RV_MODE`, `RV_SMOOTH`.

## MINOR

**M1. Three terms of the bound can be taken out with no row red.** DEMONSTRATED, sure. I ran `joint_rows`, `placed_rows`, `walk::tests`, `member_rows` and `found_meeting_rows` (116 rows), one fault at a time. All 116 stay green with each of these:
- `turns_near`'s reach not widened by the way to the knot;
- `apart` read as zero;
- `J·reach + δ` left out of the bend.

The first makes the bound false. On a polyline with corners at 1 and 2, `u` = 1.5, reach 0.55, it returns J = 0.0996 and leaves the second corner out. `rv_two` is that case: 0 bad on the head, 7 with the fault. My bounds hunt did not catch any of the three either, so for `apart` and the bend I show only that no row holds them, not that a wrong answer follows.

**M2. Smooth loops lose more right answers than the body and the P2 row say.** DEMONSTRATED, sure. Both say 8 of 6,000, all leaning by 1e-4, at 1e-9. My smooth loops (bend 0, half of them rational) against a line, a circle's arc or an ellipse's arc, and against a second smooth loop. Counted: right on main and refused here.

| | ε | readings | lost | greatest lean lost |
|---|---|---|---|---|
| against a line or an arc | 1e-9 | 6,000 | 2 | 0.013 |
| the same | 1e-6 | 6,000 | 76 | 0.34 |
| two loops | 1e-9 | 6,000 | 2 | 0.014 |
| the same | 1e-6 | 6,000 | 34 | 0.24 |

Examples: 220000123 (mode 4, 1e-6, lean 0.34) and 240000090 (mode 2, 1e-6). The losses listed end on an escalation, with two meetings to find. I did not trace them to `strayed`, the cause that the P2 row gives. The trade is good all the same: 1,586, 1,116, 2,546 and 1,694 readings gained in those four sets. The P2 row's title ("at 1e-4"), its count and its "Closes when" need the coarse band.

**M3. A line through a corner at the seam was answered on main and now refuses, and the body does not say so.** DEMONSTRATED, sure. A closed square, seam at the corner, a line through that corner at six angles, degree 1 to 3, both orders: main lists one meeting in all 36 readings, the head refuses all 36. With the seam at the next corner both trees refuse. So this is now consistent, and main was right by luck, but it is a loss. The body's table has only the corners that stand 1.5 to 8 zeros off. It is most of what my drawn corners lost.

**M4. "None that main answered refused" does not hold for creased open splines in space.** DEMONSTRATED, sure of the draws, likely of the cause. Draws 20001666 and 20001999 (1e-9, both orders): bends of 0.39 and 0.45, the other curve passing 30 zeros off across the plane. Main says no meeting, which is right. The head escalates on `MeetRead::Window`. Likely cause: the polish across the knot is taken because its window bounds a *reach*, but the jump in the bend leaves that window's floor in the band. The leg-held polish, which main reads, is then never tried. 4 of 26,000 readings.

**M5. What a joint bears is overstated.** DEMONSTRATED, sure. "Met once while it bends by 0.39" is so only with the line exactly on the joint. At lean 1 and a bend of 0.35:
- off by 0, 3 or 20 zeros it answers;
- off by 0.1, 1 or 10 zeros on the second leg's side it refuses.

At bends of 0.42 to 0.58 it answers 0.1 zeros to one side and refuses at 0. The sine is that of whichever leg the rounding leaves the pair on. The row tests 0.39 at offset 0 alone, and its other offsets only to a bend of 0.1.

**M6. At that threshold a box answers where a member refuses, and records the opposite sign.** DEMONSTRATED, sure. 6 of 101 boxes drawn about the bound, and 1 of 103 drawn at large. The box lists one meeting and a member refuses on `PolishRead::Placed`; in three of the six the box records `Placed:Positive`. Examples: seed 31, boxes 11 and 30 (`RV_KNIFE=1`). The box's answer is true of every member, since each does cross once. In all 204 boxes some reading was open, so none would certify. That openness is all that keeps this harmless.

## NOTE

- **N1. "Its two ends lie apart by rounding" is enforced nowhere.** DEMONSTRATED, sure. `Span::endless` asks nothing, and `curve_pair::plane`'s `span` admits ends up to the escalation apart. With the ends 3.9 and 9.5 zeros apart, two draws (130002594, 70001475) answer over a place in the band's gap; main refuses the second. By reading, an edge's certificate holds the ends within two zeros. The proof's `e + 2δ` is honest, but the word "rounding" is not a premise that anything holds.
- **N2. The gain at a full knot *inside* a spline reaches no finished body.** BY-INSPECTION, likely. Tier 3 refuses `CreasedCurve` by the knot's multiplicity, smooth or not. The onecopy row says so; the body does not.
- **N3. The STEP edge that is a whole marched loop: not built.** I read `opened` and agree that it is the way in.
- **N4. A polish more than a turn past the seam.** BY-INSPECTION, unsure. `round` moves by one turn only, and `Leg::run` would then hold the polish off the spline. 1,602 readings of loops of 15 to 3,000 zeros never reached it.

## The claims

1. **The bound: holds.** Same formula by my derivation, and the code's `2μ` scaling is right. 4,386 drawn joints, most with a knot on both curves: 1,189 closest-pair bounds (654 with a jump past 0.01) and 1,801 windows with 31,570 pairs. None outside. The tightest was 0.97 of the bound and 1.00 of the reach.
2. **The six steps: hold**, with a knot on both curves too, since the jumps add. Two knots of one curve have no bound. The longest way was 0.96 e. `D′` before the knot is covered, as `J` is charged from either side.
3. **`turns_near`: not broken.** Any knot it takes covers the reach on both sides, by argument and by `rv_two`.
4. **The choice of polish: see M6.** Not on the record, as claimed.
5. **The seam: no meeting named twice, at neither end or off the span**, in about 18,900 readings held to a truth of their own (tiny loops, two loops, ends apart, reversed parameters), but for N1.
6. **The other callers: right by reading.** A corner that touches and turns back has a sine no greater than `J`, so no window is proved and it cannot read `Crossing`.
7. **37,000 draws on both trees, both orders** (1e-9, 1e-6, 1.37e-12): 16,642 readings gained, 1,994 lost. I held those that differ to the truth, all but about 340 readings of the 1.37e-12 set, where time ran out. The only wrong gain is N1's draw. Of the lost, at least 1,220 were wrong on main. Where both trees agree I did not check the truth here.
8. See N2 and N3.
9. **All seven of the body's faults planted again: all red.** Its table is stale by one: "the seam is no crease" now reds 3 rows, not 2. My own: the reach and `apart` (M1); `round` left out and the way over the seam left out of `window_span` each red 1.

## Against the tracker row

The first two "Done when" items are met. The third is met but for the STEP edge, which the body says. The jump as a term goes past the row's cure, and is disclosed. M2 and M3 are silent.

## Scores

- **Idiom and structure: 4.** One rule for the seam and an inside knot, `Turns` passed whole.
- **Test quality: 3.** The rows bite on seven faults, but M1 and M5.
- **Honesty of docs and comments: 3.** The proofs are exact and the limits are mostly stated; M2 to M5 are where the numbers claim more than was drawn.

## Style

Exercised: Q1, Q2, Q3, Q4, Q6, Q7, Q8. Q5 only for the walk's module docs. The first two matter most.

- **Q4, sure.** The onecopy row's body still says that across a crease "there is none" and that a crossing within `2e` refuses "whatever its angle"; only its last paragraph corrects that. `placed`'s doc (`walk.rs`, "or a crease") has the same old premise.
- **Q7, likely.** `walked`'s closure now holds three polishes, a window and the choice between them inline, and the window is computed again in `read_polished`. `past` names two unrelated things a few lines apart. I would have made it a function of its own.
- **Q1, sure.** The closure `in_order` is written twice, word for word: `but_at_the_seam` and `Leg::holds` (`walk.rs:333`, `:686`).
- **Q1, likely.** The rule across a full knot is stated in `pose`'s docs (twice), `walk`'s docs, `Turns`, `Along::beside` and `turns_near`. They agree today.
- **Q2, likely.** "One point to rounding" is an invariant in prose alone (N1).
- **Q7, unsure.** `turns_near` returns the first knot that is bounded, and why no other can be meant is in the doc only. An assertion in debug builds would say it.
- **Q8, sure.** `at_one_place`'s doc has a 123-column line that was not wrapped again.

## Ran and read

- **Ran:** `geom-brep`'s whole lib test binary (4,030 rows, slow ones included), built from the head with the fault switch off. `curve_pair` is 751 of 752, as the body says. 7 red in all, each found by name in `work/` as known before this PR; I did not run main's: `two_arc_held_ellipses_through_one_point_meet`, `an_end_at_the_gaps_edge_inside_the_zero_keeps_its_meeting`, `a_carried_rim_arc_certifies_at_rest_and_refuses_once_a_surface_stands_off_it`, `the_stand_off_is_decided_on_the_runs_band`, `a_rim_within_eps_of_its_partner_certifies_on_either_side`, `a_cone_sections_form_stays_within_its_bound`, `the_closed_forms_answer_where_the_enclosure_alone_refuses`.
- **Only read:** the callers in `topo`, `profile` and `step-import`, `pose`'s own polish, `own_meeting`. Not run: `tests/all.rs`, other crates, clippy, the doc gate, the author's own drawn sets.
- **Limits:** my truth misses two crossings that fall in one sampling cell. I read each such case by hand or gave the truth the listed places; the ones left had gaps of about 1e-16 at two distinct points.
