# Unit: a loop on a cylinder is read by the same reader, on the unrolled face

Row (P1): `work/scalar/a-mean-width-or-thickness-is-not-a-distance-margin.md`, "The design for the sites that stand", **unit 4, the cylinder**. The spline face's reader (`spline_trim::chart_side`) is the unit after yours. Rule: `docs/DESIGN.md` `[topology.operators]`, "Which way a loop turns". The reader: `crates/topo/src/loop_winding/turn.rs` (PR 10435; read its body, and the module docs in full). Common brief: `briefs/implementer-common.md`. Branch `scalar/a-cylinder-loops-turn-is-read-unrolled` from `origin/main`, once PR 10435 is on it.

**Today** `chord_join::chart_island_winding` reads which way an island's run turns on a cylinder wall. It sums the chart's area in closed form over the run's lifted images and the closing section, divides twice that by the boundary's length, and holds the quotient against ε as `LoopWindingRead::RingRun`. A mean width is no distance: an island 5ε wide that nothing within ε can turn over refuses, or reads `Zero` and ends as a desync (`boolean::join::ring_run_turn`).

**What it is to do.** Ask the reader's question on the unrolled face, `(R·u, v)`, in metres: is there a point that the loop winds round and that every edge stands clear of, or an area past what a movement can change. One reader and one refusal, with other carriers, and not a second reader beside the first.

## Report to me before you build the rest

Send a short message (`send_message` to `@parent`) once you have answered these. Go on with what does not hang on my answer.

1. **What a movement by ε in space is on the unrolled face.** A point of the loop may move off the cylinder by just under ε, and the turn is that of the loop's image on it. My guess is that the image moves by at most `ε·R/(R − ε)` or so, which is ε for any `R` that is large against ε, and needs a word where it is not. Check it, say what the distance in the chart has to be, and whether the area's `ε·P` holds as it stands. A distance across the unrolled face is an arc and not a chord: say which of the two the proof needs.
2. **What the reader needs of an edge.** It asks an edge for points, a bound on a piece's length, and its share of the area, off a `Curve3` with `Side` and `Region`. Your edges are lines and harmonics `v = a + b·cos(u − φ)` in the chart, the closing one among them, and a junction gap between two images. Say how the reader takes them with the least new surface: a trait or an enum of carriers, a closed form for each, no sampling where there is a bound.
3. **What a fitted image does.** It is refused today as an invariant ("reads a linear azimuth channel"). Say which bodies reach it, if any does.

## Then

- **Keep what the closed forms were bought with.** The exact closing section is load-bearing (`verbs_germarms::a_thin_bar_turned_about_two_axes_gets_through_the_join`; its doc gives the counts), and so is the anchor that keeps the sum's conditioning.
- **The run that goes back along its chord** is asked for first, off its edges and records (`folds_back`), and stays so. After it the plane has one question with two attempts (`planar_run_turn`: the turn, else whether the corners stand on the chord). See whether the cylinder's arm can be the same function; the desync that stands in its `Zero` arm today is what goes.
- **The face's sense** turns the chart's sign once. A row on a reversed wall holds it.
- **The refusal** is the plane's, `LoopTurnUnread` with its three reasons, and what a person can do.
- `path_island_winding` and its kin sum no area: not in the unit. Nor is `chart_side`, but say in the PR what of yours it can use.

## Done when

- `chart_island_winding` divides no area by a length. `LoopWindingRead::RingRun` is the spline chart's alone, and its doc and `docs/predicate-dimension-audit.md` say so; DESIGN's *Not yet* names what is left.
- Rows, at `f64` and `Interval`, at ε 1e-6, 1e-9 and 1e-12, each both ways round and on a wall of either sense: islands 1.5, 2.5, 5 and 9ε wide along the axis and round it; one with a wide end and a thin tail; one that crosses the seam; one on a wall of small radius (10ε, 1000ε). Each reddens under a mutant that you name.
- The row that holds the promise: islands moved in space by just under ε, at random and by the worst movement you can find, never turn over where the reader reads.
- Bodies followed **to their verdict**: a bar of 5ε standing on a wall, and a slot of 5ε in one, through the three Booleans, on main and now, checked at rest and by volume. An answer that turns into a kernel defect later is worse than the refusal it had: stop there and tell me.
- Counts from `topo`'s and `sweep`'s suites, by an instrument that is not in the diff: islands read before and after, refused, and any read the *other way*, each by name.
- The cost of one reading beside today's.

Coupled lanes: the section's area (`splitting/join.rs`, `sweep`'s contact cap) and check 6's refusal (`validate.rs`) run beside you.

Letter H, DUAL: two reviewers on one frozen head. A turn read the wrong way builds a face inside out.
