# Review of PR 12163 (canal/far-parts) at c299c16d7ef89234d47a44f5d686031b69e17df1, lane (lane)

**Verdict: APPROVE-WITH-FIXES.** I found no way to get a self-meeting band through, and no fillet that built before and is refused now. There is no MAJOR. The fixes are one hole in a written argument, three unpinned behaviours, a cost claim that does not hold, and a one-ulp gap at the door.

Reviewed: merge base de07846d277 to head c299c16d7ef, in my own clone, detached; `git rev-parse HEAD` read c299c16d7ef before each quoted run.

## Findings, ranked

**MINOR 1. `joined` takes two stretches at a seam for one run when they are not** (`crates/geom-brep/src/growth/apart.rs:267-279`, used at `:303-310`). DEMONSTRATED; confidence: sure of the gap, likely that it cannot bite today.
- The second rule says the path from one stretch to the other lies in the two, where `a` reaches its part's upper end and `b` its part's lower end.
- A part's lower end is `least(into)`, the lowest station over every radius of the layer. At one radius the true seam is higher, so the next part starts before the last one ends, by a lap.
- Two stretches both shorter than the lap are disjoint, with path between them that neither holds. The tangent hull at `:305-309` then covers less than the path it reasons about.
- Probe B, on a real layer of the 3-in-10 hole-through-shaft pair: laps of 1.7e-2 to 2.7e-2 at every one of 19 layers, against parts 0.11 to 1.3 long. With stretches of a quarter-lap, `joined` is true and `b` ends two stretch-lengths before `a` begins.
- I could not make it clear a real touching pair: the two stretches are within about three laps, so the chord would have to be 2ρ at ρ near nothing. So the code may be right, but not by the argument it gives.
- Probably one of a class: any rule that reads `Part::stations` ends as exact seams.

**MINOR 2. Three behaviours that soundness rests on are held by no row.** DEMONSTRATED by planted faults (12 `growth::` unit rows, run under each); confidence: sure.
- `far`'s first round skipping a piece against itself (`:223`, `&bits[i + 1..]`): all green.
- Halving a self-pair without the cross pair (`:251`, dropping `[one, two]`): all green.
- `grown_ball` passing `true` for `known` (`growth.rs:642`), or `never: true` at `growth.rs:447`: all green. No row shows that `far` runs in any growth. The one row that goes through `grown_ball` sets `never: true` (`apart.rs:612`).
- Since `tests/growth.rs` and the sweep tests are unchanged from main, none of them can pin it either (BY INSPECTION).
- Also unpinned, and harmless: that open edges are skipped, and the `fold > escalate` gate.

**MINOR 3. The check costs far more than the PR says on a near-fold rim.** DEMONSTRATED; confidence: sure of the numbers (dev profile, as `cargo test`).
- The PR says at most 0.8 s in any test and 0.30 s for the longest call.
- A countersink of rim 0.5 mm in a 10 mm shaft, fillet 1.5 mm: 15.6 s in `of_itself`, 52,364 of 60,000 cuts, against 2.1 s for the growth without it.
- Rim 0.3 mm, fillet 0.9 mm: 12.2 s (39,384 cuts). Rim 0.1 mm, fillet 0.3 mm: 7.3 s in the shaft, 8.8 s in a plate.
- These are a cone from outside, where `bends_away_at_most` is `None` (`support.rs:159`), so `room` has only boxes. The plate countersinks cost 23,715 cuts at every scale.
- The first case is within 13 % of the cap. I found no case that crosses it: where I pushed further, the growth itself was undecided first.
- The PR does not say which shapes hit the cap in its "9 to 23 s" runs.

**MINOR 4. The gate and the door disagree at exactly `escalate`** (`growth.rs:641`; `crates/sweep/src/blend/grown.rs:389`). BY INSPECTION; confidence: likely.
- The growth skips the check unless `least(fold.least) > band.escalate()`.
- The only door that carves (`judged`) passes a fold whose low end is `>= escalate` (`predicate.rs:3767`).
- A fold reading whose low end equals `escalate` to the bit is carved unread. It is one float wide, but it is the one door I found.
- It is also a raw comparison of a length against the band on a control path, repeating the consumer's named decision in a second spelling.

**NOTE 5. The reading is against nought, not the band.** BY INSPECTION; confidence: unsure whether the design asks more.
- Every test in `clear` and `room` is a strict sign. A band that comes within ε of a far part of itself without touching passes.
- DESIGN `[verdicts.apart]` asks a lower bound on distance, past the band. The PR does not say which it means, or whether anything later catches a wall thinner than ε.

