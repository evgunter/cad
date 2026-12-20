# Review of PR 9654 (`embed/collapsed-side-certificate`) at e989e91be6: FULL (claims + style lane)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. I could not make either arm certify a true self-crossing, in ~190k asked pairs over my own folds/crossings on all four sides, nor at the real gate on a folded lune. The fixes are test gaps (one of them soundness-critical and unpinned) and doc/claim corrections.
Probe branch: `embed/collapsed-side-review-233b4b` (head e7cd164268; MEASUREMENT ONLY, no PR). Wall-clock: about 1 h 55 min.

## Findings

**MINOR 1 — test gap, DEMONSTRATED. Growing the rectangle to the side is load-bearing for soundness and no row of the PR pins it.**
Mutant M9 (`blown_jet` reads the cell's own rectangle, not the one grown to the side) leaves every PR row and all three sweep pins green, and under it my probe gets **96 false certificates** on a truly folded wall (e.g. cells `t∈[0.5,0.625], r∈[0.375,0.5]` and `t∈[0.625,0.75], r∈[0.875,1]` of the "fold opening at t=0.556" net). Cause of the gap: every PR fixture is degree 1 across the side (`S = t·F(r)`, so `S_t` does not depend on `t`) and every cell asked is `at_side`. The author's M1 ("grown away") only kills liveness.

**MINOR 2 — test gap, DEMONSTRATED. The determinant and the turn are each unpinned.**
M5 (`[dc, turn]`, determinant dropped) and M14 (`[dc, det]`, turn dropped) leave every row green, mine included. The PR body lists "the full Gale–Nikaido criterion (the diagonals and the determinant), not the diagonal signs alone" as a decided check; M3 (D·c alone) is the only mutant its rows kill. I built a wall whose fold only the determinant sees (`S = t(1+a·r)·(1, r+b·t, 0)`, det `= 1+a·r−a·b·t`); neither head nor M5 certified a bad hull on it at depths 1–4, so I could not show the determinant load-bearing either. Could not tell whether a reachable fixture exists.

**MINOR 3 — doc/claim, BY-INSPECTION. Gale–Nikaido as cited does not cover the rectangles the arm is run on.**
`monotone_blown`'s doc (injective.rs:1733) says Φ is "smooth up to the side". Φ's Jacobian holds `S_t` and `D_r = S_r/t`, so Φ is C¹ only where `S` is; the hull the walk hands it crosses knot lines, and the PR's own fixtures are degree 1 along the side with a knot at r = 0.5 that the hull of cells 3,4 straddles (as does any degree-1 loft through ≥3 sections). The theorem cited needs a differentiable map. I believe the conclusion still holds (`likely`): each Jacobian entry is linear in exactly one of `S_t`, `D_r`, so every convex combination of the one-sided Jacobians at a point is the Jacobian at a member of the two hulls with the same `t`, which the enclosure covers, and the nonsmooth form of the theorem (P-matrix generalized Jacobian ⇒ P-function on a rectangle; Song–Gowda–Ravindran 2000, cited from memory, not looked up) then applies. Empirically: 368+32+… bad hulls across creases, none certified. The site should state the case it relies on.

**MINOR 4 — doc/claim, DEMONSTRATED. "A null edge's are read by none" is false for the hull arm.**
`CollapsedChart`'s reworded doc (clearance.rs:1091) and the PR body ("Everywhere else it refuses … and null edges") say so. `monotone_at_collapse` on a spline side with a null edge at vertex 3 returns `Some(Certified)` (probe `probe_the_scope_gate` (c)). The reading is sound there; the sentence is wrong.

**MINOR 5 — claim. "The rows that waited on this: 9 of 11 pass" is no evidence for this diff.**
No production path at this head asks the embedding question of a loft: `EmbeddingUncertified` occurs nowhere under `crates/`, and `clearance::embedded`'s only non-test callers are `shell.rs`'s. `a_loft_with_pinned_corners_is_named_whole` and `a_joint_pinned_in_one_slab_only…` stay green under M1, which certifies nothing at a collapsed side. They pass on the head (I ran those two; the 7 mesh rows I did not build), and would on the base. Only the three slow-set sweep pins exercise the change end to end.

**MINOR 6 — contract, DEMONSTRATED (author-disclosed, unscheduled).** A zero of `S_t` on the side that is no cell's middle (my net: zero at r = 0.3) never certifies, and never refuses `CollapsedChart`: both arms answer `Split`/`None` at depths 2, 3, 5 and 8, so it ends at the pair budget. `[topology.tiers]` says such an order "is not enough … no smaller cell changes that" and the next is read or the contact named. M6 (zero check at the cell's corner) survives every row. The PR body discloses the behaviour; no `work/` row schedules it.

