PR 8033 DELTA review. Head e9e285cdbf, base 1a07effb9fa.

VERDICT: APPROVE-WITH-FIXES. No MAJOR. The restricted bound is sound on everything I drew, no false refusal turned up, the base differential is clean, and the mutant table is true. The fixes are one surviving mutant, one false cost sentence, and small duplicates and doc drift.

Rebuilt: nothing. My container survived, so I did not use the branch's probe sources. I wrote a new delta probe (source on request) and re-used my digest hook.

CLAIMS
1 HELD (executed). Delta probe: 150 random nets (degree 1–5, interior multiplicity ≤ p, weights 1, 0.1–10 or 1e-4–1e4, scale 1e-3..1e3) on six charts. Images carry up to 5 piece breaks that are NOT knots. Asks: whole domain, zero width at both domain ends, at every knot and at every break, 3-ulp parts after each mark, one-ulp-before spans ending on a mark, and tenth-domain spans either side. Truth is the chart map's derivative at 401 points, endpoints included. Result: 57,255 answered, 0 under the true speed (tightest 1.0003), 1,905 ThroughSingularSet, and NO other refusal type (no NetUnbounded or NotASpan at zero width or at a domain end).
2 HELD (executed; none found). One-span rational arcs minted through `chart_pcurve`: θ 60°–170° at five start azimuths each, including ones straddling the x and y axes. Sphere at the equator and at 60°, and a cylinder. All 90 answer, on the whole and on its middle fifth. The mint cuts an arc that crosses a chart quadrant boundary into 2 pieces, so no part's box reached the axis. The bounds are loose but sound (θ 170°: 42.1 against an end speed near 23). So no repeat of item 6's false ThroughPole. The sector condition is still unproved, as the code says.
3 HELD for the base (executed); CORRECTED for my old head.
- Digest hook (per-patch triangle-corner bits per tessellate call). Base 1a07effb9fa: mesh fast set, 562/562. Head: all mesh, slow rows included, ε default, 526/526. All 241 common tests are identical, and the only movers are the projected-spline rows. Two gaps: I left `quadric_pair_sections` and the reach row out of the base run (they refuse there by construction), and my head filter dropped mesh's pre-existing `review_*` rows.
- Against my reviewed head ffec9dcd47: triangle counts are NOT all identical. Four spline rows lose 1–4 triangles a body (one chord fewer on a section edge, e.g. 1728→1725 + 10700→10699 at δ 2e-4 on the wall pose; the turned ball and cone × ball likewise). Two cone/thin-rod rows and the donut row are bit-identical.
- That is consistent with a slightly tighter bound, but confounded: the two heads sit on different mains, and 5 non-spline rows (split_rulings, winding_rows, sizing_theorem_rows) also moved between them. The PR's "every triangle count the same in 60 cells" is its own corpus; this row-level picture is not the same claim.
4 HELD; one new survivor. Static rows and the search were run apart; my probe was run alongside them.
- whole box: the ring, uneven, quarter and through-axis rows + the search. ✓
- one part: the ring, uneven and kink rows + the search. ✓
- piece breaks not cut: the quarter only. ✓
- open overlap: the kink and through-axis rows + the search. ✓
- last stretch: the ring and uneven rows + the search. ✓
- ruled v off the first stretch: the uneven row + the search. ✓
- Not re-run: the neighbour-box mutant and the geom reversed-pairing mutant.
- Mine:
  - restriction at the asked span instead of the part: the ring and quarter rows red.
  - uncertified-sup arm answering: SURVIVES (the arm is unreachable on ordinary nets).
  - partial_cmp None arm → continue: SURVIVES (unreachable).
  - zero-width parts dropped on a nonzero ask: the kink row + the search red.
  - **Each part within a knot span reading the FIRST part's restricted box: SURVIVES every committed row, the search included; only my probe reds.** The search never gives an image more than one piece, and the quarter is symmetric, so both its eighths read the same lever. MINOR DEMONSTRATED.