**NOTE 6. The gate did not run on this commit.** Confidence: sure. Hosted check-runs at c299c16d7e: the workflow is "draft, nothing runs", every job skipped, "gate ok" success with nothing in it. The verdict rests on the author's local runs in the PR body, which I did not repeat beyond the list at the end.

**NOTE 7. The mug row is set to `dispatched` with `branch: canal/mug` in this PR** (`work/canal/a-mugs-handle-cannot-be-filleted-where-it-meets-the-cup.md`). Unparking follows from the closed blocker; the dispatch is another unit's fact. The branch exists on origin. Confidence: unsure whether it is this lane's to write.

**NOTE 8. Unit count.** The PR says 14 of 14 unit tests; under the filter `growth::` I counted 12 (7 new, 5 other). Confidence: unsure, the filter may differ.

## What became of each claim

1. **Where it would begin: holds.** Done on paper from the definitions.
   - A first size exists: sizes with a double point are closed (limits of double points are double points unless they merge, which no-fold forbids), and small sizes are clear.
   - At it, a crossing would persist to smaller sizes, so the sheets are tangent. Same-side tangency gives one centre, hence one station.
   - On a support, `p` is the contact of both (1-Lipschitz equality), hence one centre.
   - Three arcs is pairwise. Non-smooth sizes and a path not once round are excluded by main's cells.
   - The premise is enough for each step, the arc's ends included.
   - It relies on main for: the path being one embedded closed curve at each size, and the contact fixing the centre (on a cone via `holds_the_contact`). Nothing more.
2. **The three arguments: hold.**
   - Convex: each inequality checked. `x` is any point of the edge, which always exists.
   - Concave: checked.
   - A cone's form is `d·cos − h·sin − rise`, convex outside and concave inside over all of space, past the apex and on the mirror nappe (the mirror flips axis and rise only).
   - Plane or sphere: the two arcs are coplanar (the degenerate collinear case contradicts the open cone). The normal speed is `1 − (α+β)`, so the sheets part. Along the shared direction they bow apart at `2/ρ`, so a moment before they crossed. Nothing is used of the other support, so torus, either side, is covered.
   - Oracle: 238 random closed edges over 12 kind pairs and all four side choices found no touching pair at any size, never-kinds or not. Positive control: a tilted cap in a bore gives the two expected sizes, 0.5 and 0.51854, with the contacts test off, and none with it on.
3. **The fold at every size: holds.**
   - `r/(R+r)` is right and a bound for sphere and cylinder outside, torus outside (R the minor radius), torus inside (R the major less the minor).
   - It is nought for plane and for sphere, cylinder and cone inside; none for a cone outside.
   - Clamping an enclosure is sound: it keeps every true value.
   - Sizes run from 0 with no gap. Layers are consecutive and share their end sizes, and parts cover each cell's outer span.
4. **The reading: holds, but for finding 1.**
   - Both stretches are re-read at one `size` enclosure.
   - The three tests keep every true configuration.
   - The right-angle claim is true of a space curve: the chord is the integral of the tangent.
   - Two-part layers join at both ends correctly.
   - Probe A: 134 touching pairs of a rod outside and a hole inside, built from the definition, 12 readings each: none cleared, 134 of 134 controls just above the size cleared. With the back-test given the wrong sign, 1,608 of 1,608 cleared.
5. **What is answered: holds; the cost does not (finding 3).**
   - `Undecided` comes after the last layer and the readings, so no stop changes.
   - 62 closed edges compared with the check switched off: answers identical on all. They are holes on and off axis, leaning, thin walls, a handle on a cup, thin rings, cone points, and countersinks in a plate and a shaft.
   - So none newly refused. Shapes given up on: none found.
6. **What it does not cover: holds.** `judged` is the only door. `carved` requires a closed run, a fillet, and plane, cylinder or sphere supports. A chamfer's region is `None` and refuses. Open runs refuse. The one gap is finding 4.
7. **The tests.** Of 15 planted faults, 12 go red in the row that names them; 3 survive (finding 2). Three more plants that are not faults stay green, as they should: open edges read too, and either `misses` test dropped (`clear` only gets more cautious).

## Deviations from the spec
- The row's "done when" offered reading or proof; the PR does both. Reported.
- Chamfer and open edge split to new rows. Reported.
- Fold read at every size is a new condition. Reported.
- Strict sign and not the band (finding 5). Not reported.
- A separate cap of 60,000 beside `BALL_WORK`, where `[failure]` gives one question one cap. Not reported, though `[failure]`'s own "not yet" allows constants.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8.

