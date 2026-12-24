# Review of PR 10437

**Verdict: APPROVE-WITH-FIXES.** I found no cover that misses its face. The fixes are text, two test gaps and one undisclosed class of face that still covers its whole ball.

Frozen head `f02b64396c`, merge base `f4e095300d3`. My probes are on `boxes/tilted-circle-review-dirqvzm` at `7901e9cf1f`.

## Findings

1. **MINOR, DEMONSTRATED, sure. Thin faces still cover the whole ball, and neither the body nor a row says so.** Site: `cover/stretches.rs`, `area_sense`, `STRETCHES`.
   - Curved loops with too little area never decide within the budget, so the face keeps its ball.
   - On a unit ball, a crescent between two planes `1e-3` rad apart, and a tilted slab `1e-3` thick, cover `[-1, 1]` on all three axes. So does every thinner one I tried, down to `1e-6`. At `1e-2` both are narrower than the ball.
   - In the chart alone, a lens between two cosines decides at width `1e-5` and not at `1e-6`.
   - This is sound, but slivers are an ordinary result of booleans. The body's "What is still left on its ball" and the closing note of `sphere-operand-box-is-the-whole-ball` ("Two shapes still cover the ball") both omit it.

2. **MINOR, DEMONSTRATED, sure (ratio only). Those undecided faces are the dearest to read, and they buy nothing.**
   - Unoptimized, one cover read took 1.8 to 6.9 ms on the thin faces that keep the ball, against 0.07 to 0.28 ms for a small tilted cap. Other probes were running, so trust the ratio and not the values.
   - The body's cost table has no such row.

3. **MINOR, DEMONSTRATED, sure. The budget is not 256 stretches.** Sites: `STRETCHES`'s doc, `area_sense`'s doc, the body ("cut, up to 256").
   - The count is tested before a round that can cut each stretch in 8. My lens probe ended at 1,024 stretches; by reading, up to about 2,040 are possible.
   - It ends, and it is sound. The number is wrong.

