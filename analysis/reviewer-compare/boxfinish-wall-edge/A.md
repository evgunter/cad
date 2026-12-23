# Review of PR 10036 at 000d9b5ae3 (FULL) — verdict: APPROVE-WITH-FIXES

**No false class found.** In 3,700 certified pairs of walls on nets of their own, at `f64` and `Interval`, the whole-edge reader never read a crease as smooth, a smooth join as a crease, or a crease with the wrong sign. The fixes are a claim in the body that goes further than the code, a refusal the body doesn't list, and rows that can't fail.

Rows to keep: the probe branch (never merge; one commit on the frozen head, `crates/geom-brep/src/contact.rs` tests only). Both pass at ε 1e-6, 1e-9 and 1e-12.

## Findings

**MINOR 1 — "other knots, other weights" holds on a line edge only; along a spline edge the image certificate still compares numbers.** Demonstrated, sure.
- `PcurveCache::certify` refuses an iso row against a spline carrier unless the row and the carrier share knots exactly and weights exactly or both constant (`crates/geom-brep/src/pcurve_cache.rs:12087`, `IsoUnsupported`, "the seam carrier is not the chart's own column").
- Measured: 743 of 3,000 drawn pairs, those with a wall on other knots or other non-constant weights along a spline edge, were refused there before the reader ran.
- So the body's "Two spline walls whose copies differ ... in weights, in knots ... now get the class that their shape has" is true for a line edge (what `a_walls_copy_of_the_edge_is_not_the_other_walls` uses, `contact.rs:3315`) and for a spline edge only on equal knots and weights. It is a refusal, not a wrong class.
- In the loft the strut's carrier is one wall's own column (`crates/sweep/src/loft.rs:1802`), so the other wall's knots and weights are still compared with it, number for number. That comparison reads `f64` middles, so it doesn't break a box.

**MINOR 2 — a loft junction whose two nets differ now fails the loft, where main held it on one wall.** By inspection, unsure that any loft reaches it.
- `OneWall::Nets` is gone. `state_junction` falls back to one wall only for `ContactTurns`, `NotTransverse` and an escalated `Transversality`; any other certificate error returns (`loft.rs:1421`). A net that differs fails as MINOR 1's `IsoUnsupported` or as a residual.
- The deleted comment said it happens: "a rational strip refined at another section's joint can end on a weight that is not its neighbour's".
- Measured: I printed every junction whose two rows differ (knots, weights or points, by `Debug` text, every scalar) in 275 `sweep` loft, skin, slab and junction tests. None did. 103 more of that filter didn't run (my 25-minute cap; boolean, fillet, blend and shell names left out).
- So claim 8 holds on every loft I ran, and is not shown for a rational strip split at another section's joint.

**MINOR 3 — a refusal the body doesn't list: a wall's knot span 2 to 9 bands long at an end of the edge.** Demonstrated, sure.
- A right-angle crease and a flat join, one wall on knots `[0, k·ε, 1]`: decided at k = 0.5, 20 and 200; no class (`contact_row_span`) at k = 2, 5 and 9, at all three ε.
- Cause: the length at an end that is in band is returned with `?` (`contact.rs:2353`, `2357`). The doc of `stretches` says so; the body's "Refused by design, in two rare cases" does not. Not compared with main.
- Row: `review_probe_a_knot_a_few_bands_from_the_edges_end`.

**MINOR 4 — rows that can't fail for what they name (claim 11).** Demonstrated by mutants, sure. 13 mutants, each against 338 `geom-brep` tests (`contact`, `edge_wedge`, `dihedral`, `parting`, `row_contact`, `edge_nurbs`, `certify`):
- Killed by the PR's rows (6): `settle_open` a no-op; an undecided length made one closed cut; no pairing read across an open cut; a station reading the chart's own normal on a row; the rows' breakpoints not cut at; an end stretch dropped.
- Killed only by my row (2): `flips` without `transposed` (`contact.rs:1966`), and `leaves` without the row's weight (`contact.rs:1962`, `a1·w1 − a0·w1`). The "weights" case of `a_walls_copy_of_the_edge_is_not_the_other_walls` can't see the second: its edge is the x axis through the origin, so the wrong term lies along the edge and drops out of the determinant. No `contact` test poses a wall as a column or on its high side, and the two walls' poses are independent since this PR.
- Killed by nothing I ran (5), together also against 43 `sweep` tests (the two new boxed-loft rows, `degree1_loft_slabs`, `completion_*`, `review_copy_out*`): `normals_about` not squaring an analytic normal to the edge (`dihedral.rs:869`); `EdgeOnRow::held` keeping the row's own second derivative (`contact.rs:1870`); `sliver_at` on the faces' own normals (`parting.rs:328`); `row_transversality` on the stored jet (`edge_nurbs.rs:2112`); `classify_seam` on the charts' own normals (`dihedral.rs:1289`). `topo`, the importer and `editor-core` not tried. Items 3 and 4 of the tracker row have no row here that goes red.
- "A true lean past the band beside a ripple within it" is there (`a_ripple_within_the_band_is_a_touch_and_a_lean_past_it_a_crossing`, `contact.rs:3355`), but the lean is a sine of 1e-3, a million bands at ε 1e-9. It doesn't hold the bar near the band. My row draws leans from 0.3 ε up.
- `a_class_read_along_a_row_holds_at_its_points` (`contact.rs:3658`) gives both walls one `Row`, so the fuzz never has two copies.