**Idiom and structure: 3.** `apart.rs` rebuilds layers from a flat `Vec<Part>` by float equality.
**Test quality: 3.** 12 of 15 plants caught, but the reading's wiring and self-pairs are bare.
**Doc and comment honesty: 4.** It says what is not shown; one heading over-claims.

The two that matter most are marked ★.

- ★ **Layers are recovered by `a.cell.rho == b.cell.rho`** (`apart.rs:158`), and `size` from the first part (`:160`). Two layers with one middle radius would be read at the wrong size, silently. Adjacency in `joined` likewise rests on part order. An invariant held by convention where the caller has the layers in hand. Likely.
- ★ **Two readers of one quantity** (Q1): `turned`/`room` (`apart.rs:178-209`) and the fold closure in `read::ball` (`read.rs:196-199`) both compute one less size times bend. Only the first has the kind's bound, so the last-size reading is the looser of the two. Likely one of a class: the chord has no all-sizes twin yet. Sure.
- **"Pairs of supports that have none"** (`apart.rs:28`) heads a third bullet that proves something else: such a pair cannot be the first. It does follow that none exists before a fold, but the page does not say so. The README's "leave no room for that" repeats it. Sure.
- **The third bullet is not followable cold** (`:38-44`). Why one plane matters is carried by "short of it to either side" alone: the arcs bow apart along the shared direction. Sure.
- **The opening argument skips two steps** (`:10-16`): why a first size exists, and why a crossing persists. Line 15 is unwrapped. Sure.
- **`bows` returns `(bool, bool)`** (`:73`), read as `a.0 && b.0` (`:91`). Not how I'd do it. Sure.
- **Three names for one fact**: `never()`, `Run::never`, `known`. `flat.rs:860` must set a field that a flat never reads. Sure.
- **`match known { true => .., false => .. }`** (`:166`). Sure.
- **Three halvings**: `halves` (`apart.rs:138`), `halved` (`region.rs:113`), `bracket_mid` in `read.rs`, differing on a refusal. Likely.
- **The hull at `:305-307`** maps three closures over coordinates; over-clever for a box hull. Sure.
- **`BALL_WORK`'s comment** says "its readings among them" (`growth.rs:124`); the new reading has a cap of its own. Stale. Sure.
- **"Clear of nought"** (`growth.rs:323`) means `> band.escalate()` in code. The promise depends on a comparison the holder must make; `Growth` could carry it. Likely.
- **`two_balls_that_touch…`** uses a two-part layer that `joined` treats as consecutive though the cells are two radii apart. It passes only because the tangents differ: under the hull-always-true plant it is the row that goes red. Fragile. Likely.
- **`a_band_that_folds_on_the_way…`** fabricates the sweep (`[2.8, 3.2, 2.9]`, sizes out of order). No real edge is shown to fold on the way and not at the last size. Unsure whether one exists.
- **`a_distance_bows…`** reads only the opening nappe (`places[13]`, `:368`). Sure.
- **`ends`** is a closure in `joined` and a fixture in the rows. Sure.

## What using it showed about scope
- On ordinary parts the check is invisible: 0.02 to 0.8 s, same answers.
- It costs seconds only where the band is within a few percent of folding, a fillet about three times its rim. A cone from outside is the unbounded case.
- No touching pair was found anywhere, by me or the PR, so `far` guards a case not known to exist. That is honest, and the page says so.
- A refusal reads "was not settled", with a size; nothing tells a user that the far-parts check was the cause.

## Not checked
- The 13 sweep tests and the witnesses on a real body (no `sweep` build).
- The `all` integration binary; tolerances other than the default witness; the interval lane.
- A torus in the constructed-pair probe (cylinders only).
- Whether fold is monotone in size on real edges.
- The chamfer witness numbers.

## Runs, all at c299c16d7ef
- 7 new rows: green.
- 12 `growth::` unit rows under each of the 18 plants.
- Probe A and probe B; 62 edges through `grow`, with the check on and off.
- `rustfmt --check` on the four touched growth sources: clean. `scripts/work.py lint`: ok.
- Hosted: all jobs skipped (draft).

## Housekeeping
- Probes, plants included, formatted: `(scratch)/probes.patch`. The oracle: `(scratch)/oracle/oracle.py` and `control.py` beside it.
- Target directory deleted. Nothing pushed or posted; no tracker file changed.
- Isolation: the build-slot status showed another lane's `cargo test -p geom-brep --lib --no-run` queued beside mine. I looked no further and saw no other review.
- The brief: nothing in it was wrong. One caution: `geom-brep`'s integration tests are one binary of 223 files, so "light" holds for the lib only.
- Nothing from memory was used; the index was empty.