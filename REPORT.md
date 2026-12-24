# Review of PR 10256 (r2) — "Shell a box with some of its edges rounded, closed and open at the top"

Head reviewed: `610abdf3432003cbb6c7eeea4072d7072e620df0` (the orchestrator moved the freeze from `f4e61c30d` mid-review; what was measured only on the old head is marked). Probes: branch `shell/review-10256-r2`, `crates/sweep/tests/probe_r2.rs`.

## Verdict: APPROVE-WITH-FIXES

No MAJOR. Every body I could get the doors to build was valid and had the right volume; every other input refused. The fixes are about what the rows pin and about the PR body.

## MAJOR

None.

## MINOR

**m1. The conic arm of `offset_derive::line_crossing`, added in the last commit, is pinned by no row.** DEMONSTRATED, sure.
Mutant M2d (skip the `carrier.conic()` arm, so every crossing takes the plane-root path): `shell_rounded_box` 6/6 pass, topo `offset_derive::` 21/21 pass. Mutant M2b (in `solve_corners`' new block, never cross a line with a conic at all): 6/6 pass, volumes unchanged. The floor corner is placed by its two trimlines crossing each other; the ellipse × line crossing, the one the commit title names, changes nothing any row reads. The arm also returns `param_near(line.at(s), seed)` with no reading that the pierce point is on the conic, in its span, or near the seed: it leans wholly on the caller (m2).

**m2. Nothing pins that a line and a carrier that pass over each other refuse.** DEMONSTRATED, sure.
`line_crossing`'s doc says "The caller holds the answer to the line". The caller does so by pushing `line.foot(at)` as a second point, so `corner_apart` compares them. Mutant M2c (push `at` only): 6/6 rows pass, and my eleven general-door rows (`the_floor_corner_moved_by_parts`) answer identically. So "takes a line and a carrier as crossing within the tolerance" is held by one expression that no test can turn red. I found no door input that reaches the block with edges that miss (see claim 2), which is why this is MINOR.

**m3. The PR body's Verification section is unfinished at the frozen head.** sure.
It reads "The suites are running on it, and this section will list them". At `610abdf34` the body claims only clippy, gates, fmt and lint. What I ran there: the six `shell_rounded_box` rows pass, `offset_derive::branches` 2/2, `offset_derive::` 21/21, `rustfmt --check` on the two touched Rust files, `scripts/work.py lint` ok. I did not run clippy, `scripts/gates/`, the ε rows or the full topo/sweep suites.

**m4. The Interval scope in the body and the row is narrower than the fact.** DEMONSTRATED, sure.
Body and row say "two bottom edges that meet, or all four" refuse at `Interval`. Every selection with a mitre does: also three bottom edges, a vertical edge with the bottom edge it meets, and (old head) all four top edges closed. Same sentence each time ("whether the offset face and its edges land where they should is undecided"). The row's number is also off: it records enclosure `[0, 3.0e-8]`; I read `[0, 4.7e-9]` at `610abdf34` and `[0, 2.4e-7]` at `f4e61c30d`, at the witness tolerance.

## NOTE

- **n1 (old head only, fixed).** At `f4e61c30d` `nearest`'s "A branch over a span is measured on that span" was false for a line and a circle: `foot_within(..).gap()` is the whole carrier's for the closed-form kinds. Measured: a point 0.1 off a line and 4 past its span read 0.1, not 4.0012. `610abdf34` reads `distance_within` first. Mutant M1 turns both new unit rows red.
- **n2.** A tangent wall moved alone into its round can never take "the crossing solve" the body names: the two roots are mirror images about the old corner, so `offset_axial_branch` always ties ("the two azimuths stand the same distance from the corner"). Measured for the front wall, the floor and the round, at ±1 mm and ±1e-7. A refusal, and true as far as it goes, though the root is decided by which side the wall's face lies on. likely.
- **n3 (not this PR).** At the general door, a floor moved alone 1 mm into the two rounds refuses "the moved surface only touches the neighbour there". It cuts them. The sentence predates the diff.
- **n4.** `one-top` opened refuses with two different sentences by thickness (0.5 mm: "does not cut this corner's circle transversally"; 2 mm: "carries the line where two flat faces meet across a curved face"). It is the PR 10226 case, so not reviewed; noted because the body quotes one sentence for that case.
- **n5.** A floor moved 5e-10 less than the rounds it touches builds (inside the zero band), 3e-8 less refuses. As designed.

## The claims

1. **`nearest` on its own span — held** (at `610abdf34`; fell for lines and circles at the old head, n1). Ellipse spans are `(−h, h)` and `(h, h+π)`, increasing, and the second runs past π: `foot_within` re-branches the seed about the span's middle, and `distance_within` reads a circle by dot products, so no wrap. Two arcs sharing the node nearest the middle tie and refuse (`BranchesTied`), a unit row. The three `whole` callers (two planes' line, coaxial circles, cone × torus) pass `None` and read as before: by inspection. Dropping the span after the choice: the ends are rooted from the old corners' seeds, and every mitre body I built (two, three, four bottom edges, vertical with bottom, closed and open, three thicknesses, posed) came out to its volume within 3e-20 (1.1e-16 posed). No wrong arc found.
2. **`solve_corners`' block — held as to wrong corners, not settled as to proof.** I could not make a door reach the block with edges that miss: with the rounds, floor and walls moved unequally (five combinations, 0.5 mm and 3e-8 apart) the edge derivation refuses first; moved together in or out the body builds to the differential volume exactly. The covering argument is sound where the points agree: a point on `inc.carrier` within tolerance of `line` is within tolerance of all four sides. `continue` swallows every verdict, not only `Graze`: where one pair fails and another succeeds, the failed edge's end is not rooted and its sides may be covered through the other pair; I found no input for it. Order: every crossing's points go to one pairwise check, so placement does not depend on order; `corners.solved` can hold two entries for one edge end (one per line), and which is used does. Unpinned: m1, m2.
3. **`read_ends`' witness — held.** A tangent edge is transported only where both sides move alike; apart by 3e-8 it refuses before `read_ends` (general door), and the axial door refuses all eighteen one-face moves. Mutant M3 turns `VerticalAndBottom` and `TwoBottomThatMeet` red at certification. I did not read what certification asks of a tangent pair beyond the witness.
4. **`solve_corner`'s carry — held.** The carry is taken only where the moved plane reads Zero at the carried point, so the point is on the plane and on the solved profile whichever pair set `touches`. Faces moved alone: all refuse, none carried (n2). With the residual check removed (M4c) the unit's rows stay green but a later gate still refuses every one-face move ("an edge's new curve is 0.001 m out of agreement"). t near, at and past r: 3.9 mm builds right, r ± 1e-9 refuses undecided, r and above refuse "use a wall thinner than the face's radius". A concave round alone (L bar, inside fillet): builds right closed and open at r 0.5/t 0.1, r 0.5/t 0.45, r 0.05/t 0.2 (|diff| ≤ 3.6e-15 on 3 to 9 m³); t 0.6 refuses on wall thickness.
5. **"Whichever edges" — held, bar unequal radii.** Thirteen further selections at 2 mm: opposite bottom, three bottom, one/two adjacent/two diagonal/three/four vertical, vertical with a bottom edge meeting and apart, three at one corner, one top, all top, all twelve. 23 of 26 build valid with |diff| ≤ 3e-20; the three refusals are openings beside a tangent round. Unequal radii at one corner: the fillet refuses to build it in all three orders I tried, as the body now says.
6. **Posed and Interval — held with m4.** Turned 0.7 rad about (1,2,3) and moved to (300, −400, 200) m: the same 23 build, |diff| ≤ 1.1e-16; the same three refuse. (1000 m is the session box's wall.) Interval: every selection without a mitre builds and its enclosure holds the f64 differential volume; every mitre refuses undecided.
7. **Rows go red — held for the four changes, not for the last commit.** M1 (ignore the span): Bottom, TwoBottom, both unit rows. M2 (no crossing block): Bottom, TwoBottom. M3 (old witness): VerticalAndBottom, TwoBottom. M4 (never carry): OneBottom, OneVertical, the creased bar. Surviving: M2b, M2c, M2d, M4c (above). The closed forms are independent and right: mitre `2r·off − r³(5/3 − π/2) = r³/3`, which I integrated separately (kept section `s² = r² − (z−r)²`); ball `r³(1 − π/6)`; the bar's `r²(sin θ − ½(θ + sin θ cos θ))`. I also checked every body against a second reference that shares nothing with the shell: the smaller block filleted at `r − t`, measured.
8. **Verification and sweeps — partly.** Verification: m3. Sweep 1 (stale tangent witness): the `param_start`/`param_end` search matches assignments, not struct literals; `offset_axial.rs` builds its spec with `param_start: t0` and restates through `offset_restate::restate`, which does repin, so nothing hides there. Sweep 2 (dropped span): true for topo; `replace_face.rs` has a test that filters to `Closed`; `geom-brep`'s `pair_section.rs` `carry` reads `Span` and is outside what the body claims.

## Deviations

- Reported: the Interval refusal, the 80° crease, unequal radii, `read_ends` not asking the must-carry rule (logged on its row).
- Silent: m3 (verification pending at freeze), m4 (scope and number), the conic arm having no row (m1).

## Rubric

- **Idiom and structure: 3.** The four fixes are small and local; `Branch` as a bare tuple alias, a tuple parameter `(arms, touching)` to dodge an argument count, and a block gated on `points.is_empty()` that stands for "all charts share a normal" are each a step short.
- **Test quality: 3.** Volumes to closed forms within 1e-15, each of the four changes caught; but the newest code and the one guard the author is "least sure of" have no row, and no row asserts a refusal.
- **Doc and comment honesty: 4.** Comments state invariants and are true at the head; the body is candid about what refuses. Marked down for m3 and m4.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8.

- **S1 (matters most; Q1).** `crates/topo/src/replace_face.rs` `read_ends` now writes `plan.spec.carrier.mid_point(t0, t1)` for a tangent witness, the rule `offset_restate::restate` already spells (`witness: carrier.mid_point(t0, t1)`), beside `selector.repinned` likewise in both. The fix for a stale copy is one more hand copy of "a description follows its range". Class: every site that changes a spec's range; I would look at `replace_face.rs` near 3939 and 4523 too. likely.
- **S2 (matters; Q3).** No row in the unit asserts a refusal: not a mid on a node at the door, not edges that miss, not a wall off its ruling. Every new guard (`corner_apart` on the line, the azimuth residual) is only ever seen passing. sure.
- **S3 (matters; Q2).** `solve_corners`: the comment says "Every surface here touches every edge it does not hold", but the code tests `points.is_empty()`, which is also true where every surface was skipped as non-analytic or every spline root was passed over. The comment states a premise the condition does not establish. likely.
- **S4 (Q2).** `line_crossing`'s "The caller holds the answer to the line" is an invariant kept by convention, with one caller. sure.
- **S5 (Q3).** `one_round_beside_a_creased_wall_shells_closed` does not call `validate_geometric`, which the other five rows do, and its tolerance is 1e-9 on 18 m³ where theirs is 1e-15. unsure.
- **S6 (Q7).** `offset_axial::solve_corner` reuses the label `"offset_axial_azimuth_residual"` at a third site with a different meaning (a gate to a fallthrough, not a verification). Statistics keyed by label mix them. likely.
- **S7 (Q7).** `touches` is collected over the whole vertex group's tangent pairs and matched by the plane's key alone; that it is safe rests on the residual read after it, which the comment does not say. unsure.
- **S8 (Q5).** `nearest`'s doc says a tie is refused "as `BranchesTied`"; an edge whose middle is on a node now refuses that way by design, and the user's sentence ("two branches of the section lie equally near the edge") gives no recourse. unsure.
- **S9 (Q6).** The body's "The sentence does not say what to change" (80° crease) is a disclosed shortfall with no row. likely.
- **S10 (Q8).** `.config/nextest.toml` carries per-row timings in a comment ("this box, debug") that nothing re-takes. unsure.
- **S11 (Q4).** `offset_axial.rs`' module doc changed "TANGENT junction" to "TANGENT profile" in the paragraph on what the meter refuses; with the carry, a tangent wall no longer reaches that meter at all, and the paragraph still reads as if the meter were the answer to tangency. unsure.

## Executed

- Probes (`probe_r2.rs`, all on `610abdf34` unless marked): 16 selections × closed/open at 2 mm; posed; 7 thicknesses × 8 selections (old head) and × 3 mitre selections (new); Interval × 17 selections (old) and × 5 (new); a concave round; 18 one-face moves at the axial door; 11 part moves at the general door; a line's gap over a span (old head).
- Mutants by an environment switch in `topo` (not committed): M1, M2, M2b, M2c, M2d, M3, M4, M4c against the six rows; M1, M2b, M2d against topo's `offset_derive::` rows; M2c against the part moves; M4c against the one-face moves.
- Not executed: clippy, `scripts/gates/`, the ε = 1e-6 and 1e-12 rows, the full topo and sweep suites, editor-core, the viewer, Python. Certification's reading of a tangent pair was not read.
- Isolation: I read no other review branch or log. A build warning showed the name of `crates/sweep/tests/review_chamfer_r1_probes.rs`, a file of main's tree about another unit; I did not open it.
- Start 2026-12-23 23:06 UTC, end 2026-12-24 00:50 UTC, with a pause at the account's usage limit in between.
- Tokens: input missing, output missing, cache write missing, cache read missing.
