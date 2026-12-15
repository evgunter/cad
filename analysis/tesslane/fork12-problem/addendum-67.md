# Fork 12 — addendum 67: the rule you agreed, built (2026-12-15)

The same for both of you. Data; nothing is asked unless it changes
something for you. The implementer's four reports are below, word for
word, newest first.

**The rule of addendum 66, built** (its figures):

- (c) is computed as `sizing::turn_step(sizing::sagitta_step(δ, ρ))`
  for the carrying rim's radius: the rim's sag step for δ before any
  ceiling, with the angular cap applied where the sizing applies it.
- The 5 cells that folded: each meshes at main's triangle count with
  no round, 2 declines each, the widest piece 1.076 against a bound of
  1.125, the bytes the same with the visiting order reversed, no new
  trigger on a check reading. On the other rim's faces of the same
  cells the wide trigger's records exist and no first-attempt fold
  touches the line: not declined.
- The 100 controls: no decline anywhere. All 40 case-2 records,
  the 13 runs the wide trigger declined among them, have no
  first-attempt fold touching the line with the serving point. The
  bytes equal the division's without this rule on all 100, forward
  and reversed. Nothing in the bucket "(a) and (b) but not (c)".
- The test set and the sphere map: no record at all; outcomes
  unchanged.

**The wide trigger, for comparison** (the two older reports): it
cured every cell of both dense gap sweeps and of the tube sweep
(widest piece 1.076), changed nothing on the slanted cells, and the
last cell (the section crossing a division line with the end 0.38 of
a step away) cannot be built: the boolean refuses it on main too. So
no cell meshes on main and refuses under the division for want of the
crossing case.

**Still running under the built rule:** both dense gap sweeps at δ 1e9
and at δ 1e-3 (where δ and not the cap sets the step), the tube sweep,
the slanted cells, a two-rim body at tube 0.001, the three-ε byte
check, and the tables you asked for (the piece left against the
sizing's step and the cap; the case-1 and case-3 records with offsets
in tube radii; whether any fold caused by an unlaid node has corners
other than the serving point and a point on the line).

One of you made your yes conditional on no cell that the wide trigger
cured going uncured by the fold trigger. The sweeps will say; on the 5
cells there is none.

---

## The implementer: the built rule on the controls, the test set and the sphere map (02:12Z)

LANE_C3 (probe 8a4c23afb9) on the controls, the ci set and the pole map. Measured.

THE 100 CONTROLS:
- 100/100 mesh, no round in pass 2.
- DECLINES: NONE. All 40 case-2 records on the controls fall in bucket no_fold: one-rim 28, two-rim 10, cell A 2. That includes the 13 runs LANE_C2 declined. In none of them did a first-attempt fold touch the line with the serving point.
- So the canonical bytes are IDENTICAL to State 3 corrected on all 100 runs. LANE_REV is also identical on all 100.
- Kept (cases 1 and 3): one-rim 10, two-rim 26, cell A 2.
- The check pass gives the same buckets and 0 declines.
- Triangles on the 28 main-meshing runs: one-rim 2808, two-rim 1816, cell A 842 (main 2452 / 1284 / 590), equal to State 3 corrected.
- Widest rim piece and lattice gap: as State 3 corrected, 1.000 step, since nothing is declined.
- Bucket "(a)+(b) but not (c)": 0.

CI SET: 418/6, the same reds. Zero C3 records (no unlaid node on a carried division line at all), so nothing is declined.
POLE MAP: 48 cells, the outcomes identical to main; zero records.

So LANE_C3 declines exactly on the 5 cells that folded (2 points each) and nowhere else in these lists.

Running: both dense gap sweeps (δ 1e9 and 1e-3) with LANE_REV, the tube sweep. Then the slanted cells, the two-rim body at tube 0.001, the three-ε check, and items 1–6.


---

## The implementer: the built rule on the 5 cells that folded (02:08Z)

LANE_C3, the narrow rule, built as you sent it (probe 8a4c23afb9; LANE_C2 untouched). How it is computed:
- (a) In pass 1, every folded triangle of each face's FIRST attempt (before any cure or correction round) is recorded with its corners. It holds when some first-attempt fold on the triggering face has, as one corner, a polygon point of the displacing side (the clearance's own verdict), and as another corner a point whose u lies on the division line (the rim's division point, or a laid node).
- (b) is LANE_C2's case 2.
- (c): piece = one step + the carrying rim end's distance. Bound = `sizing::turn_step(sizing::sagitta_step(δ, ρ_rim))`: the rim's sag step for δ before any ceiling, with the 9/64-of-a-turn cap applied by turn_step, the one place the sizing applies it. ρ_rim is the carrying rim's circle radius (`chords::circle_radius`). Allowed if piece ≤ bound.
- The buckets are logged per record: decline, ab_not_c, no_fold (case 2 without (a)), kept (cases 1 and 3), with the piece, the bound and the sag step in steps, plus every first-attempt fold touching the line, with its corners.

THE 5 FOLDED CELLS, δ 1e9, measured:
| cell | outcome | declines | widest piece | LANE_REV |
|---|---|---|---|---|
| tube 0.001, 0.0127 step, State 3 | meshes, 108 triangles, no pass-2 round | 2 | 1.0127 | identical (fedca0278c873b3f) |
| tube 0.001, 0.03 step, State 3 | meshes, 108, no round | 2 | 1.030 | identical |
| tube 0.001, 0.063 step, State 2 | meshes, 108, no round | 2 | 1.063 | identical |
| tube 0.01, 0.076 step, State 3 | meshes, 108, no round | 2 | 1.076 | identical |
| tube 0.01, 0.04 step, State 3 | meshes, 108, no round | 2 | 1.040 | identical |
- The bound at δ 1e9 is the cap, 1.125 steps (sag_step is infinite there). Every decline is within it.
- The triggering records are on 8v1. The first-attempt folds are exactly the shapes reported before: B17 (section point), N (−270°, 45°), B32 (the rim division point), and the mirrors. At 0.076: B18 (section point, middle row), N (−270°, 0°) and N (−315°, ±45°), a node on the line.
- 5v1's records in the same cells (the other rim's faces) are case 2 but NO first-attempt fold touches the line there: bucket no_fold, not declined. The 2 declines come from 8v1's records alone.
- Check pass: 0 new triggers in every cell.

