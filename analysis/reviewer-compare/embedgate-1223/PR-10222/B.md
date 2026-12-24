# Review report, PR 10222

**Verdict: NOT-MERGEABLE-AS-IS.** One MAJOR: the arm certifies a pair that crosses almost 2ε deep, and a row pins it. The rest of the proof held up.

Frozen head `82b5fed178`. Line numbers are that head's.

## Findings

**MAJOR 1. The two faces' depths are each conceded ε, so together they cross by up to 2ε.** `crates/topo/src/injective/quadric.rs:272` (called once per face); docs at `:46`; pinned by `quadric/rows.rs:289`. Sure; demonstrated at the arm.
- DESIGN says how far the lower orders could "carry them across **each other**" is conceded only within ε. The README calls it "one distance". Here each face gets a full ε on its own side of ψ. With a carrier as separator only one face moves, so the doubling is new.
- Run on the row's own walls (curvatures 1 and ½, the second opening at slope `s`, ε 1e-9): row share 0.999 reads `Parted` in both poses. The walls are swapped by `s²` = **1.998 ε** at x = 8.9e-5, and cross again at 1.8e-4. Share 0.6 gives 1.2 ε, also `Parted`.
- So the sentence at `:46`, that this is DESIGN's concession, is untrue.
- The edge's height adds to it. With the two walls' own copies of the edge pulled apart by 0.45 ε each, the pair is still `Parted` at a gap of 2.88 ε. The README holds the edge's error separately, so I count only the depths as the breach.
- Reach: I built no body that shows it. Tier 3 decides the end's sine at its reach within ε, which normally leaves a far smaller depth. By my estimate it needs a wall whose run is many times its curvature arm.

**MINOR 2. A sound pair is refused for a crease anywhere in the chart.** `quadric.rs:149`, `:320`. Sure; demonstrated.
- `smooth` asks the whole surface, not the cell. A wall creased at x = ½ reads `Never` over cells x ≤ 0.4, 0.1 and 0.01, where the same quadric parts the pair.
- So "every cell that holds the point reads the same" is false for this case. The windowed question exists: `NurbsBoxes::first_order_continuous_in`.
- It is filed nowhere: neither the open row nor the new P3 names it.
- Lofts cut their walls at C⁰ knots. Lune lofts of two sections, and of three at v-degree 1 and 2, all hold, so I know no loft that reaches it.

**MINOR 3. Several guards have no row.** Sure for the survival; demonstrated. The 12 rows in `rows.rs` stay green with each of these broken alone (I did not run the body row under them):
- the rate's turn along the edge dropped, so the rate is read at the stretch's middle only (`:236`). This is a soundness guard: a rate that is zero mid-stretch and past ε at its ends has no row;
- the bend's greatest magnitude used in the depth instead of its least (`:271`), also soundness. The depth row's bend is constant;
- the first-derivative term of the edge's height (`:234`);
- the turn of ∇ψ in the second derivative (`:208`);
- ψ's cross term in `value`;
- the `ended` gate in `second_order_edge` (`injective.rs:3091`). The class row calls `between_splines` directly and misses it.

**MINOR 4. An end that tier 3 passed can be refused for its curvature.** `quadric.rs:53`, `rows.rs:212`. Sure for the arithmetic; the row demonstrates it.
- Each face bends off ψ by half the relative curvature, and each half must clear the band at the full run. A relative sagitta between one and two bands is therefore `Never`, though a carrier would certify it.
- Such pairs were refused before too. But "no depth could settle" is a limit of this separator, not of the pair, and the body does not say so.

**MINOR 5. Some pairs refused at once before may now spend the budget.** `injective.rs:3147`. Likely; inspection.
- A rectangle whose zero is `Corner` (two shared edges meeting at the end's vertex) falls to `Undecided`. Every smaller cell at that vertex presents the same way, so it splits to the budget. The doc says a smaller cell is left to decide it. I know no body that does this.

**NOTE 6. The suite is not all green here.** Sure; run. The body reports 9,314 of 9,314. On this box three `topo` lib tests fail, and all three fail the same way on `c05f211210`: `every_withdrawn_tolerance_stays_withdrawn`, `the_public_surface_door_is_read_only_outside_the_crate`, `production_reads_an_edges_curve_only_through_the_view`. Not this PR's, but the count needs a look.

**NOTE 7.** `JetFrame::about` (`geom-brep/src/ssi.rs`) falls back to a world axis when `first` has almost no part square to the normal, and its doc does not say so. The frame stays orthonormal, so this is safe. Sure; inspection.

## Claims

1. **Proof independent of the separator: held.** By inspection: the segments, the convexity, both sides, and knots of reduced smoothness on or inside the edge's stretch.
2. **Concessions: falsified** (MAJOR 1).
3. **`spline_jet`: held.** 51,840 component comparisons against point jets, on rational nets with double and single interior knots in a tilted frame, on `Interval` nets with point entries: 0 misses. Collapsed sides by inspection only.
4. **Asked only where it may be: held** by inspection, but for the untested `ended` gate.
5. **Only turns a refusal into a pass: held** by inspection. The old exit was always a refusal.
6. **The one-point question:** see MINOR 2 and 4.
7. **Rows:** 19 mutants, 13 red, 6 green (MINOR 3). Every guard I broke from the body's table went red.
8. **Text:** see MAJOR 1, MINOR 2, NOTE 6.

A fuzz of 500 random wall pairs gave 42 `Parted`, with a worst sampled swap of 0.72 ε. It did not find MAJOR 1, which came from the arithmetic.

## Ratings

- **Idiom and structure: 4.** Small and separate, with ψ chosen in `f64` and everything then decided by enclosure.
- **Test quality: 3.** Sharp thresholds and real must-refuse rows, but one pins the 2ε crossing, and two soundness guards are unguarded.
- **Honesty of docs and comments: 3.** Unusually open about limits, but it claims DESIGN's concession for twice that.

## Style

- **Q1, matters most.** PR 9191 agreed on `Psi::Quadric`. `Quadric` is instead a separate type whose `value`, `second` and `gradient_norm` repeat `Psi`'s for one more separator, and `off` is a second `curving` plus a depth. Likely. `quadric.rs:149` is likewise a second spelling of `first_order_continuous_in`. Sure. I would look for more crease questions asked per surface.
- **Q2.** The Taylor argument is written out in `quadric.rs`, `order_two.rs` and `bends_onto_face`. The per-face and per-pair readings of ε diverged between those copies. Likely.
- **Q3.** The depth row's doc derives `s²/2` per face and never states the pair's own gap, `s²`. Sure.
- **Q6.** The crease refusal is disclosed and not scheduled. Sure.
- **Q7.** `EndRead::Never` now covers "no depth decides it", "not built" and "chart creased". I would want them apart, since only the first is a fact of the pair. Unsure.
- **Q8.** `injective.rs` is 80,178 lines. The new submodule is the right direction, but `between_splines` still sits in the parent. Unsure.

Questions exercised: Q1, Q2, Q3, Q5, Q6, Q7, Q8. Q4 only for `EndRead`'s and `second_order_edge`'s docs.

## Not checked

- `topo`'s lib fast set was stopped at about 3,490 of 5,143, with only the three reds above. It ran on a tree carrying my env-switched mutants, switched off. `topo`'s integration tests were not run.
- ε 1e-6 and 1e-12; the carvetail fold; the gate branch; the `sweep` runs the body lists, beyond its new body row (green in 15 s).
- `geom-brep`'s own suite, clippy, the gate scripts.
- `spline_jet` over nets with wide entries.
