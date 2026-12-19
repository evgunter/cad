Designer A, corner fork, round 17 (d4f3e94efef; lane 17c48b9af95). Nothing run.

## For Ev

**1. The verdict under (a) and (b): (i), with one qualification (likely).**
- **The revolved ball's true answer is "holds".** A verdict on a body that does hold cannot show a corrupted extent; only a body that crosses can. So the verdict clause comes out of the must-go-red list for (a) and (b). The extent clause and row 3 are the pins.
- **The qualification: the extent is trusted, by design.**
  - A cell that `sheets` reads `Missed` is presented `Vacuous`, as holding none of the face. That is the trust row 3 guards.
  - It is legitimate only because `face_extent` is computed from the face's own trims.
  - Mutant (b) shows that trust in action: on main, `certify_pair_in` certifies an empty lune at the root.
  - So it is not (ii): no arm trusts the extent where it should not. It does mean the extent's correctness is load-bearing for soundness.
- **The soundness check is a crossing body, not the revolved ball.** Run mutants (a) and (b) on the three ball guards.
  - If a guard then reads embedded, that confirms the extent is load-bearing. File it as main's issue, with row 3 and the extent clause as its pins.
  - It does not block this unit (likely).
- **`one_sphere` reading neither extents nor copies is correct (likely).** "Two faces of one sphere meet only on what they share" rests on the trims.

**2. Row 3 on r13: a real defect, in the unsound direction, and it must be fixed in the round-16 build, not alongside it (sure about the direction).**
- **The danger:** a lune's own-half cell reading `Missed` means part of the face is presented as absent. That direction can certify a crossing as embedded. It is invisible today only because `one_sphere` takes the pair at the root.
- **INNER stays in the round-16 build, so that build carries the defect (likely).** Any sphere or pole face whose cells are presented would meet it.
- **The fix, as a type rule (likely).**
  - A pole or apex end is a hull of many, `Enclosed::many` (`end_along`'s singular branch): every azimuth belongs to that vertex.
  - The bullet already says a hull of many never reads as an end. So it must stay out of the extent's end fold along the azimuth. The lune's u ends come from its meridians, the held lines at 0 and π.
- **The mechanism is unsure:** why INNER lets the pole end in, when encl alone does not.
  - One print would settle it: the call that builds lune 1v3's two end enclosures, `s = e = [0, π]`, under INNER, and which vertex each comes from.
  - If the pole end enters through the window's inner end being folded back into the extent, the fix belongs in INNER's form. Either way the type rule holds.
- **The round-16 build should add:**
  - this fix;
  - row 3 as a gate;
  - a pole leg among its legs: the pole ball and the pole-cornered window are already in the union.

**3. Rows 2 and 3, before they go into the test file.**
- **Row 3: keep the lane's ±turn clauses (sure).** They are what kill mutant (c). Add two more:
  - **a pole cell of the own half** (v near ±π/2, u inside the half) must read `On`. This pins item 2 directly.
  - **a cell straddling one meridian** (partly in the own half) must read `On`, not `Missed`. This catches an end fold that is too narrow.
- **Row 2:** keep the verdict and the extent clause. The extent clause carries (a) and (b); the verdict carries neither.
- **The mutant list, in its final form:**
  - (a) and (b) must turn row 3 and row 2's extent clause red;
  - (c) must turn row 3 red through the ±turn clauses;
  - (a) and (b) on the ball guards are recorded as the extent-trust check.

## For the orchestrator

**Confidence:**
- likely on (i) and its qualification;
- sure that row 3 red on r13 is the unsound direction and must be fixed before the round-16 build's results count;
- likely on the type rule as the fix;
- unsure of the mechanism inside INNER until the one print.