5 HELD. The search draws rings (0.3–2.2 turns) and random walks, rational and not, degrees 1–5, repeated knots, three scales, and asks on and a hair beside knots. The floor 3/4 against 93/100 unmutated and 48/100 under the whole box is a margin. CI ran it in 82 s.
6 DECIDED: the PR is right pointwise; my earlier "equivalent" was right only for difference quotients. My first probe sampled difference quotients, which never see the evaluator's derivative AT a knot, the right-hand side's. The module's contract is |u′(t)| ≤ s_u at every t of the span. With true derivatives, dropping the zero-width part reds: a degree-1 rational net is read at its right end, (4127, 1280) against (578, 578). The open filter also panics the "some part was read" assert on zero-width asks. For the chord pass alone (a Lipschitz bound on the image) open would do, but the closed filter is the honest reading of the doc.
7 HELD. conic_speed, line_speed and net_stretches take no carrier they must not be given (no unreachable!). The None arm is unreachable: NotASpan refuses NaN ends first, and max/min keep the ends finite. The assert is reachable only under the open-overlap mutant.
8 Mostly HELD. Items 8–14, 16, 17 and 20 are as asked:
- span_speed_upper_bounds' doc is trued, the `%` guard is gone, there is one pairing (speed_pieces_by_span), and length_upper_bound is on it.
- The accel twins already pair by span (`accel_pieces_by_span`); flat readers need no pairing.
- The cost is stated at net_stretches.
- Item 13's title is now "1.6x and 7.9x … 1.8x".
- Item 12's row says "δ 2e-4 … measured once more on a probe".
New or left-over duplicates are under Style.
9 ANSWERED (executed, ε 1e-12, release, alone).
- `spline_section_trims::a_thin_rod_round_a_balls_pole_meshes`: 552 s, peak RSS 3.6 GB (PR: 625 s, about 6 GB).
- Phased re-run of the same pose: booleans 138 s, tessellate at four δ 10 s, the row's checks in got() (winding, the volume via mass properties, sampled distance) 415 s. Peak 3.2 GB is reached during the FIRST boolean and holds at 3.6 GB after.
- The turned ball at 1e-12 (3 ops): builds 26 s, got() 50 s, peak 0.42 GB.
- So the bound adds nothing visible. The time is mostly the row's own verification, then the booleans, and the memory is the boolean's. nextest.toml's "the time is the booleans'" is FALSE at 1e-12 (MINOR, measured).
- Whether the nightly carries seven rows at 2–25 min and up to ~4–6 GB each at 1e-12 is a budget call. The cheap lever is the volume check at 1e-12, not the bound.
10 Mostly HELD.
- Hosted CI on e9e285cdbf: lint, app, demos and the mesh budget meter green; kernel red.
- Kernel red 1: the endpoint census, and the found-vs-listed difference is exactly `geom-core/src/lift.rs` (unlisted) and `topo/src/injective.rs` (282/81 against 275/105). speed.rs matches its roster.
- Kernel red 2: the time bar on `sweep` `a_cylinder_resting_on_a_box_top…`, not this unit's.
- Three of the PR's seven main reds (window oracle, m5_pr7_ssi, on_carrier) are red on the head locally. I did not run them on 1a07 (I built only mesh there).
- The slow rows at 1e-6/1e-12 ran three commits back by the PR body's account. On this head I ran all seven at 1e-9, one at 1e-12, and the turned-ball pose at 1e-12.

COST
- 149 ms per whole-domain ask at 2,937 controls, 123 ms for a 1e-4-wide ask, 61 ms at 1,100, 9 ms at 184. That matches the site's numbers and my old 180 ms (window form, same box, also loaded).
- Head spline rows at 1e-9, three at once: 55–170 s (the PR's table says 143–235 s). Nothing slower than noise.

FINDINGS
- MINOR DEMONSTRATED. `speed.rs` net_stretches (`piece_controls(&inet, part)`): a part reading another part's restriction within one knot span survives every committed row. A search draw whose image has piece breaks that are not knots would catch it; my probe does.
- MINOR DEMONSTRATED. `.config/nextest.toml`, the `spline_section_trims` block: "the time is the booleans'" is false at 1e-12 (10 s mesh, 138 s booleans, 415 s checks); the "about 6 GB" read 3.6 GB on the one row I measured.
- NOTE. `spline_section_trims.rs`, turned-ball doc: "the whole net's control box holds the axis, and each span's does not". It is stale; parts, not spans, now carry the lever.
- NOTE. The PR body's "every triangle count the same": see claim 3.

## Style
- Q1 sure. `speed_net_search.rs` `charts(major)` re-spells `speed_rows::projected_charts()` and `rate_rows::charts_about(major)`. Item 15 asked for one home for charts; the pass added a third spelling. The search's `true_speed` is a second truth form beside `rates::sampled`, which is fine; say so at one of them.
- Q1 likely. The uneven net literal (knots, eight controls, weights) is written twice: `speed_net_rows.rs` `uneven_net` and `geom/tests/curves/speed_upper_bound.rs` `each_spans_bound_is_its_own`, with no sentence linking them.
- Q1 likely. "Which spans an asked range meets" now has two spellings: `net_stretches` (f64 partial_cmp on held knots, closed) and `nurbs.rs` `accel_upper_bound_over` (structure_bracket comparisons, closed). The accel twin's per-span table is memoised (`accel_spans`) and the speed one is rebuilt every ask.
- Q3 sure. The search's draw never pieces the image (`speed_rows::projected` gives one piece), so the cut-at-piece-breaks path is held by the symmetric quarter alone (finding above).
- Q5 likely. `mesh/src/types.rs` ThroughPole: "or one such part is as wide as its turn round the axis". For a minted image the mint's quadrant cuts make that unreachable as far as I drew (claim 2). The sentence describes a hand-built net, not a body.
- Q2 unsure. `net_stretches`' 14-line doc carries three bold sub-headings for a 60-line fn; the overlap paragraph is the one that earns its place.
- Q6 unsure. `rate_rows.rs:30` keeps its own wrapping sampler. The PR names only `trimmed.rs` as left out of "one sampler".
Questions exercised: Q1 (charts, nets, overlap rules, samplers), Q2, Q3 (11 mutants), Q5, Q6, Q7. Q8: read `speed.rs`'s net path and `speed_net_rows.rs` whole.

RUBRIC
- Idiom/structure 4: `Stretch`/`Lever` as values, no unreachable!, and one pairing; but a third chart list and an unmemoised per-span table beside a memoised twin.
- Test quality 4: the table is true and the floor is a margin; the piece-break path is held by one symmetric row.
- Doc/comment honesty 4: one false timing sentence and one stale "span".

EXECUTED: the delta probe (soundness + wide arcs + cost), 11 mutants, digests on 1a07 and head, the head's full mesh at 1e-9, two rows at 1e-12 with an RSS poll, 3 main reds on head, and CI job logs. READ ONLY: the PR body, the delta diff, the fix list and the brief. Not run: sweep, mesh at 1e-6, the other five rows at 1e-12, the main reds on 1a07. All local edits are reverted; the checkout is clean at e9e285cdbf.