**MINOR 5 — three causes share one refusal (claim 9).** By inspection, likely.
- `contact_row_span` is returned for a length in band (`contact.rs:2095`), for pairings that disagree (`contact.rs:1234`) and for more than 64 pairings (`contact.rs:2391`). The last two are written as an unreadable margin (`dihedral_side::unread`, a NaN), so the cap reads as "in band".
- None says what a user can do. The cap needs four or more knots of one wall each a few bands from the next, beside the other curves' (5·4·4 > 64): imported junk, not a body the kernel builds.

**NOTE 6 — claim 5, measured: the swapped pair is refused by the image check too.** Sure.
- Full refusal of `wrong_rows_on_a_spline_chart_are_refused`'s swap: `LaminaWedge`, `SliverDihedral` (`dihedral_arm`), then `Pcurve` findings `RowInterval` ×2, `Certify` ×2 (`IsoUnsupported`: "an arc-rim iso over a non-Circle carrier", and `ResidualExceeded` at `MapResidual`) and `LoopDiscontinuity` ×2. No `MixedDihedral`.
- The test prints the first 300 characters and asserts `is_err()` only (`crates/sweep/tests/completion_refuses_a_stale_row.rs:57`, `:274`), so it stays green if only the angle refuses.
- Other wrong images, by inspection: a row on the other side of a closed wall should fall to `LoopDiscontinuity` (inferred, not run); one shifted along the edge past ε to the residual; a derived one is never read as a row.

**NOTE 7 — "by type" is weaker than the closed row says.** By inspection, likely.
- `PcurveCache` holds its pcurve, its own span and a certificate (`pcurve_cache.rs:5833`), not the carrier or the wall. `net_cover` takes `span` beside it and checks neither. `topo`'s walk hands `body.pcurve(half_edge)` in as held (`crates/topo/src/edge_wedge.rs:80`), which is how a planted row reaches the reader.
- So `an-edge-running-past-its-rows-domain-is-read-as-ending-at-it` is closed by the certificate at its callers and the at-rest image check, not by the type.

**NOTE 8 — claim 1 holds, with two corrections.** By inspection, likely.
- `b ≡ 1` satisfies the argument, so no width across is needed.
- Where two breakpoints are one cut, a wall is read up to a band behind the other, and each row is merged against the edge's cut, so the two rows can be two bands apart. The offset the argument needs is then about 2ε plus the copy's. `cuts_along`'s doc says the first half.
- A pole or pinched side gives `D = 0`, a zero lower norm, and no class (read, not run). Weights along the edge: `D = A₁W₀ − A₀W₁` is right (my row draws them).

**NOTE 9 — claim 7.** Sure. In the shared row's certificate the whole-edge reader's answer passes without the sample points (`certify.rs:6887`). It keeps no class there, so nothing wrong passes. At the finish both are asked and a disagreement is `Contrary`.

**NOTE 10 — claim 6.** By inspection, unsure. I think the bound is sound: with the lines across at a slant, a short stretch where the two normals differ parts the walls by no more than the offset. The README's *Not yet* says only that the bound carries the stored normals; the argument is in the row. The row names `WedgeWalk::covers` only; the certificate's `ssi::row_crossing` (`certify.rs:6895`) has the same mix, with `row_transversality` now about the edge.

**NOTE 11 — claim 4.** By inspection, unsure. `nearer` (`contact.rs:2265`) is the only unrecorded choice I found. A box that chooses otherwise makes a different sequence of `place` calls; an undecided one is superseded, so the two records differing is likely and not forced. I could not build a case with equal records and another pairing.

**NOTE 12 — claim 12.** Inferred. The trace sees sample points on bodies the kernel built, whose two copies are equal to rounding, so the old and new angles agree there by construction. It can't see the whole-edge reader, a refusal before a sample is read, a crease's sign if it logged class only, or any body with differing copies, which is the population the rule is for. It isn't in the tree.

