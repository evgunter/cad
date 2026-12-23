# Review of PR 10138 at `164c93d718` (merge base `c0ebea16d`)

## Verdict: APPROVE-WITH-FIXES

I found no wrong value in shipped code. The rows, composites, floors and schedule matched the merge base bit for bit. The swept box matched the old one bit for bit in every case I drew.

The fixes are about pinning. A swept box that ignores middle pieces in azimuth passes the whole geom-brep fast set, and azimuth is the channel the period gate exists for.

**The gate has not run.** The PR is a draft. On `164c93d718`, "gate ok" is green with every test, lint and demo job skipped, and `3261cfe909`, `e0c1b246df` and `4793f831f8` carry only "merge ref". This verdict rests on the lane's local runs and my probes, so it needs a real hosted run after undrafting.

## Findings

**1. MINOR, DEMONSTRATED, sure. The new swept-box row never tests the azimuth sides.**
- Where: `crates/geom-brep/src/pcurve_cache/projected/sweep_rows.rs`, `cases()`.
- All three nets have monotone azimuth, so both `u` extremes lie in the end pieces, which are always read in parts.
- Mutant: `for side in 0..4` changed to `2..4` in `sweep_box`. It survives the new row and all of geom-brep's fast set (2595 lib and 1363 integration tests, 0 failed).
- It is not equivalent. On a 200-span cylinder net going out 1.3 turns and back, head sweeps 8.168 rad and refuses `AzimuthPeriodExceeded`. The mutant sweeps 0.243 rad and passes check 2. At `f64` my probe then stopped later, at `FittedLaneUnsupported`, because I passed no lane.
- So a refuse-to-certify regression in the period gate would land green. A net that goes out and comes back would close this, ideally with the gate's verdict asserted as well as the box.

**2. MINOR, DEMONSTRATED, sure. More `sweep_box` conditions are unpinned.** Each mutant below survives the five targeted row groups (`sweep_rows`, `by_turn_rows`, `one_reading_rows`, `turn_rows`, `spline::`). I did not run them on the full suite.
- `<= held[side].0` changed to `.1`. At `Interval` this loses the certified containment. The row's `1e-12` slack hides it.
- A middle piece ranked by its least reach instead of its most.
- Stopping on a poisoned hull instead of reading on.
- Dropping a middle piece whose box has no bracket.
- The row's doc claims "every point of the image inside" at `Interval`, but asserts it only to `1e-12`.

**3. MINOR, DEMONSTRATED, sure. `HomogeneousSpans::cut` is a public door that can answer silently wrong.**
- Where: `crates/geom-core/src/spline/compose.rs`.
- It takes `self`, `form`, `data` and `surface`, related only by its doc.
- A value that is itself already cut, handed back its own data: knots `[0,0,.5,1,1]`, cut at 0.25, plane. Piece `[0.5,1]` answers a certified `[1.5, 2]` where the truth is `[2, 9]`. `p.span` indexes whole spans, but the value holds pieces.
- A foreign `form` (cylinder form, plane surface) gives rows of degree 1 and degree 2 in one `CompositeForm`.
- The one caller is correct. The module's stated style is that a wrong pairing "has no spelling", and this door departs from it.

**4. MINOR, DEMONSTRATED, sure. The schedule's production wiring is unpinned.**
- Where: `spans_of` in `crates/geom-brep/src/pcurve_cache.rs`, `whole_rows.controls(i)`.
- Replacing it with `controls(0)`, so that every span is scheduled off span 0, survives the whole geom-brep fast set. The `by_turn` helper builds its own closure and so tests `Parts::of`, not the caller.
- Consequence: too few or too many parts, meaning looser first readings or extra cost, but not unsoundness.

**5. MINOR, DEMONSTRATED, sure. "One bad channel changes no other" is unpinned at both doors.**
- Making one wrong-length window poison every channel survives in `SpanLocate::restrict_windows` and in `Span::restrict_windows`.
- The channels row plants a refused coefficient but never a short window. The code itself is right (claim 3).

**6. NOTE, DEMONSTRATED, sure. The swept box can cost slightly more than before.**
- At `Interval`, a constant-height *rational* net on a cylinder defeats the skip, because each piece's `z` bracket is a rounding wider than the hull's inner end.
- Channel restrictions, new against old: 3 032 against 2 880 at 40 spans, and 34 312 against 32 320 at 500.
- Over random nets the worst ratio was 1.062. In my flat-`v` group at wide `Interval`, the total rose from 243 800 to 253 084.
- It is bounded at one extra read in sixteen. The body does not mention it.

