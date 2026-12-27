# Second reading of PR 11577

Frozen head `2353b066c18`; read from `7ad1129745f`, the unit's own commits only. Narrow, as asked. Started 02:05 UTC, reported 04:08 UTC, 2026-12-27. Probes and mutants: `newverbs/review-coaxial-rrypoa-probes` (`crates/sweep/tests/probes_coaxial.rs`, `probes_mutants_2.patch`).

## Verdict: APPROVE-WITH-FIXES

Both MAJORs are closed, and no wrong body turned up. New: 3 MINOR and 2 NOTE. MINOR A is a refusal that this fix pass widened, with no row. Lengths are in mm; ε is 1e-9 unless said.

## My findings from the first reading

| Finding | Now |
|---|---|
| MAJOR 1, a cut at a knot's height aborts in the mesher | **Closed.** 16 old scenes (M6 at 0.5, 1, 2, 3, 3.5 in both stances; radius 2.7; the twisted bar) mesh with 802 to 91,731 points under 3.5 GB. |
| MAJOR 2, a stop on a whole turn refuses | **Closed.** 28 of 28: six starts, both hands and stances at 2 turns, and 2.5 and 3.5 turns, cut and union. |
| MINOR 1, a cut that leaves a hole in a wall | **Open, filed** (`a-cut-that-leaves-a-hole-in-a-wall-is-not-measured`), with a way through. The refusal's own text still names none. |
| MINOR 2, a radius at a corner of the section | **Closed.** Bends at 2.75 and 3.0 refuse by name in both orders and stances, and 2.751 cuts. No test pins it (MINOR B). |
| MINOR 3, round wire and twisted bars | **Closed for tests, open for refusals, filed.** But see MINOR A. |
| MINOR 4, the new tests red at 1e-6 | **Not rerun.** The body says they pass there; my random cuts at 1e-6 gave no wrong body. |
| MINOR 5, the 20-turn tests at the least ε | **Not rerun.** They take 4 turns there now, by reading. |
| MINOR 6, charges with no test | **Closed for the certificate, open for one charge** (MINOR B). |
| N1, N3 | N1 not looked at again. N3 (the base's own abort at 3.5 upright) is gone. |

## New findings

### MINOR A. A shallow cut off a twisted bar's flat side refuses, more often than before, with no row. DEMONSTRATED

Bar 4.2 x 3.5, climb 10, LEN 4, T∩C, tool through (H0 -1, H1 5). The side comes nearest the axis at 1.5.

- Radius 1.5015, upright: built at `7ad1129745f`, now `EdgeInFace`. The same radius leaning, stopping at 1.333: the same change.
- Of 28 cuts from 1.5002 to 1.504 (two stances, two ends), 14 refuse. With `row_meetings` (`crates/topo/src/boolean/reduce.rs`) switched off, 8 refuse. Switching off any of my other 16 does not build either cut at 1.5015.
- The refusal ends "There is no way through yet". There is one: 1.503 and up build.
- Random bars show it too: 29 operations in 14 poses, all 1e-4 or 1e-3 of the way from nearest to farthest. It is there at 1.37e-12 as well (14 operations).
- The PR body gives only the holed wall as a twisted bar's exception, and the graze row speaks of round wire and "undecided". This is neither.

### MINOR B. Four of the fixes' readings have no test that can go red. DEMONSTRATED

Each was switched off and run against the 13 tests of the new file that are not 20-turn and 10 of `screw_walls_cut_square`:

- **The points in `Known`** (`carrier_cross.rs`, `known_meeting`): answering that there are none keeps every test green, and gives the same answer on 197 random operations. What the tests need is that the edge leaves the pass. Either the points are needed and untested, or they are not needed.
- **The corner gate** (`at_a_corner`, `reduce.rs`): without it all pass, and the old misleading refusals come back. `what_is_not_cut_square_is_refused` accepts `Along` or `Corner`.
- **What the stored wall is off its section** (`ScrewNet::stored`, `stand.rs`): charged as nothing, geom's 22 `screw_fit` tests, geom-brep's 5 `known_line` tests and the suites pass.
- **A wall that stops short of the radius** (`Sign::Negative` in `screw_stand.rs`, `columns`): kept as a column, all pass.

### MINOR C. `rim_meetings` is held by one pose of one test. DEMONSTRATED

This is the run that the author had not made. Switched off, of the new file's 13 tests that are not 20-turn only `threads_of_fine_iso_sizes_are_cut` goes red, at "M8 x 1 from 0.3, flush", on a margin of 1.145e-9 in a band that starts at 1e-9. `a_tool_flush_with_the_threads_ends…`, whose "Red where" describes this very fault, stays green.

### NOTES

- **N4. A reversed copy is missed on a domain that is symmetric about 0.** READ. `chord_join.rs`, `gap_and_run`: `reversed` is tried only where `poles_apart` answers `None`, and there both have one basis, so the first answer is a large gap. It only makes a thin piece read as wide. I found no screw section with such a domain.
- **N5. At 1e-6 some bodies that are returned cannot be measured** (12 operations, bars: a face's area is in the band). Typed. I did not check the base. DEMONSTRATED

## The six items

1. **Table items 1 to 5: held, but for MINOR A.** M8 x 1: 96 cuts over 24 starts, both hands, both stances, through, flush, on a turn and inside: 94 right and meshed, 2 rightly empty.
2. **`Known`'s list is complete, as far as I could push it.** By reading: every part of the section that may reach the radius is an enclosure, so a dip cannot be stepped over; a part is dropped only where it rises or falls all along and both its ends are decided on one side. By probe: walls met twice in one column span, slots 2 µm wide, dips 0.3 µm wide, radii 1e-6 of the way from nearest. All right or refused typed. Leaving the first column out of the list turns the round-wire test red.
3. **`chord_join`: held.** Unlike weights are safe by reading: one basis asks for equal weights pole by pole, and the poles' gap then bounds the curves'. Without the shared-basis reading or without its reversal, a test goes red. I built no probe of rational splines.
4. **`taylor.rs`: it cannot skip a piece with width, at any scale.** By reading: it drops a piece only where its two ends are the same `f64`, and a NaN end is kept. Its unit test goes red without it. Threads from 0.1 to 1000 times M6 were right.
5. **`PARTS_READ` only refuses: held.** Both ways out are an error. Where the heights only touch, the pair goes on to the other readers. Crests that tilt by 20 nm to 10 µm, with radii on, inside and beside: 48 right, 72 refused typed, 0 wrong, 21 s at most for three operations. Below 20 nm the thread itself does not build.
6. **Tests red without the fixes: mostly.** Of 17 mutants, 12 go red (below); 4 are MINOR B; one, a part that never reaches the radius kept as a column, survives and I did not follow it up.

Red: `row_meetings` off, `rim_meetings` off, a column left out, known points not pierced, no shared-basis reading, no reversal, no skip of a piece of no width, `Along` told as `Unread`, no least halving, and the certificate's pad, distance and sine (each by a unit test).

## What ran

- Random cuts with ends on parts of a turn, 11 ISO sizes, scales 0.1 to 1000, any pose: 1,188 operations, 917 right, 271 refused, 0 wrong. ISO threads: 324 right, 4 refused (M16 x 1.5, a radius 1 % off the root). My first count had 6 "wrong", all at scale 1000: my own oracle took 1 m as past every crest. Corrected and rerun, all 6 are right.
- The first reading's random cuts on new seeds: 230 right, 14 refused, 0 wrong. Its sweeps of grooves, steps, touching ends, axes, heads and corner radii: no wrong body. 4,486 points: 0 wrong.
- Random cuts at 1.37e-12: 137 right, 18 refused. At 1e-6: 76 right, 224 refused, 12 as N5. None wrong. One scene at 1.37e-12 and scale 100 took 175 s for one cut.
- Unmutated: the 13 tests and the 10 pass at 1e-9.

**Not run:** the hosted gate, clippy, any crate's full suite, the 20-turn tests, topo's unit tests, the unit's own tests at 1e-6 and 1.37e-12, a release build. The merge of the base was not reviewed. I read nothing of the other reviewer's beyond what the PR body's fix list says.
