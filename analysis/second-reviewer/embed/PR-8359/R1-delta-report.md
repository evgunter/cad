
## # Delta review: PR 8359

# Delta review: PR 8359 `embed/wedge-clears`, the fix pass, at `29b0908fcb` (source read and run at `87c90e8e5e`; `29b0908fcb` adds only the notch row and its work file, run on top)

Probe branch: `embed/wedge-clears-review-1a7fe8-delta` (`a0c46f7522`, started beside the first): `delta_probe_*` rows in `tongue_rows/rows.rs` and `revolved_notch_bodies/rows.rs`, mutants in `probes/wedge-clears-review-delta/mutants.py`.

## Verdict: APPROVE-WITH-FIXES

No MAJOR. The first report's MAJOR is closed and both of its mutants are red by name at both scalars, in the fast set too. What is left is two rows looser than what was measured, one filing that misses a copy in the tree, and notes. None touches the routing or the strip.

## MINOR

1. **The turned-pose skip at `Interval` below 1e-10 is wider than the escalation it names** (claim 2; demonstrated by `delta_probe_what_the_skipped_settings_do` at 1e-12). Of the 82 turned settings the three rows skip there, 23 fail on `newell_plane_residual`, 5 fail on a different escalation (`DescriptionUncertified { Escalated { SurfaceResidual } }`, edge 16v1), and 54 build and read exactly what the row would assert (16 `Embedded`, 38 refused). `poses()`'s doc says the turned fixture "does not build". Test gap: 54 passing settings are unread.
2. **The notch row's new alternative is looser than its measurement** (the orchestrator's (4); demonstrated by `delta_probe_the_notch_pairs`). At the mirror, `Interval`, 1e-12 the whole body reads one thing, `Uncertified { S, stepR, Edge(4v1), Departure }` (5 538 splits). The assertion there accepts the `P`,`T` depth refusal OR a departure on `S` with `stepR` or `stepL` at any cell. It should pin the one refusal read; `departs_in` is as narrow as the one ε measured (nothing was read between 1e-10 and 1e-12). Test gap.
3. **`the-euler-op-polyhedron-builder-has-no-home` misses the copy in the tree** (sure): `revolved_notch_bodies/rows.rs`'s `topology` is byte-identical to `tongue_rows/rows.rs`'s (`diff` of the two functions: 0 lines). The row says the copies live on probe branches and in `tongue_rows`. Doc only.

## NOTE

- **Two of my own mutants survive every row and the whole fast set of topo and sweep (7 850 run), and neither turns a crossing `Embedded` in any row**: (a) "the grown rectangle holds the cell and the edge's FIRST end only" (27 rows green, the sliver row included: nothing tells both ends from one); (b) "a routed pair neither of whose cells holds any boundary is certified unasked" (27 rows and all 246 probe settings green). (b) says where the guards work: every crossing row refuses at a cell holding a boundary edge; no row has a crossing that closes inside both faces. For two planes such a crossing cannot exist (its ends lie on a boundary); for curved faces it can, and nothing pins it.
- **The ε ≥ 1e-7 skips**: of 78 skipped settings per scalar at 1e-6, 54 escalate `dihedral_wedge` as the doc says, 18 are refused by tier 3 (`geometric` errs), 3 build and refuse, and 3 build and refuse where the row would assert `Embedded` (far corner 50ε, `t = 1e-3`: there `Tb` stands exactly one band over `A`, so the setting is not valid at that ε). The skip is right; its stated reason covers 54 of 78.
- **The control tongue's row file** traces the pair `A`,`G`, which it does not list among the refusals. On the head five pairs refuse `Uncertified { Departure }` alone: `A`,`G` (170 splits), `B`,`G` (6 282), `B`,`F` (55), `A`,`F` (318), `F`,`G` (3 269); `A`,`B` is `Embedded`.
- **Claim 11 was false at `87c90e8e5e` for one row** (the notch, hosted red) and is repaired by `29b0908fcb`. `.config/nextest.toml:32-33` still gives that row 30.9 s and 49.3 s; alone-ish on the head it takes 3.2 s and 4.5 s.

## Claim 1: the first report, finding by finding

