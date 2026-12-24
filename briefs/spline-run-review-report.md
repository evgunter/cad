SPLINE RUN REVIEW
PR 10420, frozen head 55dcada0c74 (the branch now stands at 9a66c6dc4f, which adds the tracker row alone).

**Verdict: APPROVE-WITH-FIXES.** The bound is sound: no low end or piece bound was found on the wrong side of a sampled distance. There is no MAJOR. The fixes are one false sentence in the new doc, three stale texts, a cost that the body leaves out, and one mutant that no row catches.

Probes: branch `embed/a-splines-run-is-read-from-its-own-ends-review-382` (18e3d297aa), file `extent/near_run/probe.rs`. `NR_MODE=k` picks a mutant of `Chord::curved`. Never to merge.

## The claims

1. **Holds every point: HELD.** Fuzzed at `Interval` and at `f64`: about 3,200 trials over 11 kinds of carrier (line, circle, ellipse held at its centre and on its arc, spiric, periodic loop, and splines: rational, 1 to 400 spans, repeated knots, weights 0.02 to 50, closed, turning back along the chord). Enclosures 0, 1e-12, 1e-9 and 1e-7 wide, with members perturbed inside them. Ends as points and as boxes. At the origin, 1 and 1,000 units out. No failure on a cover's reach from either end, on a point's foot against the run-on ends, or on about 200,000 low ends at `Interval` against point targets, some set just past the extreme feet. The `f64` runs had none either. The probe has teeth: the five unsound mutants I ran it on (ends swapped, near for far, `hi` halved, `lo` halved, bare chord) each gave hundreds to thousands of failures.
2. **Signs, ends, no length: HELD.** `hi` is `reach(p)` from `p`; `lo` is `long - reach(q)`, from `p` too; both along the same `u`. A chord of no length has a poison direction, so its readings are dropped and the pair under-reads.
3. **No pair worse: FALSIFIED as worded, harmless as measured (NOTE 1).**
4. **Low end never above the truth: HELD.** 3,577 pairs of edges against refined brute force, up to 60 cuts each, in four shapes: the next stretch of the same curve; the same curve moved (least along a stretch); another carrier beside an inner point; end to end. No failure. 1,433 of the 3,383 in the main run came within 2% of the truth, so it is not held by reading nothing.
5. **No other reading of the shape: FALSIFIED by letter, none harmful found (NOTE 2).**
6. **Cost for lines and circles: HELD.** Ratios 1.00 to 1.01 over 40 cuts; ellipses 1.00. **Splines pay (MINOR 3).**
7. **Rows can go red: HELD but for one mutant (MINOR 2).**
8. **Docs and body: three corrections (MINOR 1, 3, 4).** The body's table reproduces: 16, 26, 22 and 31 cuts now, against zero after 1,024.
9. **Would I have built it so? Sound and small, but not quite (NOTE 3).**

## MAJOR

None.

## MINOR

**1. "The two pass the chord's ends by the cube of its length" is false on an ellipse: it is the square.** (doc only; DEMONSTRATED) `near_run.rs`, `curved`'s doc. On an ellipse 2 by 1 from t = 0.45, at `f64` at the origin, `reach(q) - long` reads 8.0e-5, 4.7e-6, 2.9e-7, 1.8e-8 and 1.1e-9 for chords 1.3e-1, 3.2e-2, 7.8e-3, 2.0e-3 and 4.9e-4 long: 16 times less for each 4 times shorter, about 4.7e-3 L². Reading the code, the cause looks to be the cover's corner shifted by a bulge towards the ellipse's centre, which is not square to the chord. The splines and the spiric I read pass by rounding alone. No verdict rests on it, and an ellipse's short pieces are normally held by the rate.

**2. A mutant of the new `lo` term passes every row.** (test gap; DEMONSTRATED) `lo = -reach(q)` in place of `long - reach(q)` runs the piece back by its own length. All 18 rows of `near_run::rows` and `piece_fuzz` stay green. It costs cuts: the 60-span spline goes from 16 to 37 a unit out and from 16 to 49 a hundred out, 400 spans from 26 to 44. The row's `cuts < 100` is too wide to see it. The other mutants of the terms go red: each new term dropped, the ends swapped, near for far, `max` for `min`, `hi` or `lo` halved, the old reading alone, the new alone, the bare chord.

**3. The body does not state the cost on splines.** (claim; DEMONSTRATED) Two walks of the cover are added per piece, and a spline's cover holds its whole net. Per run of 40 cuts at `Interval`, median of 15, quiet box: 5 spans 15.7 to 20.5 ms for five runs (x1.31, twice measured); 400 spans 130 to 210 ms (x1.60 and x1.61). These are pairs that main already read near the origin, at the same count of cuts. Probably worth it, but it should be said, since the body says such splines "read the same, in the same cuts".