**7. NOTE, DEMONSTRATED, sure. At `Dual<Interval>` the box's tangent is narrower on ties.**
- When a skipped piece ties the hull exactly (a flat `v = 0`), its tangent is dropped. 246 of 296 cases answered a narrower tangent, e.g. `[0.10, 0.49]` where the old one was `[0.07, 0.88]`.
- `dual.rs`'s ratified convention hulls both tangents on a tie.
- I found no reader of it, since the gate decides on values. The method's doc should say that the derivative is not a bound.
- At `Dual<f64>`, 0 of 296 differed.

**8. NOTE, DEMONSTRATED, likely. Building a NURBS curve costs more.**
- Six `Arc`s are allocated per 3-D curve, read or not. `NurbsCurve3::new` on four controls went from about 280 ns to about 465 ns (opt-level 1, one run each).
- Not disclosed, and small beside the saving.

**9. NOTE, BY-INSPECTION, sure. Docs left behind in `compose.rs`.**
- Lines 22, 184 and 319 still say that a piece is restricted by `CoeffWindow::restrict`. It is now `Span::restrict_windows`.
- `bernstein_spans`' doc calls `to_bezier_spans_extra` "the decomposition every composite here is built on". `HomogeneousSpans` goes through `pieces_of` and `piece_rows` instead.
- `piece_controls`, `net_controls_over` and `piece_nets` still name `restrict_window` as their door.

**10. NOTE, BY-INSPECTION, sure. An undisclosed change.** `piece_nets` in `crates/geom/src/cover/readings.rs` moves to the shared ratios. The curve cover is another reader, and neither the body nor the items name it.

## Claims

**1. Rows, composite, floors and schedule are bit for bit: held.**
- I dumped `twin_span_hulls` on both commits. It covered 1200 random nets of degree 1 to 5, with repeated knots, tiny spans, and weights from 1e-6 to 1e6.
- Point and wide controls, refused and NaN controls, and cuts on, beside and outside knots were all drawn.
- Five surfaces, both cone loci tried, `ByTurn` and `Each(1, 3, 8)`: 28 800 hull lists, plus 6 000 composites with decorations. The two 85 MB files are identical.

**2. `cut` is the decomposition at the cuts: held for matching arguments, fell for misuse.**
- 7 500 random cases gave identical rows, controls, composites and decorations, with cuts on knots, repeated, outside, NaN and one ulp away.
- It can be handed mismatched arguments and answer silently wrong (finding 3).

**3. `restrict_windows` answers each channel alone: held.**
- 12 000 channels each at `f64`, `Probe`, `Dual<f64>`, `Dual<Interval>` and `Sym<f64>` (node ids inside a session), against the old recurrence written out.
- Short, empty and long windows, poison, short held knots and ends outside the span were included.
- `Interval`'s own door I covered through claims 1 and 2 and the PR's row.

**4. `sweep_box` holds the span and is never wider: held in value.**
- About 19 000 spans against the old function ported in, over cylinder, sphere, cone, torus and plane. The scalars were `f64`, `Interval` and 1e-7-wide `Interval`.
- They covered 0.2 to 3 turns, negative turns, ends on and beside breaks, reversed spans and circles. Every bracket was identical and none was wider.
- Image points lay inside to at most 1.4e-14 at `f64`, the same as before.
- A piece's box does bound its parts: `atan2_range` is monotone in the box, or answers the whole period.
- The derivative channel is finding 7. Poisoned middle pieces I read but did not execute. Reversed spans are refused earlier, by `pcurve_interval_forward`.

**5. No verdict moves wrongly: held.** No sweep crossed a turn differently in any case above. `run_projected_checks` is the only production reader. The protection against a future regression is weak (finding 1).

**6. Sharing meter cells is sound: held, by reading plus the mutant.**
- The only struct update is `with_span_memo`, which is the same curve.
- `held_scale`'s value comes from its caller, but from one caller and off the whole domain alone.
- `session_memo` still bypasses the cell inside a session.
- I found no re-entrant fill. geom has no rayon, so a blocked reader waits only on a plain computation.
- I found no test that relied on a clone's fresh cell.

**7. The new rows can go red: partly.**
- I reproduced red for floors restricted again, controls not divided by weight, a cut span keeping its form, every piece in parts, end pieces only, and meters by value.
- I did not run the "last level at the wrong end" mutant.
- The gaps are findings 1, 2, 4 and 5.
- No existing count, budget or tolerance is edited in the diff.

**8. Cost: direction and size held on my own nets.**
- 500 short spans: `twin_span_hulls` 26.1 ms → 9.4 ms. 12 long spans (28 parts): 2.4 → 1.5 ms (opt-level 1).
- Swept box on 500 rising spans: 646 400 → 48 800 channel restrictions over 20 reads at `f64`, 251 → 35 ms.
- Slower inputs exist (findings 6 and 8). I did not repeat the callgrind table.

