# PR 9718's fix pass: the delta check

You reviewed `embed/rest-head-strata` at `a3a86a0c8b`. Its fix pass is done, at the frozen head **`6ec1163e246b7643b6affacf116a6e3a68801106`**. The placement it stacks on (PR 9713) has merged, main is merged in, and PR 9718 now targets main. The rules of your first brief hold: `briefs/review-strata.md` on `embed/w3-briefs`, the runs, the probe branch, naming no model.

Read `git diff origin/main...6ec1163e24` for the unit as it stands, and `git show origin/embed/w3-briefs:briefs/fix-strata.md` for what the fix pass was asked: 13 items, the adjudicated union of two reviews' findings. Some are not yours.

## Check

1. **Each of your findings**: closed, not closed, or closed another way that holds. Then the other items, by reading.
2. **New soundness code, which nobody has reviewed.** Spend your time here.
   - `piece_farthest_from_carrier` (`part_distance.rs`) replaces `piece_off_carrier` as the premise check in `cell_region::near_region_lifted`. That door is on main, and PR 9713's reading of a rest is built on it. The old check read a curved piece by its cover's ball; the new one reads the mean value of each signed form and takes **the least of the forms' greatest magnitudes**.
     - Is each form's magnitude at least the distance to the carrier, on every carrier, so that the least of them is a bound from above? Look at the torus and the cone.
     - The old check read `certified_bracket` and answered `None` where a value did not certify. The new one reads `hi(g.abs())`. What does it answer for a form that does not certify, or is `NaN`, on one form or on all? Can such a value come out as a small bound? Show it with a probe.
     - Is the mean value's step, now rounded outward in `Stretch::mean`, a bound over the whole window `(place(a).0, place(b).1)` for every carrier `Stretch::of` admits?
     - A bound too small lets a set that leaves the carrier be placed as one piece: the silent wrong verdict PR 9713 closed.
   - `forms_along` "serves both directions", a bound from below for a part's floor and one from above here. Does each reader take the right end?
   - Item 6 went the other way from the finding: the text changed and not the code. A foot past the bracket is argued to be a point of the stored edge whatever its vertex's error. Does that hold where the edge's stored span is read, and does anything downstream take the foot for a point of the *face*?
3. **The hull's mechanism** (item 3) is told differently now. Is the new account true?
4. **The tests' new shape**: the region double is gone, the taper is held to its leave plus eight roundings, cuts are capped at 400 and 12,000. Can any of them pass empty?
5. **The mutants**: spot-check three. The report says factor one, always the hull, was not re-run. Run that one.

The pyramid's rows went from 1.2 s to about 5 s. If you see why cheaply, say so; it does not block.

## Report

By `send_message` to `session_018u3gVFQSECnnYvnvggrF2a`, at most 80 lines. First line: `STRATA DELTA` and then CLOSED or NOT CLOSED. New findings as MAJOR / MINOR / NOTE, each DEMONSTRATED or BY-INSPECTION; then what you ran, and the time taken.