**4. Three texts that this change made false.** (doc; BY INSPECTION, and the numbers DEMONSTRATED)
- `near_run.rs:96-102`, the doc of `struct Chord`: still "run on to the piece's cover's range along it where the piece may turn back".
- `crates/topo/src/clearance/part_distance/feet_rows.rs:131-135`: poses stop at a hundred metres because "farther out a cubic's near run to the trim reads nothing". At ten thousand the cubic now parts in 22 cuts. Either the cap can go or it needs another reason.
- `work/embed/a-splines-rate-over-a-span-is-read-off-its-control-points-where-they-stand.md` (open, P3): its *Done when* is that the row's spline case runs as far out as the ellipse's. This PR does that for both older splines, and its "low end reads zero after 200 cuts" is no longer so. Neither the body nor 9a66c6dc4f names it. What is left of it is the loose rate itself.

## NOTE

**1. A tighter piece can cost cuts.** 4,324 random pairs, old against new, to 0.9 of the high end or 300 cuts. The first bound rose in 1,032 and was lower in 1, by 2.4e-14 absolute (2.6e-8 relative). The new needed fewer cuts, or got there where the old did not, in 679; it needed more in 8, by at most 12. None that got there before fails to now, and none lost its certification. I did not trace the 8: the likely cause is that a shorter segment changes which piece is cut next.

**2. Other readings of the shape.**
- `geom/src/cover.rs:1183-1188`, `Core::through`: a height read as a support from the origin less the centre's own. It is reached from `extent/near_run.rs` by `whole_reading`. The row's list does not have it.
- `curve_pair/span.rs:1002-1003`, `window_near`: the same difference written out, outside the files that the author searched.
- `runs_along`'s own rate, a small rate read off control points where they stand: already an open row (MINOR 4).

The first two take their direction from an axis or a line and not from a short piece, so the author's reason that they do not grow covers them. By inspection only.

**3. Is the old range still needed?** Hardly. With the new reading alone, over the same 4,324 pairs: none lost, 37 took more cuts (at most x2.2), 52 took fewer. It is tighter on long first pieces, and `an_edges_start_is_its_own_span_in_even_pieces` goes red without it. Dropping it saves little (x1.31 to x1.26, x1.61 to x1.49). Keep it. **The rate test is still needed**: without it an ellipse run costs x2.3 and the 5-span spline ten thousand out misses the bar (9.997e-9 after 60 cuts). I would rather have read the range from the piece's own end at its source, a `Cover` support taken about a pivot, `(x - p)·u` for each point. That is one reading in place of two, it should cost what the old one did, and it would mend `cover_range_from` and `Core::through` too. Not built or measured.

**4. No green run stands on this head.** At 55dcada0c74 nearly every check was cancelled or skipped; I take it a later push superseded it. I looked at no later head's checks.

## Style

Questions exercised: Q1 to Q8.

- **(matters most) `near_run.rs:184-185` writes out `cover_range_from(cover, p, u)`**, which is in the parent module at `extent.rs:2116` and does exactly this; `curve_pair/span.rs:1002` is a third copy. The PR rewrote the lines around it and kept the copy. Probably more in `topo` and `sweep`: look at each bare `cover.range_along(` with an origin term beside it. Sure.
- **(matters) Three readings now answer one question**: how far does the piece run on. The rate, the range from the origin and the reach from the ends each arrived to mend the one before. The doc explains each well, but the pile is a sign that the support's origin is the fault. Likely.
- **The row's doc, "Those two are read to a hundred units"**: the nearest "two" are the piece's "own two ends" in the sentence before. It means the splines of 60 and 400 spans. Sure.
- **The same doc says that the sign certifies only "near the origin"**. Ten thousand out the 5-span spline takes 31 cuts with the rate asked and 60 without, so it does certify on some piece there. Likely.
- **`lo` and `hi` are each bound twice**, first from the origin and then from `p`, under one name. In a function whose defect was the datum of a length, two names would help. Unsure.
- **The doc comment of `curved` is about as long as its body**, and carries the argument, the history ("alone it runs a short piece on past the gap") and an order of growth that nothing checks, which is the part that is wrong. Likely.
- **`many_spans`, `knotted` and `wave`** each build a clamped cubic by hand with the same knot code. Unsure that it is worth a helper.
- **The two new spline cases stop at a hundred units**, for a reason given as rounding. I read 1.013e-8 (60 spans) and 9.99e-9 (400) ten thousand out, under a bar of 1.02e-8, so the reason holds. Sure.

## Spec deviations

Reported by the author: none on this head beyond "still to come". Not reported: the cost on splines (MINOR 3) and the open row's *Done when* being met (MINOR 4).

## Rubric

- Idiom and structure: 4. A small change in one function; it repeats `cover_range_from`.
- Test quality: 4. The row goes red for the defect and for most mutants; one looser `lo` passes.
- Doc and comment honesty: 3. The argument is right and the table reproduces; one growth claim is false and three texts are stale.

## Executed, and only read

**Executed** (release build of `geom-brep`'s lib tests): the point and pair fuzzes; old against new; the 18 rows of `near_run::rows` and `piece_fuzz` on the head's formula and on 13 variants of it; the body's table; the timings; the growth along the chord.
**Only read**: `geom/src/cover.rs` and its `readings.rs`, `extent.rs`, the callers in `topo`, both tracker rows, the PR body (it has no comments).
**Not run**: any `topo` or `sweep` suite, any real body, clippy, any hosted run. The timings are one box's.

Wall clock: about 30 minutes, over half of it builds.