4. **MINOR, DEMONSTRATED, sure. "A harmonic image's box is exact" is false as stated.** Site: `StepRead::spanned`'s doc.
   - `harmonic_span_box` adds a chord charge `M·h²/8`. For `cos t` over `[0, 2]` the box's low end is `-0.917`, and the true minimum is `-0.416`.
   - It is exact on the channels this window reads (isolines, and a cylinder's `u`), so nothing breaks today. The sentence was moved here from `latitude_window`'s old doc.
   - A free harmonic channel gets a looser window here than the stretches would give it.

5. **MINOR, DEMONSTRATED, sure. An unsound mutant of the shoelace stays green in every row I ran.** Site: `area_sense`, closure `under`.
   - Reading each chord at its start's level (`2·p.y` for `p.y + q.y`) passed 8 `sweep` rows (the cover suite and `pair_doors_read_apart`) and 83 `topo` rows (`stretches::rows`, `boxes`, `separating`, the chart-window rows). I did not run it against the full suites.
   - Its error is `Σ Δu·Δv`, which falls as `1/n` while the slack falls as `1/n²`, so it can decide a wrong side.
   - The likely reason it passes: isolines have `Δu·Δv = 0`, and the curved loops in the rows are symmetric. An asymmetric loop, a curve against a sloped line, is missing.

6. **NOTE, DEMONSTRATED, sure. The window's bound has a gap in its rows.** Site: `Stretch::window`.
   - `min(a, b)·dt` scaled by 0.25 passes the same rows. My random row goes red on it. Scaled by 0.15, `a_tilted_circles_window_holds_it` goes red.

7. **NOTE, BY-INSPECTION, likely. A side reader is missing from the row that lists them.** Site: `spline_trim.rs`, `chart_side`, `area_terms`, `AreaForm::Strip`.
   - It is a second "signed chart area as chords plus a per-piece bound, cut until decided", with the strip form for winding loops.
   - `which-side-or-pole-a-face-holds-has-several-readers`, which this PR edits, does not name it.
   - It already bounds a net piece from its own control box with no restriction. That is the first lead that `a-face-bounded-by-a-nets-image-covers-its-whole-carrier` proposes as new.

8. **NOTE, BY-INSPECTION, unsure. The new early return may be looser in one case.** Site: `bounded_chart_window`.
   - It says that "the rings only take from" the outer loop's area. On a sphere that rests on which loop is called outer. If a hole were, the old summed reading could have given a zone and this gives the ball.
   - I found no case: slabs between two seamless tilted circles read a window in every order that built.

## The twelve claims

1. **Every cover holds its face: held.**
   - About 127,000 carrier points of cut balls, placed in or out by the cutting bricks and not by a kernel door: 0 misses beyond `1e-9·scale` plus 20 times the band's zero width. The largest distance was `3.6e-14`.
   - The set: 1, 2 and 3 cuts; both senses (the block less the ball); circles `3e-5` to `3e-2` from a pole; radii 0.01, 1 and 60; a turned pose on every third body; `Interval` on one cut. Edge samples and a per-face check through the containment door also held.
   - Ring tori: 0 misses, but few bodies (4 at `f64`, 3 at `Interval`, counting one-cut and two-cut bodies and not their dishes). Many ring runs hit my time limit. The one stack I sampled was in marched plane–torus sections, outside this diff.
   - Lemon: 8 one-cut bodies and 22 dishes, 0 misses. Apple: 5 and 5, none of them narrowed, so an apple's new window is **not settled** by my probes. Most spindle cuts refuse (`CurvedPairUnsupported`).
2. **The slack: held.** Rederived: with `r = m + h`, `r × r′ = m × (h′ − h) + h × h′`, at most `|m_u|ΔV + |m_v|ΔU + ΔUΔV/2`, times `∫ s ds = dt²/2`. Over 20,000 random harmonic stretches the area reached 0.43 of the slack.
3. **The window: held, but for the "exact" sentence (finding 4).** Rederived; the sharp bound is `ab/(a+b)·dt`, never more than `min(a, b)·dt` and never less than half of it. Overshoot reached 0.43 of the bound. The box intersection and the early return are sound member by member.
4. **`rate_box`: held, by inspection.** I checked the spiric wall's `u′` against `atan2(f, d)`, and the projected sphere and torus quotients. A divisor not decided positive refuses. An arc rim off its arc reads its rate from 0. A spindle's spiric is off its regime, states no rate, and decides no side.
5. **`area_sense`'s side: held.** Dropping the gaps goes red in four rows. Dropping the closing step's turns, or reading only the first loop, goes red in one `topo` row alone, `a_seamless_zone_lies_between_its_two_rims`.
6. **At every scalar: held, with a caveat at `f64`.** There is no margin at `f64`. A curved loop cannot reach rounding, because its slack leaves it undecided near `1e-6`. A straight-only loop has no slack: strips decided rightly down to width `1e-16`, and read no side at `1e-17`. A flip on a complement would give a cover of only the sliver, which is the worst outcome, but it needs a face far thinner than the band. The old code had the same exposure. `Interval` and duals: by inspection, plus the `Interval` probes above.
7. **Cutting and budgets: soundness held, the number broken** (finding 3), and the worst case is costly (finding 2).
8. **`apart`: held, by inspection.** Each item asks only for its own face; an edge, circle or ball never uses the cache; the clone is the same value at any scalar; a missing cover is cached as missing. Always using slot 0 goes red in `separating::tests`.
9. **Verdicts: held.** The two parts lie in disjoint boxes (`z ≥ 0.6` and `z ≤ 0.25`), so they are apart by 0.35, and the volume check stayed. The other changed rows still hold their subject, except as noted under Style on `pair_doors_read_apart`.
10. **Cost: confirmed.**
    - Release, 80 random double cuts, run twice: 4.07 and 4.04 s at head, 3.43 and 3.54 s with projected images not read by rate. That is about 16%. Another build was running.
    - Cover reads: 37 to 39 µs against 7 µs.
    - No small change recovers it: dropping the halving, or skipping the box where the overshoot is small, saved 1 to 3%.
    - A cover memo per body within one operation is the real lever, and its row is filed. The gain is worth 16%. Leaving nets out is reasonable and disclosed, but see finding 7.
11. **Closed rows: the torus row is finished. The sphere row is not quite**, because of finding 1.
12. **Tests can go red: mostly.** Findings 5 and 6 are the gaps. Never reading the last halving's stretches goes red in `a_tilted_circles_window_holds_it`.

## Spec deviations

- Reported: nets left out, circles through a pole left out, `sphere_region` weighed and declined.
- Silent: thin faces (finding 1); the budget's true size (finding 3).

## Rubric

- **Idiom and structure: 4.** One list of stretches serves the side and the window, and `cover.rs` loses about 400 lines.
- **Test quality: 4.** The new cover rows sample real faces in poses and at `Interval`; two unsound mutants pass the rows I ran.
- **Doc and comment honesty: 3.** The derivations are true, but "exact", "256" and "two shapes still cover the ball" are not.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only for `cover.rs` and `stretches.rs`.

- **Matters most. Q1, likely.** `cover/stretches.rs` `area_sense` beside `spline_trim.rs` `chart_side`: two adaptive signed-area readers with different piece bounds, budgets and strip forms, neither naming the other. A third spelling of the strip sum is `geom_brep::props::strip_area`. The PR body compares only `sphere_region`. I would look next in `chart_region.rs`.
- **Matters most. Q7, sure.** Two cutting policies run over one list: up to 8 cuts by slack ratio, then halvings by a 64th of a radian. Four constants (`MOST_CUTS`, `STRETCHES`, `TURN_ROOM`, `TURN_HALVINGS`) govern them, and only `TURN_ROOM` has a stated meaning. Nothing says why 256 or 8.
- **Q2, sure.** Above its tests, `stretches.rs` has 91 doc lines in 396. The proofs of `slack` and `window` earn their place. The last two paragraphs of `area_sense`'s doc describe how fast the cutting converges and could be a line.
- **Q3, likely.** `pair_doors_read_apart.rs`, the ring-lumps row: it used to go red where a door read a torus face by its cover alone. The new sentence claims only "read by its carrier", so that discrimination is gone. `session_box_reach.rs` found a new pose to keep its own; this row did not.
- **Q5, likely.** `props_sphere_cap_door.rs` says that a window "is read to a 64th of a radian past the image's own places". After 8 halvings the code stops whether or not that is met. The closing note of `sphere-operand-box-is-the-whole-ball` says the same.
- **Q2, sure.** `cover.rs`, the docs of `poles_held` and `periodic_chart_window`: two lines run far past the wrap.
- **Q7, unsure.** `chart_boundary` builds a `LoopRead` inside a `matches!` guard with a `mut` closure binding. It is hard to read.
- **Q7, unsure.** `PeriodicChartWindow::open_loop` still guards a second loop that only test rows send. The several-readers row already records it.

## Probe rows worth keeping

- `cover::stretches::random_rows::a_random_harmonic_stretch_is_within_its_slack_and_window` (`crates/topo/src/cover/stretches.rs`, 1.3 s unoptimized): red on the 0.25 window mutant. It would need the slow set or a smaller count.
- `crates/sweep/tests/zzprobe.rs`: `ball1`, `ball2` and `ball3` sample cut balls against the bricks. `special` prints slabs, crescents and small caps; pinning a `1e-2` crescent as narrower than its ball would hold finding 1's boundary.
- Not written: an asymmetric loop for finding 5.

## What I ran, and what I did not

- **Ran:** the probes above; 9 mutants against 8 `sweep` and 83 `topo` rows, and the 0.15 one against 5 `sweep` and 80 `topo` rows; an unmutated baseline of both; a release timing.
- **Did not run:** the full suites, other ε rows, clippy, the gates, duals. The PR is a draft, so the hosted `gate ok` passed with its test and lint jobs skipped. The evidence for the suites is the body's own local run, which I did not repeat.
- **Conduct:** one release build held the build slot for about 25 minutes, past the 20 asked, and wrote its target inside my checkout, since removed. While checking on processes I saw the command line of another build on this machine, `cargo test -p sweep --test zzmt`, probably the other review's. I saw only its name.
- Start 06:43 UTC, finish 08:12 UTC. The longest wait for the slot was about 4 minutes.