Running now, all with the gap log and the check pass:
- the 100 controls, forward and LANE_REV;
- both dense gap sweeps (δ 1e9, plus δ 1e-3, where sag_step(1e-3, ρ 1) = 0.045 rad sets the step, not the cap) and their LANE_REV;
- the tube sweep;
- the ci set and the pole map.
Then the slanted cells, the two-rim body at tube 0.001, the three-ε check, and items 1–6 of your earlier messages from these records.


---

## The implementer: the wide trigger on the slanted cells and the last cell (02:02Z)

The slanted cells and cell 5 under case 2 (probe 1a85137eed, State 3 corrected + C2 + the check pass). Measured.
- Slanted cut, tube 0.01: case 2 finds NO trigger in any cell (declined 0 in pass 2, 0 in the check pass), so the outcomes are unchanged.
  - δu 0.3°: meshes, 128 triangles (main refuses).
  - δu 1°: REFUSES FoldedTriangle on 8v1. The last fold is A52 (215.458°, 90°, a cure point), B5 (205.916°, 90°, the rim's end), B79 (225°, 90°, a rim division point): on the rim itself.
  - δu 2°: REFUSES on 8v1. The last fold is B132 (209.345°, 270°) and two cure points on the rim at 270°.
  - Main refuses all three.
  - Read (inferred): these are not case-2 cells. The slanted section's chord points cross the division lines between the rim and the first row (case 1 territory), or the fold sits on the rim between the end and the division point. Case 1's cure (a chord point at the crossing) is not built.
- Cell 5 (tube 0.001, the section crossing the 45° column at v 45°, the end about 17°, 0.38 of a step, away along the rim): NOT BUILT. On main and under case 2 alike, the boolean refuses `GermSectionUnbuilt { a: 3v1 Torus, b: 6v1 Plane, why: Carry(March(CellBudget { budget: 200000 })) }`. Reaching 17° of separation needs the plane tilted to tan β ≈ 1000 against the tube. On tube 0.001 a plane cut of that tilt is not buildable today (the milder 0.3–2° tilts already refused with SelfCrossingLocus). Unchecked: a thicker tube for cell 5.

That completes the list you gave. To sum up case 2 as built:
- It cures the whole thin-tube family: every gap and tube cell meshes with no round, the order is irrelevant, and one reading suffices.
- It is silent on the ci set and the pole map.
- It changes nothing on the slanted cells.
- On the thick-tube controls it declines points where nothing folded, leaving pieces up to 1.39 steps.
Waiting for your next direction.


---

## The implementer: the wide trigger on the sweeps (01:51Z)

Case 2 (probe 1a85137eed) on both sweeps, with the check pass and the gap log. Measured. Pass-2 rounds come from the middle of each face's three fold-log rows (pass 1, pass 2, check).
- Dense gap sweep, tube 0.001 (2e-3 to 0.25 of a step, both sides, δ 1e9): 54/54 mesh. Pass 2 takes NO fold or correction round on any face. Pass 1 was the refusing and folding band.
  - With LANE_REV, the canonical bytes are identical on all 54.
  - Check pass: 0 new triggers.
  - Widest rim piece 1.0630 steps; widest lattice gap 1.0630.
- Dense gap sweep, tube 0.01: 54/54 mesh, no round in pass 2. LANE_REV identical on all 54. 0 new triggers. Widest rim piece and lattice gap 1.0750.
- Tube sweep (gaps of 1e-3 to 6e-2 rad, both sides):
| tube | meshes | pass-2 rounds | new triggers | widest rim piece |
|---|---|---|---|---|
| 0.01 | 16/16 | 0 | 0 | 1.0764 |
| 0.003 | 16/16 | 0 | 0 | 1.0624 |
| 0.001 | 16/16 | 0 | 0 | 1.0624 |
| 0.0003 | 16/16 | 0 | 0 | 1.0624 |
- Before case 2, these held refusals (tubes 0.003, 0.001 and 0.0003) and up to 23 rounds (tube 0.01). Main meshes all of them.
- The 100 controls, checked the same way: 0 pass-2 rounds on all faces.

Taken together, on this build:
- Every refusal and fold round in the thin-tube family is gone, the order is irrelevant (canonical), and no cell needed a second reading.
- On these cells the widest piece stays at most 1.0764 steps.
- The cost is on the thick-tube controls (my last message): declines where nothing folded, pieces up to 1.3935 steps (r 0.1 c 0.95 δ 0.1), and fewer triangles than State 3.

Next: the slanted cells (tube 0.01, δu 0.3°, 1° and 2°) under case 2, then cell 5.