| first report | now |
|---|---|
| MAJOR: no body must refuse where the strip is live | fixed: three rows and the fast guard; both mutants red on them (claim 2) |
| carvetail arms tied to nothing | fixed: `SecondOrder` at ε ≥ 1e-7, `Departure` below; passes at 1e-6, 1e-9, 1e-12 |
| sliver floors swallow poses | fixed: exact pose sets pinned per depth, scalar and ε; passes at the three ε, so the sets are what builds here. Any boolean `Escalated` is still let through, but a new one changes the pinned set and is red |
| curl-back pins missing; ends, not boxes; first mutant's reds | fixed: the far-corner row is the pair, asserted both ways; the body says the other two |
| control tongue pinned with nothing tracking | fixed (NOTE above on the trace's pair) |
| stale prose (E7, `Sweep::run`, editor-core) | fixed (claim 8) |
| class sweep's third item | fixed in the body |
| fast gate lost its guard | fixed (claim 3) |
| filings' bands and wording | fixed: P0; three refusals named; the corner row's title |
| `as_near`'s vertices pinned by nothing | decided: out (claim 4) |
| style: `strip`'s first sentence, its cites, the lever | fixed, each true of the head |
| style: routing split across a flag | fixed: `routed` rides in `near`'s tuple; the comment says asked twice |
| style: two names saying `violated`; tipped message | fixed |
| style: `Pose` knob, sine doc, causal account, `catch_unwind` comment | fixed |
| style: `strip` a fourth meaning; rule on `Crosses` too | not taken; the reasons hold (I was unsure of both) |
| style: `#[path]` twice-compiled rows | kept; no reason is written in the tree or the PR body, so I cannot judge it. It is no longer the only use: main's `revolved_notch_bodies` does the same |
| style: polyhedron builder; five chart-image sites | filed (MINOR 3 on the first) |

## Claims 2 to 11

2. **Held, with MINOR 1.** The three rows and the guard pass at 1e-9, 1e-6, 1e-12, both scalars. At 1e-9 all 123 settings are read at both scalars (36 `Embedded`, 87 refused), each as asserted. The as-built pose is asserted at every setting a row reads; at 1e-6 whole settings are skipped (NOTE). "A routed pair certified unasked": red on `a_face_through…`, `a_far_corner_back…`, `the_far_corner_a_band_short…`, `a_dip_through…` at `at_f64` and `at_interval`, and the seam cylinder. "The grown rectangle is the edge's box alone": the same four at both scalars and the concession row.
3. **Held.** The guard is not in the slow list and runs under the default filter; alone 0.023 s `f64`, 0.035 s `Interval`. Under the first mutant the fast set of topo and sweep fails on it at both scalars and on nothing else of the tree's. My attacks: "the strip reads a grown pair's split as certified" is red on the guard; the two in the NOTE leave the fast set green and turn no crossing `Embedded`.
4. **Held: I could not break it.** With the vertices put back (the first head's `as_near`): the 27 unit rows and all 246 probe settings read the same; the three inherited-red rows give identical messages; the tour's 85 verdicts are identical, with 7 receipts moved (budfillet 709 → 663, diecomposed 7835 → 7723, teapotlid 4494 → 4486, diechamfer, diepips, two cutaways by 6). By reading: a near vertex reaches a zero only through `zero_of`'s loose-vertex points and `rect_corners`, `pieces`' corner point, `sharing`, `lens` and `departure`'s one-vertex plane. Dropping them turns a `Zero::Point` at a shared vertex off the shared edges into a value read (it can cost a certificate, never forge one), turns `sharing`'s and `present_plane`'s `Local` into a value read, and switches the lens and the one-vertex plane off for routed pairs. No body found on which a verdict moves either way.
5. **Held for the two I read every line of**, `zero_of` (with `partial_zero` and the call into `rect_corners`) and `corner_of`: clips and walls come from the piece's own `Local`; near edges only label them; `corner_of`'s alone arm needs no near edge, so a routed pair never takes it. One sentence of the call-site argument is short: a collapsed side is a zero where its vertex is an end of a near edge (`shared_vertex`), which is not "a line of the piece's own `Local` edges"; the label is still true, the vertex being shared.
6. **Held** (table).
7. **Held**, with the NOTE on the tongue row; the flat-cone rows say what was read and give no untraced account; P0 on the closing row.
8. **Held.** Both E7 sentences are true of the head and I found nothing else in E7 made false (vertex-only pairs still convict). The walk's doc, `Sweep::run`'s, the `unreachable!`, editor-core's, `strip`'s and `Near`'s are each true after J.
9. **The account is right.** Alone, gate env: `every_drum…` 30.2 s (routing off) → 38.5 and 40.9 s (head) → 41.6 s (strip off); `a_two_arc_lunes…` 48.7 → 51.7 → 53.6 s. A cut not tried: for a routed pair the near set is one per face pair, so a cell's presentation against it could be kept per cell as `Local` is (`unsure`, unmeasured).
10. **Mutants** (each built, tree checked out clean after): certified unasked: red (claim 2). Strip takes any answer: the far-corner grid, the guard, the clear tongue, both scalars. Back to distance: 19 of 27 rows, among them every tongue row but the two crossings' `Interval`… precisely: both crossings, both far-corner rows, clear and control tongue at both scalars, the carvetail, tipped base, seam cylinder, flat cone, mitre. Strip off: the sliver row alone. Routing off: every row of the unit. Mine: split-as-certified red on the four new rows; the two survivors above.
11. **Held on `29b0908fcb`.** The three rows refuse on the head exactly as with the routing off (identical messages: `Uncertified Departure plane x torus across an edge`, and the barrel's caps at `Interval`). Tour, all 85 on this head against the routing off: every verdict identical (82 hold; the three benches `Crosses` on both); 14 receipts move, all down (impeller12 3110 → 2631, table 634 → 502); summed 46.99 s → 47.43 s.

**The notch commit, the orchestrator's four**: (1) the row passes at both scalars at 1e-6, 1e-9, 1e-12; on `87c90e8e5e`'s source the mirrored `S`,`P` is `Embedded`, which is what the old pin denied (the old row file itself I did not run). (2) Right: with the routing off the mirrored `S`,`P` is `Budget { Pairs }` after 65 533 splits (10 to 17 s) at 1e-9 and 1e-12; on the head `Embedded` in 248 and 250 splits, 0.25 s. The body is valid there: `S`'s gap over `P` is its sine times the distance from their arc, least 5 bands at its narrow rim. (3) Confirmed: `S`,`stepR` and `S`,`stepL` alone at the mirror, `Interval`, 1e-12 read `Uncertified { Departure }` at edges 4v1 and 6v1 in 108 and 99 splits with the routing off and on the head alike. (4) MINOR 2.

## Style

Exercised: Q1 (name and data greps over `tongue_rows`, `revolved_notch_bodies`, `injective.rs`), Q2, Q3 (mutants), Q4, Q6. Read in full: the fix pass's hunks of `clearance.rs` and `injective.rs`, `tongue_rows/rows.rs`, the sliver and carvetail rows, the notch commit, the new and edited filings, `zero_of`, `corner_of`, `stuck`, `lens`, `stuck_together`. Not read: the other curved presentations, `planes_through`, `graph_of`, the pencil.

1. `crates/topo/src/tongue_rows/rows.rs:39`, `crates/topo/src/revolved_notch_bodies/rows.rs` (`topology`) — two byte-identical builders on one tree, each self-declared a copy of a different probe branch. The fix closed "the builder has no home" by filing a row that does not see the second copy. `sure`.
2. `crates/topo/src/tongue_rows/rows.rs:203-213` — `poses()` states a cause ("the fixture does not build") for a skip keyed on scalar and ε, where the sliver row beside it now catches the escalation by name. Two ways to say one thing in one PR. `sure`.
3. `crates/topo/src/clearance.rs:2504-2518` — the routed arm's comment argues for the fix at length (fourteen lines over a three-line call). It states an invariant nothing enforces: "no arm reads one as a zero there". `likely`.
4. `crates/topo/src/tongue_rows/rows.rs:455-461`, `:590-594` — `read_at_this_eps` and the dip's inline `d < 1e-2` are two spellings of "this setting does not build at a coarse ε", each with its own reason. `likely`.
5. `crates/topo/src/tongue_rows/at_f64.rs:6` — "One file, compiled once per scalar" says what, not why the rows are not generic; `contact9_side_codes.rs`'s `sliver_asked<T>` shows the bound list is seven lines. `likely`.
6. `work/embed/a-planes-chart-image-of-a-point-is-written-at-five-sites.md` — P3 for a two-line formula written five times; by `work/README.md` that reads as P4 (not architectural). `unsure`.
7. `crates/topo/src/revolved_notch_bodies/rows.rs:557` — `departs_in` and `steps_depart` are named for what they accept, not for the one refusal measured. `likely`.

## Rubric

- Idiom and structure: 4. The call site now reads without the PR body; one ball.
- Test quality: 4. Every mutant of the brief and of the first review dies on a named row, the fast gate included; two skips and one alternative are wider than measured.
- Doc and comment honesty: 4. The reworded sentences are true; the filings say what was read.

## Executed and read

Executed (gate env, one target dir, 4 cores): the unit's 25 rows at three ε on `87c90e8e5e`; two probe rows at three ε; ten mutants built, each against 27 rows, five also against the fast set of topo and sweep, three also against the three inherited-red rows and the two slow rows alone; the guard alone three times; the tour at release on the head, routing off and with-vertices; the notch row and its probe at three ε on `29b0908fcb`'s files, and with the routing off at two. Read only: hosted CI, sweep whole, the lane's base comparisons. Wall-clock about 3 h 40 min; tokens not reported by my harness.