**Claims 3 and 10.** No stretch read on a wrong piece and counted, none skipped, in 3,700 pairs with breakpoints 0.05 to 30 bands apart (measured). `same_row`, `same_structure` and `one_row` have no reader left in `crates`, `docs` or `memories` (read; prose leftovers under Style).

## Style

Exercised: Q1 (prose and data sweeps), Q2, Q3, Q4, Q5 (module docs of `contact.rs`, `loft.rs`), Q6, Q7. Q8 partly: `contact.rs` rows section whole, `edge_wedge.rs` and `dihedral.rs` by diff and callers.

- **★ Q3, sure.** `contact.rs:3315`, `:3658`: MINOR 4's two rows. The class: a fixture on an axis through the origin, or with one net for both walls, can't see a term the rule is about. Look at `edge_wedge.rs`'s `wall_off_its_edge` (floor `z = 0`, edge the x axis) for the same.
- **★ Q3, sure.** `completion_refuses_a_stale_row.rs:274`, `completion_keeps_what_a_face_stores.rs` (`r.is_err()`): "refused" with no finding named. The body's own author could not tell which check refused from the output.
- **Q1/Q4, likely.** `contact.rs:2095`, `:1234`, `:2391`: one name for three causes (MINOR 5). Also `CONTACT_TOUCH` for an empty cover (`:1265`, `:1351`).
- **Q4, sure.** `crates/sweep/tests/degree1_loft_slabs.rs:752` still says "both nets holding it value for value". `loft.rs:293` (`OneWall::ArcRim`) says the reader "does not read as one net", which it reads of nothing now.
- **Q2, likely.** `crates/sweep/src/skin.rs:2215` "hold one junction row bit for bit at every v-degree": `one_row` was what checked it. Now nothing does, and the loft's "by construction" (`loft.rs:1461`) rests on it.
- **Q2, likely.** `contact.rs:2260` (`nearer`): the comment claims a refusal ("the two records then differ") that nothing enforces or tests.
- **Q2, unsure.** `certify.rs:6838` is one unwrapped line of prose after the edit, and says the turn bound is for "an arc rim's" rows only; a derived image and a curved analytic partner also go there.
- **Q5, likely.** `edge_wedge.rs:632` `of_edge`: "certified pcurve of the walk's own edge". The type can't say whose edge (NOTE 7).
- **Q6, likely.** The body's 9,360-test trace has no register and no file in the tree. The 5 GB row has one (`work/pcert/...`).
- **Q6, sure.** `a_moving_edges_walls_need_no_common_knots` (`contact.rs:3840`) reads uncertified images; disclosed, with a row.
- **Q7, unsure.** `stretches` (`contact.rs:2318`) is 100 lines with `first`/`last`, `before_start`/`past_end`, `inside`, `starts`/`ends` and `own` interacting; I could not convince myself of it by reading and relied on the fuzz. `pairings` decodes a mixed radix through a captured `mut pick`.
- **Q7, unsure.** `settle_open` (`contact.rs:1220`): an open pairing with no decided piece on either side stands by itself (`all` of nothing). Only an edge a few bands long reaches it.
- **Q1, unsure.** `face_jet` (`edge_wedge.rs:1284`) and the closure in `seam_face_reading` (`dihedral.rs:1379`) build the same `FaceJet::Row`; `row_transversality`'s `held` is a third spelling.

## What I ran

- Measured: my differential row, 3,000 + 2,000 draws, 3,729 pairs certified; degrees 1 to 3 along and across, own knots, weights, eight poses, ripples to 0.5 ε, leans 0.3 ε to π, edges 100 ε to metres, breakpoints 0.05 to 30 bands from the other wall's; `f64` and `Interval`. `Sym<Interval>` not drawn.
- Measured: 13 mutants × 338 `geom-brep` tests; 5 together × 43 `sweep` tests.
- Measured: 275 instrumented `sweep` loft tests; the two planted-row tests with full output.
- Read: `contact.rs` rows section and `decide_cover`; the diffs of `edge_wedge.rs`, `dihedral.rs`, `edge_nurbs.rs`, `certify.rs`, `loft.rs`, `topo/src/edge_wedge.rs`; the PR body and both comments; the rows.
- Not done: main compared on any probe; `topo`, importer, `editor-core` runs; degrees 2 and 3 stray-first-row beyond the PR's own row; PR 10099's own code (no defect seen in passing).

## Ratings

- **Idiom and structure: 3.** The rule is one place (`net_pieces`, `EdgeOnRow::held`), but `stretches` and `cuts_along` are hard to verify by reading.
- **Test quality: 3.** The breakpoint rows are sharp (6 mutants die); the copy rows miss weights and poses, and 5 station-side mutants live.
- **Honesty of docs and comments: 4.** Limits are filed and marked beside the rule; the body overstates knots and weights on a curved edge and omits one refusal.
