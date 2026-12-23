# Unit: a planar loop's turn is read off a ray, then off its area

Row (P1): `work/scalar/a-mean-width-or-thickness-is-not-a-distance-margin.md`. Its section "The design for the sites that stand (2026-12-23)" is the design, and you build **unit 2** of its list. Text: `docs/DESIGN.md` `[topology.operators]`, "Which way a loop turns is read wherever …", approved by Ev on PR 10034 (2026-12-23). Read that PR's body and all its comments. Common brief: `briefs/implementer-common.md`. Branch `scalar/a-loops-turn-is-read-off-a-ray-then-its-area` from `origin/main` (at or after `c027ca6f00f`).

**The rule.** Which way a loop turns is read wherever no movement of its points by less than ε could reverse it. Elsewhere the reading refuses, and names two edges that such a movement could bring together.

**In your unit:** the reader itself, on a plane, behind `crates/topo/src/loop_winding.rs`'s doors (`planar_loop_winding`, `planar_loop_winding_decided`, `planar_run_winding_decided`, `closed_curve_winding`), and so whoever reads through them: the join's ring lane, `loop_holds_outer`, `merged_outline_ring`, the splitter's `loop_sense`, check 6 on a plane, the fate cut. The mean width goes from those doors.

**Not in it:** the copies of the sum in `certify_section_area`, `sweep`'s `loop_turn` and `contact`, and check 6's refusal where a turn is not read (unit 3); charts (`chart_side`, `chart_island_winding`, through `winding_refined`: they keep their mean width until unit 4); `chart_region`, `props`' signs and `face_extent` (5 and 6). Where check 6 passes in silence today it still does, but it may not start to call a loop a defect that it passes today.

## Report to me before you build the rest

Send a short message (`send_message` to `@parent`) once you have answered these two. Go on with the parts that do not hang on my answer.

1. **What proves that no movement reverses a loop.** My argument, for you to check and not to trust: let `q` be a point that the loop winds round and that lies ε or farther from it. No movement by less than ε carries the loop over `q`, so the moved loop still winds round `q` the same way. So one such point is proof, and a loop with none can be reversed. A ray's reading must therefore hold such a point, and say where. For the area: a loop with no such point lies whole within ε of itself on its inner side, and for a simple loop that strip has area at most `ε·P − π·ε²` (Sz.-Nagy), so `A > ε·P` is proof, and the row's `ε·P + π·ε²` asks for more than it needs. Find out what holds of the loops that an operation really reads: with arcs and other curves, and with a boundary that touches or crosses itself while it is being built. Where a loop is not simple, say what you ask in its place, or that it refuses.
2. **What a ray owes.** The design has it read in band and definite at K·ε, as the shell's does, and lets the pair's own distance decide. Check that against 1: a ray that reads must not be able to read a loop that a movement reverses. A ray that reads nothing costs only time, since the area is asked next.

## Then

3. **Structure first.** What a loop runs back along is left out before anything is measured. PR 10104 (`scalar/a-run-that-folds-back-is-known-by-its-edges`, not merged yet) builds that for the ring lane and touches `loop_winding.rs`, `join.rs` and `chord_join.rs`. Read its branch now, start with the reader, and take the ring lane last: when that PR lands, merge main and build on its functions. It has one question of its own where the area reads zero (every corner of the run within ε of the chord: the run bounds nothing, and the record orders it). With your reader there is no zero, so the question is asked where nothing reads.
4. **The refusal.** Typed: two edges and their distance, and what a person can do (`[tolerance.recourse]`). Today the Boolean ends in `SelfCheck::RingWinding`, which says that this may be a kernel bug, on a model that is legal. That goes for this cause and stays for a real contradiction.
5. **What is recorded.** The rays and the area are tries of one reading, so they go through `k_stats::read_in_turn`, as `side_reader` does, and the node holds the turn once. The predicate's margin is no longer a mean width: `docs/predicate-dimension-audit.md` F4 says what it is now.
6. **Every scalar.** Certified at `Interval` and over a box: the reading holds for every member. At a dual, read as today's doors do.
7. **Cost.** Rays are asked first, for every edge in turn. Measure what the reader adds on a Boolean with large faces (`heat_sink_fins`, `die_pips`, and one that you make with some hundreds of edges on a face). If the area alone would read nearly every loop for much less, tell me the numbers. Do not change the order on your own.

PR 10159 (`scalar/a-claim-on-a-volume-states-its-tolerance`) builds the same idea for a volume (`crates/geom-brep/src/boundary_move.rs`). Read it for its form; share code only if it truly is the same question.

## Done when

- No door named above divides an area by a perimeter, and the *Not yet* in DESIGN's bullet names only what is left.
- Rows, at `f64` and at `Interval`, and at ε 1e-6, 1e-9 and 1e-12: a wide end with a thin tail; a wedge; strips of 5ε, 2.5ε and 1.5ε (the last refuses and names its two long sides); two arcs that meet at both ends and part by 5ε, and by 1.5ε; a triangle with sides of 12ε; a loop that encloses nothing; a crescent and a circle; each both ways round, on a face of either sense.
- A row that holds the promise itself: loops moved by just under ε, at random and by the worst movement you can find, never turn over where the reader reads. It reddens when the widening is taken out.
- A row that every loop whose edges are all definitely apart is read (the row's "Owed by the builder"). If you find one that neither the ray nor the area reads, stop and tell me.
- The loops 10 to 15ε thin from PR 10043's review extrude, and a Boolean on them no longer ends as a kernel defect.
- Counts from `topo`'s and `profile`'s suites, before and after: loops read, refused, and any that is read the *other way*. Each of the last is looked at by name.
- Each new row reddens under a mutant that you name.

Letter H, DUAL: two reviewers on one frozen head. The row stays open for units 3 to 6: I keep it.
