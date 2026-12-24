# Review report, PR 10284

**Verdict: APPROVE-WITH-FIXES.** No wrong certificate found. No MAJOR. Head b89e6d14d4, diff against `origin/embedgate/gate`.

Method: one instrumented scratch build of `topo` (17 mutants switched by an environment variable, plus my own fixture: the PR's horn with a mirrored nappe, either face sense, and arbitrary ties). Patch kept at `/tmp/scratch/scratchpad/r10284-instrumented.patch`; worktree restored.

## Claims
1. **Holds (run).** 24 combinations of nappe × face sense × between/complement × tie −1/+1/none, each over the three readings: read only where the face is between and the tie points at the curve. Dips that cross back inside the cell (lean 1e-6 to 0.1, cells of half-width 0.002, 0.02, 0.2): read only under 1 ε.
2. **Holds, with two unit-level exceptions** (MINOR 1, NOTE 1).
3. **Holds (run).** Both thresholds sit between 0.99 and 1.01 ε: beside an edge on slope × arm, at the vertex on the dip. Beside an edge the dip that slope allows is about 4e-9 ε. At the vertex the quadrant holds both legs whatever the dip, so nothing sums over two faces.
4. **Holds (run).** Each reading refuses exactly once the copy's far end is inside the cell (0.021 short reads, 0.019 refuses). Cells ±1 and ±2 turns on read the same.
5. **False at unit level** (MINOR 2, MINOR 3); neither looks reachable from a tie tier 3 keeps.
6. **Holds (run).** Horn and mirrored horn against the four quadrants in both senses, itself, the other nappe and its complement, at three cell sizes, dips 0 and 0.9 ε: certified only against the two disjoint quadrants.
7. **Holds for the PR's table (run)**; gaps in MINOR 1, 4, 5 and NOTE 2.
8. See NOTE 3 and Style.

**Real body (run):** the ridge test passes at default ε (10.9 s). With each reading off it goes red at the pair the body's table names: cap–wall `Edge(9v1)`, slope–wall `Edge(20v1)`, wall halves `Vertex(4v1)`.

**Topo fast set (ci profile, lib, default ε):** 4,793 of 4,796, seven of them my probes. The three reds are all in the census.

## Findings

**MINOR 1 — `horn_graph` does not pin the parallel's end of the tie.** `injective.rs:19690-19696` asks `[None, Some(th.end)]`; `present_line_corner` (17204) and `horn_ray` pin both. A tie recorded at the parallel's other end is refused from the parallel and at the vertex, and read from the curve. Sure, demonstrated on a fixture. Likely unreachable: an open parallel has one end at V and a full one is not `straight` (inspection). No row holds either pin: asking `[None, None]` at 17204 or at 19695 leaves all three rows green (run).

**MINOR 2 — the fallback swallows `Structural`.** `injective.rs:17198-17211`: `or_else` catches a decided reflex and returns `lens_leaves`' `Local`. A tied corner whose curve rises 1.01 ε to 1e8 ε over the parallel was `Structural` with the reading off and is `Local` now (run), so it goes to the budget instead of refusing at once. `graph_read` states the opposite policy at 20505-20511 ("the decided sign stands against the concession") and asks the tie only where `leaving` is undecided. Sure.

**MINOR 3 — the vertex path has no fall-through.** `injective.rs:18057-18077` returns `present_horn`'s refusal. A tied corner that opens at first order by a decided amount was read as an ordinary quadrant and is now `Local` (run: lean −0.5 and −2, read with the reading off, refused with it on). `opens` reads the rate by its size, so a curve leaving 3e-5 rad toward the face is refused too. Likely unreachable: tier 3's `same_way` would keep no such tie (`tied_vertex.rs:330`, inspection).

**MINOR 4 — the beside row brackets its concession loosely.** `injective.rs:53963-53978` asserts 0.1 ε read and 30, 3000 ε refused; the threshold measures 0.99/1.01. The vertex row uses 0.98/1.01. A drift to 29 ε beside an edge would stay green. Sure, by inspection plus the measured threshold.

**MINOR 5 — the drum's must-refuse row cannot tell its reason.** `what_a_tilted_cut_…refuses_typed.rs:53-64` matches Debug substrings (`side: Below`, `arm: Departure`). Both drum rows pass unchanged with all three readings off (run, 48 s), as the body says; so they guard nothing in this diff, and the name "read from neither face" is not what is asserted. Sure.

**NOTE 1 — two ties that disagree: the first stored wins.** `LensVertex::tied` (`injective.rs:19414`, `find_map`). Good-first reads in all three readings, bad-first refuses (run). Older than this PR; tier 3 probably never stores such a pair (unsure).

**NOTE 2 — guards no row holds.** `opens`' reach cut to 1e-9 leaves every row green (run), so nothing tests the bend over the whole of `R`. The quadrant's copy scan and `reach_holds_only` are each green alone and red together (run); the body discloses the first only. The row's "red if a tied curve's copies are not looked for" is true of `lens_leaves` (one of six refusals).

**NOTE 3 — docs.**
- Module docs, "the depth" (`injective.rs:230-238`), still say "a horn of two curves"; the audit row was updated, this was not. Sure.
- `parallels_horn`'s doc (53816-53822): "below by `s·t²/2`" and "`tan φ = lean / s`". By its own code the fall is `t²/4` whatever the lean, and `tan φ = lean / 0.5`. Sure.
- `parallels_are_lines` (17771): "whose metric is one all over" reads as unit metric; a cylinder's is its radius along `u`. Unsure what was meant.

## Ratings
- **Idiom and structure: 3.** Small diff that reuses `lens_leaves` and `present_horn`, but one rule now has three orders (see Style).
- **Test quality: 4.** Every mutant in the body's table goes red as named, and the body goes red per reading; the end pins and the beside bracket are unheld.
- **Honesty of docs and comments: 4.** The body's "not covered", the drum and the copy-scan mutant are all true as stated; three stale or wrong sentences.

## Style
- **★ One rule, three orders** (`injective.rs:17198`, `17520-17524`, `20512`). The plane's line corner asks the tie first and the rate only where there is none; the cylinder's asks the rate first and the tie on any failure; the curve's side asks the tie only where the rate is undecided. I would expect one order. Sure. Class: every reader of a tied end.
- **★ The uncovered case lost its row** (`injective.rs:16763-16765`). `horn_beside` used to cite the tracker row for "a cylinder's horn of two curves beside the one it shares". That row is now rewritten and closed, and the gap is stated with "no body measured has one" and no row. Disclosed, not scheduled. Sure.
- **Two spellings of "is this a horn" in one function** (`injective.rs:18047-18051` and `18054-18056`). The `horn` closure asks the tie from the line's side, `horn_ray` from the curve's. On a cylinder where `horn_ray` declines and the closure does not, the corner is `Local` for a reading the comment says a cylinder lacks. Likely.
- **`parallels_are_lines` is not the one home it is named as** (`injective.rs:17771`). `lens_reading` (15856-15863) keeps its own `Surface::Cylinder` gate and its own `parallel` closure, which `horn_graph` (19675) writes out again; each caller still adds `held == Axis::V` by hand. Sure.
- **The straight edge is derived twice** (`injective.rs:18023`, `18058`): `vc` from `straight`, the leg from `wall_paths`. Only `on_vertex` inside the quadrant ties them. Unsure.
- **`(onward, above): (bool, bool)`** (`injective.rs:19658`) under an existing `too_many_arguments` allow. Taste. Sure.
- **Fixture boilerplate three times** in the new rows (the `Local`, the cell literal, `quadrant_piece`), beside the same in the neighbouring rows. Sure.
- **The closed row's id says "two arcs"** while its body says it never was. Sure, small.

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8.

## Not checked
- ε 1e-6 and 1e-12; `sweep`'s fast set; the slow set; clippy; `run-gates.sh`; the slow-set name check.
- A horn against the opposite-facing horn at unit level (only through the ridge body), or against a thinner horn inside it.
- A horn whose vertex sits on the chart's seam (only cells whole turns on).
- A short curve wholly inside the cell with a true arm.
- The drum's table of places.
- Whether tier 3 can store two ties on one pair of ends.
- The body's 4,787 of 4,789 "without the cubic prism": I count 4,789 with it.