**9. The texts are true, with small exceptions.** Findings 6, 8, 9 and 10. The item's repeat counts add up (61 computes over 29 pairs, then 57). `work.py lint` is clean.

## Spec deviations
- Reported: check 4 and limb 2 still share no frame; 28 meter repeats remain because they are not clones; neither item is closed; topo's restriction counts now include `compose`.
- Silent: the cover reader (10), the slower flat rational case (6), the per-curve allocation (8).

## Rubric
- **Idiom and structure: 4.** One restriction feeding three readers is the right shape. `cut`'s four loosely related arguments are the exception.
- **Test quality: 3.** Bit-level oracles are written out independently, but the swept-box row misses the channel its gate reads.
- **Doc and comment honesty: 4.** The body is candid about reds and gaps. Three `compose.rs` docs lag the code.

## Not run
- The merge base's tracked reds, so I reproduced none of them there.
- Slow sets, ε 1e-6 and 1e-12 rows, clippy, fmt and gates.
- topo, sweep and later crates, and the callgrind table.
- The finding 2 mutants on the full suite.
- Hosted CI has no test run to read.

The clone is clean at the frozen head. Probes and logs are in `/root/.local/share/cad-work/sect-r-proj/scratch` (`probes/`, `mut2.log`, `full.log`).

## Style

Questions exercised: Q1 to Q8. **The ones that matter most are marked ★.**

- ★ **Q3, `sweep_rows.rs`, `cases()`** (sure). The doc explains why the second channel's crests lie between the ends, and says nothing of the first. The choice that makes the count look good also removes the case that matters. Other rows built on monotone chords (`chord`, `quarter`) may share the blind spot.
- ★ **Q7, `compose.rs`, `HomogeneousSpans::cut`** (sure). The value could hold its surface's form, or be a type that is whole by construction. Now "`data`'s channels over its knots alone" and "`form`, `surface`'s composite" are conventions held by prose.
- **Q1, `sweep_rows.rs`, `every_part`** (likely). It re-spells the cut schedule by hand: sixteen steps plus graded ends. It is a second copy of `sweep_box`'s first half, and a changed grading would have to be edited in both.
- **Q1, `locate.rs` and `blossom.rs`** (likely). Each now builds a flat ratio table with its own index formula, `(r−1)·p + i − 1` in one and `(r−1)·(p+1) + j` in the other, each with a filler for unused entries. It is one idea spelled twice, with two off-by-one conventions.
- **Q1, `compose.rs`** (likely). The weighted channels are formed in `HomogeneousSpans::on` and again in `weighted_channel` and `weight_channel`. They agree today, and only the new row says so.
- **Q1, `restrict_windows`** (unsure). It names a trait method and an inherent method on `Span`, with different arguments, one delegating to the other at `Interval`. The counter's doc needs a paragraph to say which is which.
- **Q2, `pcurve_cache.rs`, `spans_of`** (sure). The `ParamRange::new(..).is_none()` guard used to produce the piece it guarded. It now produces nothing and stays for a case its own comment calls impossible.
- **Q7, `projected.rs`, `sweep_box`** (likely). It is now about ninety lines with four closures, an `Option` hull, a `Vec<(usize, [f64; 4])>` indexed by side number, and a `reach` closure rebuilt per side. The greedy selection is a separate idea and hard to see here.
- **Q7, `projected.rs`, `outward`** (unsure). A side is an index 0 to 3 whose meaning lives in a doc comment. This is what let the side-skipping mutant read naturally.
- **Q7, `Piece { ends, span, from, whole }`** (unsure). `whole` and `from` follow from `ends` and the span, so the four fields can disagree.
- **Q5, `projected.rs` module docs** (sure). "where a piece's own box does not already lie in the sweep" was spliced into one line of over 120 characters, and the `HomogeneousSpans::controls` mention also overruns. The paragraph was not re-wrapped.
- **Q5, `sweep_box`'s doc** (likely). "A piece between them is read in parts only where its own box … reaches past the hull" leaves out the piece whose box has no bracket, which is always read in parts.
- **Q4, `restrictions.rs`** (likely). The unit changed from entries to channels, and `compose` now counts. Topo's budgets keep their old numbers with a wider meaning, and no text beside them says so.
- **Q6, the item's cost table** (likely). The instruction counts have no register that takes them again. The count rows guard the mechanism, though not the "two fifths". Saying so at the table would be enough.
- **Q8, `nurbs.rs` constructors** (sure). The six `Arc::default()` fields are written out twice on lines of about 200 characters. A `Memos` struct would give the shared cell one home, and would also serve the filed surface and loop issue.
