# Corner fork, round 23: the landing refuses a natural body that main embeds, and N1 did too

Read the lane's note whole: `lane/wedge-cause-0103.md` on the fork branch (@ `efd5df689b`). The probe branch is `oneround/corner-readings-probe-r23` @ `68e8468b94`, with a per-site mask and prints. The trace is the lane's `WEDGE23-N1-trace.txt`.

## What it shows

1. **The body.** sweep `self_intersection_proves_injectivity::a_wedge_through_a_collar_holds_beside_the_seam_in_every_pose`: a wedge cut through a cylindrical collar.
   - At Interval, as built, turned about a generic axis, and a hundred units off, the landing refuses it: `Uncertified { a: 1v11, b: 7v7, shared: Edge(20v1), arm: Departure }`.
   - Mirrored and ×1.1 it embeds, and every pose embeds at f64.
   - Main (every flag off) embeds all five.
   - This is geometry someone writes naturally. Under Ev's standing word (PR 8299), a landing that refuses it is not one we land.
2. **N1 refused it too.** Round 13 replaced the probe's two `assert_eq!`s on this test with prints, so every N1 leg "passed" it. The round-21 report that N1 is green on every leg was wrong for this test. The lane is checking which other legs rest on prints.
3. **The bisect.**
   - Main's text is clear: the probe merged with main, gating kept, refuses it the same way.
   - Within N1, dropping `CORNER_MODE=encl` clears it, and so does dropping `CR_SEAMNARROW`.
   - Within `encl`, putting either of two sites back to main clears it: `line_on_side` (a cell's side read against a line), or the departure's past reading in `present_chart`. The reach site gives 1 refusal. `full_turn`, `corner_cut`, `sheets` and the near reader give 3 each, unchanged.
4. **The mechanism (trace, face 1v11, the collar's cylinder, at Interval).**
   - The face's u window is (5π/4, 13π/4). It is not the canonical turn, so it is not seam-started.
   - A line at u = 5π/2 (the wedge's end at azimuth π/2, edge 20v1) is held at [7.853981633974478, 7.853981633974489], 1.1e-14 wide. At f64 the same line is 3e-15 wide, and it embeds.
   - The walk splits cells down toward the corner of that line with the rim v = 0, to about depth 20. Each time, the cell's high-u side sits at the line's high bound.
   - The exact reading reads the line as **on** that side. Main's touch read it as a clip **inside** the cell, because the enclosure runs 1.1e-14 into the cell, past `few_ulps`.
   - Departure never certifies the pair at that corner, and refuses at the depth floor.
   - The refused pair is mid-window, at a corner of a line read once with the rim. It is not at a seam start and not inside a window end's enclosure.
5. **The lane's reading (untested).** Under the exact reading, a side inside a wide enclosure reads the line as on it, while up to the enclosure's width of the line may lie inside the cell. This is the straddling case of the three-way reading, which the landing's `corner_cut` doc says "the presentation reads". Here the presentation does not certify it.

## Questions

1. **What should a cell's side read when it lies at, or inside, a line's enclosure?** Say what the exact value can be, what each reading claims, and which claim is true of every value the enclosure holds. Does PR 9588's bullet ("an enclosure that holds an exact value is read as the same value") read this case rightly? If not, what is the rule it should state? Round 22's principle was "a window end does not lie inside a line's enclosure". Say whether this case falls under it, beside it, or against it.
2. **Where does the fault sit:** the reading, the walk that puts a side there, the presentation that fails to certify, or Departure's past reading? Say what each change would make true and what it would cost elsewhere. Name any leg it would move.
3. **The landing state.** Say what you would now land, and what measurement on this body, and on the other legs being re-read, would change your answer.

Reply briefly, with confidence. Nothing to run.