**NOTE 7 — test gap.** M11 (the no-shared-edge gate in `certify_self` dropped) survives every row and pin. The plane proof does not use the gate, so this is liveness/scope only.

**NOTE 8 — claim.** The Interval pin runs under `pinned_red::row` and panics at the second pose, so it pins "as built: Embedded" and "turned: Uncertified(3,6)" only. I measured the other three poses separately and they are as the PR and the rows say (hundred units out: Embedded; non-dyadic and mirrored: the same `Uncertified { 3v1, 6v1, Vertex 1v1, Departure }`).

**NOTE 9 — hosted CI.** The frozen head e989e91be6 has one check run (`merge ref`). The PR head is now 08ed296f6a (a merge of main on top, not reviewed), where `gate ok`, `test (kernel)`, `slow set (the tests this diff adds or edits)` are green.

## The claims

1. **The parting plane: HELD.** With `S − x = t·D`, `t` of one sign over both cells and `D` in the convex hull of `S_t` over the cell grown to the side, the two strict signs give `(S−x)·n` strictly opposite off the side, so the cells meet at most on the side, whose image is exactly `x` (one stored point, positive weights, `one_real`). That is "meet only on what the cells share" with V conceded at order zero by `singular_ends`' `held`. The division is never performed; `D` is only enclosed. "Even in the sign": held, by algebra and by every probe run on XLo, XHi, YLo, YHi. Disjoint off `x`, not disjoint: the dispatcher's first reading is the wrong one, the second the right one.
2. **Gale–Nikaido: HELD with MINOR 3.** I re-derived the Jacobian: `∂β/∂t = S_t·c`; `∂β/∂r = t·(D_r·c)`; `∂γ/∂r·(D·c)² = turn`; `t·∂γ/∂t·(D·c)² = lean` (the `D` terms cancel since `t·D_t = S_t − D`); so `det·(D·c)² = (S_t·c)·turn − (D_r·c)·lean` as coded. The determinant is its own enclosure, not a product of the diagonals'. The surface is always `Surface<Interval>` (an f64 body enters as its lift), outward-rounded; `c`, `e`, `n` are f64 choices any value of which is sound. Φ is defined where `D·c > 0`, which is checked. `S(p) = S(q)` off the side gives `Φ(p) = Φ(q)`, so Φ one-to-one gives S one-to-one off the side. At `t = 0`, `lean = 0` and the determinant is `(S_t·c)·turn`, inside the enclosure.
3. **Preconditions: HELD with MINOR 6.** `x` is one real point; the band is used once (`held`), the blow-up reads signs only. A side collapsed only to within the band (one control point 1e-10 off): pair `Refuse(CollapsedChart)`, hull `None`. A vertex at two collapsed sides: the same. Correction to the brief: the scope is not one gate. `certify_self` asks no near edge + `collapse_end`; `monotone_at_collapse` asks `collapse_end` + the rectangle reaching the side's line, with no edge condition, and reads null-edge sides (MINOR 4).
4. **A fold is never certified: HELD.** Zero violations on: flat folds at 0.8, 1e-3 and 1e-6 (point nets and 1e-12-wide ones); a smooth turn-back inside a cell (no knot); a cone over a self-crossing curve; a lune crossing itself pole to pole; a flat wall wrapping 2π+0.6; a fold opening off the side at t = 0.556 and one on the side that closes at t = 0.4; the determinant fold. **A crossing body does reach the gate**: the f64 lune with its wall raised one degree and its inner control point moved along `A0 + k(A2−A0)` (via `set_face_surface_unvouched_for_tests`). Tier 3 passes it; the gate says `Embedded` at k = 0.5 and 0.9 (one-to-one), `Crosses(Coincidence …)` at k = 1.01, 1.1, 1.5 and 3 (folded), and tier 3 refuses `SliverDihedral` at k = 1.0001.
5. **Mutants** (switch `CAD_REVIEW_MUTANT` in my branch's `injective.rs`; each run over the whole topo + sweep + editor-core fast set, then the sweep pins). Rows named are in `topo injective::presentation_rows`.
   - M1 grown away: `a_spline_walls_cells_…_certified_by_the_blow_up`, `a_wall_folding_back_…_never_certified`; f64 pins did not conclude in 120 s.
   - M2 zero check skipped: `a_wall_leaving_its_collapsed_side_at_no_first_order_refuses`.
   - M3 D·c alone: the fold row. M4 one sign only: the fold row.
   - M5 determinant dropped: **survives**. M14 turn dropped: **survives**.
   - M6 zero check at the cell's corner: **survives**.
   - M7 normal from one cell: the blow-up row and the fold row (its non-vacuity count); certifies nothing, no false certificate.
   - M8 the side's end ignored (always low): the blow-up row; the f64 pins hang.
   - M9 rectangle not grown: **survives the PR's rows**; my fold probe is red with false certificates.
   - M10 analytic charts admitted: `a_collapsed_sides_vertex_is_one_the_face_shares_with_itself`.
   - M11 edge gate dropped: **survives**.
   The author's M1–M4 are as stated.
6. **Nothing newly red, nothing slow: HELD on the head; base not built.** Head fast sets, gate profile, `RUST_MIN_STACK=8388608`: 11797 of 11799, the two reds `topo side_reader::boxed_brick_rows::tilted_cap_rows::{an_unanswered_side_reading_leaves_one_escalation_on_one_thread_and_many, review_a_box_answering_on_another_aim_holds_its_witness_record}`, the PR's two. I did not build the base; they read side-reader state the diff does not touch, and main has since closed them (PR 9649). New rows in the gate profile: 0.036 s, 0.035 s, 0.010 s. One `certify_self` at the side costs about 240 µs, one `monotone_at_collapse` about 140 µs. Pins: pinned corner f64 0.29 s, Interval 0.17 s, lune 4.7 s (slow set). Tour walk: not run.
7. **Pins and waiting rows: HELD with MINOR 5 and NOTE 8.** The f64 corner and lune rows assert `Embedded` in each of five poses and pass at ε 1e-9, 1e-6 and 1e-12.
8. **Filings.** The closed row's "Built" and the EMBEDCHART stale note say what was run. Two sentences say more: the EMBEDSMOOTH note's "the blow-up's plane would also part the pair (3, 6)" is a prediction nothing ran; and "Flaw (d): both readings settle the fixtures at depth 2 or 3" is true of the fixtures and is not a statement about a wall whose `S_t` varies across the side (on my degree-2 nets the head certified 0 of 2796 one-to-one hulls at depths 1–4 where M5 certified 124).

## Style

Exercised: Q1 (prose sweep and a data read over the diff), Q2, Q3 (every new row, by mutant), Q4 (grep for the old premise), Q5, Q6, Q7. Q8 not done: `injective.rs` is 70,042 lines; I read the 604-line diff in full and about 900 further lines (1140–1175, 1352–1400, 1495–1830, 1960–2100, 5395–5600, 20495–20520, 40480–40600, 41242–41262). The three topo rows and the sweep file were read in full.

- `injective.rs:1563-1566`. The comment over the branch still says "Refused, never certified, so a crossing near the vertex is not hidden by reading the vertex as shared". The branch below it now certifies. It instructs a reader about the code's intent and is no longer true. `sure`.
- `clearance.rs:1087-1091`, `injective.rs:1150-1155`. `CollapsedChart`'s doc lists what "no reading" reads; one item is wrong (MINOR 4), and the list restates in prose a gate that lives in two functions. `sure`.
- `injective.rs:1574-1579` against `1789-1794`. The scope gate is two conditions in two places that differ (edge condition, which vertices are tried, reach test). The PR body and the row describe one. `likely`.
- `injective.rs:1717`, `1792`, `1648-1652`. "The side's line is `line.lo()` at a low side, `line.hi()` at a high one" is written three times. `likely`. I would look at `present_chart_in` and `reaching_its_singular_points` for more copies.
- `injective.rs:1766` (`let d = st;`). `D` and `S_t` are two quantities sharing one hull, bound to two names for one value. The P-matrix's `∂β/∂t > 0` is checked only because `dc` happens to be the same interval; a later tightening of `D` alone would drop that check with no row going red (M-family above shows how little pins this function). `likely`.
- `injective.rs:1702-1707`. `unled_at_collapse`'s doc argues from "every cell holding that point"; the code reads one point per cell, so the invariant the comment states is sampled, not held (MINOR 6). `likely`.
- `injective.rs:1590`. A pair the plane does not part is split under `CertificateArm::Departure`. A budget refusal from here will name the departure, which did not read it; the EMBEDSMOOTH refusal already carries that arm name for a different cause. `likely`.
- `injective.rs:401-405`, `docs/predicate-dimension-audit.md:844`. "`D·c`, … turn … and … determinant, each scaled by `(D·c)²`": `D·c` is not. `sure`, nit.
- `.config/nextest.toml:1141-1143`. The three timing lines were renamed in place; the figures (0.47 / 0.87 / 4.31 s) are from when the rows refused. They now walk to `Embedded` (0.29 / 0.17 / 4.7 s here). A measurement carried under a new subject. `sure`.
- Test module: a second `hull_of` (the non-test one is `injective.rs:5784`; `clearance.rs:3382-3385` writes it out a third time), and `blown_net` repeats `spline_fan`'s corner bookkeeping. `likely`.
- `a_wall_folding_back…`: can fail and has a non-vacuity count; its hull check is two rectangles. `a_spline_walls_cells…`: cannot go red for anything that depends on `t` (MINOR 1). `sure`.
- The fix closes "no certificate at a collapsed side" for the self-pair and leaves the two-face reading of the same blow-up as a sentence in another program's row. Not a fresh instance of the defect; noted. `unsure`.
- Taste: I would have had `parted_at_collapse` and `monotone_blown` take one "blow-up over this rectangle" value carrying `D`, `S_t`, `D_r` as distinct fields. `unsure`.

## Spec deviations

Author-reported: a zero of `S_t` off the middle ends at the budget; no crossing reached through the loft door; meshing-crate readers not covered. Not reported: the hull arm reads null-edge sides and has no edge condition (MINOR 4, claim 3); the Interval pin does not reach three of its poses (NOTE 8); the "waiting rows" do not reach the certificate (MINOR 5).

## Rubric

- Idiom and structure: 4. Small pure functions, signs through the one funnel, both sites in the audit doc; two gates and an aliased hull.
- Test quality: 3. The must-refuse row is real and non-vacuous, but 5 of 12 mutants survive, one of them unsound.
- Doc and comment honesty: 3. The algebra at the site checks line by line; one stale comment, one false list item, a theorem cited outside its stated hypothesis.

## Executed, as against read

Executed (gate profile: dev opt-1, integration binaries opt-0 by the wrapper, 8 MiB stacks; one target dir): the head's three fast sets; the sweep pins at three ε; 12 mutants each over the fast sets and the pins; my 10 topo probes and 2 sweep probes; the determinant probe at M0, M5, M14. All fast-set and mutant runs were on the head plus my switch (unset = the head's code path, behind one `OnceLock` read) and my probe tests, not on the bare head. Read only: `[topology.tiers]`, the three row files, `rect_jet`, `singular_ends`/`spline_ends`/`collapsed_sides`, the walk's call site. Not run: the base, the mesh rows, the tour walk, clippy.
