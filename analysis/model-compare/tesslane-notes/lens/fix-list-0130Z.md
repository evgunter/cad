(TESSLANE orchestrator) PR 9312 — the full review is in. Verdict: not mergeable as is on ONE major (cost); the cut itself held (1,740 readings through `tessellate` at head and base: 378 base refusals all mesh right at head, 1,290 base-right readings identical at head, 0 wrong). The reviewer's probes are on branch `tesslane/review-lens-rows` @ e368a0960, `crates/mesh/tests/review_lens_probes.rs` (print-style; source for rows). You may push again from now. Fix list, adjudicated; every item is accepted unless it says "your call":

MAJOR
1. Cost. `lens.rs` `read_face`/`feet` reads every curved chain against every boundary point of the face, no cull, every body every round. Reviewer's release figures, base → head, same triangle counts: plate with 100 round holes δ 1e9 0.013 → 0.093 s, δ 0.01 0.024 → 0.303, δ 0.001 0.083 → 0.965; 400 holes 0.045 → 1.32, 0.081 → 3.41, 0.290 → 9.06 s; 60-collar revolve 1.5×. Land your cull, then: (a) the same table at the new head, release, best of 3, with the base column re-taken on your machine; (b) a row that pins the cost by a COUNT, not a clock (the reads made on the 400-hole plate bounded by what the cull allows), so that removing the cull reds it; (c) say what the cull's bound is and why no point in a lens can be outside it.

ROWS (reviewer's mutants that survive every unit row)
2. For each of these, either a row through `tessellate` that reds under the mutant, or remove the detail, or one sentence on the page saying why it stays and cannot be pinned:
   - the cut's place: foot vs the chord's parametric middle (survives; the reviewer's probes all still mesh, some with fewer triangles);
   - the per-chord pick, nearest the middle: reversed ("farthest from the middle") the reviewer's 24- and 40-hole bodies refuse `ChordLensUncut` — those bodies are the rows;
   - the identity skip;
   - the bisection's depth (ended after 3 steps, one reviewer reading refuses — that reading is the row; moot if item 6 replaces the bisection);
   - strictness in (2) on the circle arm;
   - the surface list seen from outside (mutants "add Sphere" and "read every surface" change nothing);
   - condition (3): pinned only by a synthetic call to `in_lens`; dropped, it changes none of the 1,740 readings. `[simple]`: if no body needs it, it goes; if one does, that body is the row.
3. `the_lens_finds_no_point_on_faces_that_mesh_right` stays green with (4) dropped. Make it read the real four-condition read (so the drop-(4) mutant reds it) and widen it from the reviewer's base-right families where that is cheap.
4. Take into the suite, from the probes: 40 square holes hugging r 0.998 (4 rounds: 2, 4, 8, 12 cuts) as the rounds row; a blind pocket cutting one rim with a sphere neighbour and one with a torus neighbour (watertight); an ellipse-rim cap pocket; a sphere-face pocket in a rim chord's chart lens as a TYPED-REFUSAL row (the outcome today, so a silent wrong mesh there would red).
5. The tie: a point exactly on a chord at its middle has |P−F| = sagitta, so strict (4) vetoes what (1) reads as a fold (triangle hole, tip at r = cos 22.5° on azimuth 22.5°, refuses `Triangulation` at δ 1e9 and 0.1, at head as at base). Make (4) agree with (1) at the tie and pin that body, or say why it must stay strict.

ONE HOME
6. `feet`, circle arm (294–312) is `geom`'s `nearest(q, near)` (`crates/geom/src/curves/on_carrier.rs:646`) written again; `feet`, other carriers (313–342) is a second, unproved foot-finder beside `geom/src/curves/one_foot.rs`, with the opposite sign convention. Read through geom's doors. If one cannot be reached from `mesh` as it stands, STOP and tell me what it would take; do not keep the copy silently.
7. `sagitta` matches `Curve3::Circle(c)` where `feet` asks `as_circle()`: one spelling. For an ellipse the arc's farthest point from a chord is at the chord's parametric middle (affine image of a circle), so one evaluation is exact: take it, and drop "closed form not built". Whether `ρ(1 − cos(Δt/2))` shares a home with `sizing::sagitta_step`: your call, say which.
8. `no_normal` is a second way to say what `chart_table::AnalyticRow::folded` says: read the one source.
9. Every interior chord point is evaluated twice (`Chain::new`, then when minted, `chords.rs` 213–221) and the two must agree bitwise: evaluate once.
10. The surface list "plane, cylinder or cone" is hand-written in about nine places (`read_on`, three module/variant docs, the Display string, `planar.rs`, `trimmed.rs` 1123, the test header, the README). One home in code that the read asks; the docs name the rule or point at that home. (I am filing the class — refusal texts that name a surface set by hand — as an issue myself.)
11. Counters and the budget override reached from the production function under `cfg(test)`: `cut` already answers its rounds, so rows read the return value. Keep an override only if the refusal cannot be reached by a body, and say so.

TEXT
12. `types.rs` `ChordLensUncut` Display: "so no triangulation of the chorded boundary is the face's" states a cause the raising site does not hold (`memories/refusal-text-is-not-cause.md`). Say what the site knows: the read still found a point after the budget.
13. `chords.rs` module doc, last paragraph, and `ChordPass`'s doc are no longer true of a cut chain.
14. `lens.rs` module doc and README: "(4) is necessary for standing in the lens" holds for the open lens only; and "`sagitta` … at worst stricter" calls the under-estimate the safe side when stricter (4) is the missed-cut side (real only for spline/spiric carriers). Correct both. Cut the module doc to its rule: the worked example and the paragraph defending the removed end-rounding guard go.
15. README: "on a measurement … the four conditions find a point on no … face that meshes right" has no mechanism behind it. After item 3 the row is the mechanism: say what the row holds, in the present tense.
16. `types.rs` `FoldedTriangle` doc: the lens rule's story comes out, a pointer stays. `trimmed.rs` 1123: the comment names the rule, not "cone".
17. `lens.rs` 162–193: the loop with the refusal inside and `unreachable!` after, and `first` tracked every round: tidy if it comes out simpler.

NOT YOURS: the README's "(the tables are in PR 8761's body)" (base text, mine); the prose-census red; the five `d9_mesh_goldens` pairs (red in the reviewer's container at your head, at base and at main's merge-base with the same digests — not the cut's; I am filing it). I am also filing what is unexercised (spline/spiric carriers, torus/spindle/spline faces, the chamfer chase, twin edges cut unequally, face order).

RUN before you report: the whole `mesh` suite with the slow set, and `sweep`, at the new head (the reviewer ran `mesh` at the frozen head: 526 of 528 finished pass, the two reds the d9 pair). Report per item in one line each (done + where / not done + why), the cost table, what you ran with counts, and anything that moved. Push as you go; tell me the head when it is frozen. The reviewer will read the delta.
