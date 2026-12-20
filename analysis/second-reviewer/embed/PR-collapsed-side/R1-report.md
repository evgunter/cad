# Review: PR 9654 `embed/collapsed-side-certificate` at frozen head e989e91be6 (full review + style lane)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. No false certificate found: 0 in ~14,800 certified pairs and ~1,300 certified hulls on random nets against an independent mesh-crossing oracle, 0 on every named fold. Both arms are sound by inspection, on an argument stronger than the one written at the site.
Probe branch: `embed/collapsed-side-review-fd32dd` (head ba69bd0129; no PR). The verdict rests on my own runs; I did not read hosted CI.

## Claims
1. **Parting plane: HELD.** With S − x = t·D and D·n strictly opposite over the two grown hulls, the cells meet at most at t = 0, whose image is exactly x. That is disjoint off V with V conceded at order zero, which is what `[topology.tiers]` asks of a certified pair ("meet only on what the cells share"; order zero read on a separator through the point, offset decided at the band).
   - D is enclosed over the whole cell including t → 0: `blown_jet` grows the rectangle to the side and D is an average of S_t over it, inside the box hull.
   - No division by t happens anywhere. "Even in D's sign" is right: on a high side t ≤ 0 and D is the chart's own S_u hull; both signs flip together. Probes ran low and high sides alike.
2. **Gale–Nikaido: conclusion HELD, the written proof has a gap (MINOR m4).** Jacobian entries checked line by line, including "∂β/∂r lends its t": correct. Diagonals and determinant are each enclosed over the whole rectangle in outward-rounded Interval; f64 only picks n, c, e, which may be anything. Φ is well defined (D·c > 0 over the hull) and Φ(p) = Φ(q) follows from S(p) = S(q), so Φ one-to-one gives S one-to-one off the side.
3. **Preconditions: HELD.**
   - A zero of S_t off the cell's middle never certifies (P4: r0 = 1/3, 1/2, 3/8, depths 2–7, both arms). It splits at every depth, and refuses `CollapsedChart` only where the zero lands on a middle (3/8 at depth 2). So it ends at the budget, as the PR body says (m6).
   - x is one real point (`spline_ends` requires point intervals) and the band incidence is read once, in `collapse_end` → `singular_ends`.
   - A side collapsed only to within the band is not a collapsed side at all: `spline_collapsed_row` needs one stored point bit-for-bit. Two sides at V give `None` → refused.
   - The scope gate is not one rule (Style S5).
4. **A fold is never certified: HELD on everything I built.** Both arms, point nets and nets widened by 1e-13, low and high side. Door level: I did reach the gate with crossing bodies (m2).
5. **Pins: two gaps (m1, and M5 is equivalent).** Table below.
6. **No regression: HELD.** Head fast set (topo + sweep + editor-core, ci profile, RUST_MIN_STACK=8388608): 11,797 / 11,799. The two reds are `topo side_reader::boxed_brick_rows::tilted_cap_rows::{an_unanswered_side_reading_leaves_one_escalation_on_one_thread_and_many, review_a_box_answering_on_another_aim_holds_its_witness_record}`. Base (topo sources at 3c66131e17, head's test files) fails the same two plus the reworded text row. New rows alone, fastest of three: 0.025 s, 0.029 s, 0.010 s. **Tour walk: not run** (a release build each side; I ran out of time and disk).
7. **Renamed pins: HELD; waiting rows: claim is empty (m3).** The f64 corner and lune pins pass at ε 1e-9, 1e-6, 1e-12 and are red on base. The Interval pin passes as pinned red.
8. **Filings:** see m3, S9, S10.

## MINOR
- **m1. Growing the cell to the side is pinned by no row. DEMONSTRATED, test gap.** Mutant "no growth" (`blown_jet` reads the cell as it stands) passes all three new rows and the whole 11,799-row fast set. It is unsound: my P6 goes red on cells ((0, 0.5), (0, 0.5)) and ((0.75, 1), (0, 0.25)) of a radially folded flat wall, and P2 on random nets. Every cell in the PR's rows already reaches the side (`at_side`), every must-refuse net is degree 1 across the side, and the fold row is `XLo` only.
- **m2. "A crossing through the loft door could not be reached" is wrong. DEMONSTRATED, doc/claim + test gap.** Lofts that turn forward past a full turn pass the loft door and tier 3: the lune at 0, 2.2, 4.4, 6.6 rad and at six sections to 6.5 rad, and the pinned square at 0, 2.2, 4.4, 6.6. On the head the gate reads `Crosses` for all three. On base the two lunes read `Refused(CollapsedChart)`, so this PR is what lets the walk reach the crossing. The crossings are read between two faces (3,1 and 1,4), so they do not exercise the new arms on a crossing self-pair; they are still a door-level must-not-embed row the PR says cannot exist.
- **m3. "The rows that waited on this: 9 of 11 pass" measures nothing about this diff. DEMONSTRATED, doc/claim.** All nine pass on the merge base too (7 mesh `collapsed_rows`, editor-core `a_loft_with_pinned_corners_is_named_whole`, sweep `a_joint_pinned_in_one_slab_only…`). The gate they wait behind (`EmbeddingUncertified`) is in neither tree.
- **m4. The proof at `monotone_blown` cites a theorem whose hypothesis the chart does not meet, and checks more than it needs. BY-INSPECTION, doc/claim.**
  - Gale–Nikaido needs Φ differentiable on the rectangle. Across a C⁰ knot (every fixture here is degree 1 along the side) Φ is only piecewise C¹.
  - A shorter argument covers that case. Project S − x onto the (c, e) plane; for two points the mean-value matrix is [S̄_t, τ·R̄] with S̄_t in the S_t hull, R̄ in the S_tr hull, τ > 0. Its determinant is τ·(S̄_t × R̄), which is `turn` with S_t in D's place. Since D and S_t share one hull, `turn > 0` alone proves it.
  - Pointwise, det·(D·c)² = (D·c)·(S_t × D_r). So the determinant check is implied by `turn`, and "determinant dropped" is an equivalent mutant: it survives every row and probe.
  - The determinant's enclosure costs certificates: P5 certifies 325 hulls with it and 999 without, P2 1,204 against 1,863, with no hull holding a fold among the extra ones.
- **m5. Stale comment at the changed site. BY-INSPECTION, doc.** `injective.rs:1563–1566` still says a pair at a collapsed vertex is "Refused, never certified"; the next lines certify it.
- **m6. A first-order zero off a cell's middle ends at the budget, not at a named refusal. DEMONSTRATED (P4), contract.** `[topology.tiers]` says an order whose enclosure holds zero at a shared point is not enough at any depth. The PR body discloses this; nothing schedules it and the `unled_at_collapse` doc does not say it.

## NOTE
- **The live PR head is 08ed296f6a**, a merge of main past the frozen head (72 files). Nothing here covers it.
- **An unlisted beneficiary.** The imported spline dome (`step-import` fixtures `spline-pole/dome.step`, `dome30.step`: four rational quarters collapsed at the pole) reads `Embedded` whole on the head (3.2 s; each quarter alone ~0.5 s). On base it refuses `CollapsedChart` (0.58 s; 36 ms). No row pins it.
- **Bodies that still stop elsewhere take longer to say so.** Head against base: lune pin 2.9 s vs 0.35 s, f64 corner 0.22 s vs 0.06 s, Interval corner 0.13 s vs 0.09 s. All three pins are in the slow set.

## Mutants (env-switched `REVIEW_MUT` on the probe branch; rows named are the PR's)
| mutant | red on |
|---|---|
| M1 as the author states it, grown away from the side (13) | `a_spline_walls_cells_…certified_by_the_blow_up`, `a_wall_folding_back_…never_certified` |
| M2, zero check skipped (2) | `a_wall_leaving_its_collapsed_side_at_no_first_order_refuses` |
| M3, D·c alone (3) | `a_wall_folding_back_…`; also my P5 (372 false hulls) |
| M4, plane signed on one side (4) | `a_wall_folding_back_…` |
| normal from one cell only (7) | blow-up row and fold row |
| growth always toward the low side, "t's sign ignored" (8) | blow-up row |
| scope widened to analytic charts (9) | none of the three; `a_collapsed_sides_vertex_is_one_the_face_shares_with_itself` |
| **no growth to the side (1)** | **nothing in 11,799 rows**; my P2, P6 (m1) |
| **determinant dropped (5)** | **nothing**; equivalent (m4) |
| **zero check at the cell's corner (6)** | **nothing in 11,799 rows**; only moves refuse against split |
| turn dropped (12), either definite sign (10), grown to the far bound (11) | nothing; equivalent on these checks |

## Probes (`crates/topo/src/review_probes.rs`; `walk` asks every non-meeting pair both ways and every meeting hull)
- **P1** flat fan folding back by 0.8, 1e-1, 1e-3, 1e-6, 1e-9, 1e-12, fold on a knot and at thirds: no pair with overlapping slope ranges and no hull across the fold certifies (48 configurations).
- **P2** 40 random nets (degree 1–3 each way, wild, gentle and wrapping): a certified pair's meshes must not cross, a certified hull's mesh must not cross itself. 13,634 pairs and 1,204 hulls certified, none crossing; 198 uncertified pairs seen crossing.
- **P3** a cone wrapping 1.25 turns (108 and 144 crossing pairs), a lune with both sides collapsed whose halves cross (32 and 62 crossing pairs, 43 and 26 self-crossing hulls): none certified. My "twist" and "radial fold" walls there were blind to the mesh oracle (near-coplanar overlap), so P5 and P6 replace them.
- **P4** as in claim 3. **P5** the sheared wall S = (t(1+3r), t(1+3r)(r+20t), 0), fold at t = (1+3r)/60: none of 372 folded hulls certifies. **P6** radial fold ρ = 2t − 1.8t²: no folded hull (824) or overlapping pair certifies.
- Door level: `review_probe_walls_wrapping_past_a_full_turn` (sweep) and `review_probe_the_domes_whole_question` (step-import).

## Style
Exercised: Q1 (prose and helper sweep of the touched area), Q2 (comment against code at the site; no blame run), Q3 (mutants), Q4 (grep for the old premise), Q5 (docs of the five new functions against code), Q6, Q7. **Q8 not done**: `injective.rs` is 70,042 lines; I read lines ~1,120–1,175, 1,549–1,830, 1,960–2,100, 5,395–5,640 and the test region ~40,470–41,260, plus the walk's call site in `clearance.rs`. I read the three new rows and the sweep file in full.
- **S1** `injective.rs:1563` — the stale "Refused, never certified" comment (m5). sure.
- **S2** `injective.rs:1766` `let d = st;` — D and S_t are different quantities sharing one hull and one name. `lean` then reads as identically zero to anyone doing algebra, and nothing says the two occurrences are meant as independent. likely.
- **S3** `injective.rs:1751–1775` — the proof is longer than it needs to be and leans on a theorem with a hypothesis the fixtures break (m4). The argument a reader can check against the code is one line about `turn`. likely.
- **S4** `injective.rs:1708` — `unled_at_collapse`'s doc argues "no smaller cell decides" for a zero anywhere on the side, and the code reads one point, the middle. The doc claims the class; the code handles one instance. sure.
- **S5** `injective.rs:1575` against `1784–1810`, `clearance.rs:1091` — the scope gate is two conditions. `certify_self` asks for no shared edge plus `collapse_end`. `monotone_at_collapse` asks for `collapse_end` plus reach and no edge condition, and it walks `collapsed()`, which holds null-edge vertices. So "a null edge's [side is] read by none" and the PR body's "a pair holding a shared edge refuses as before" are untrue of the meet arm. Sound either way. Not run. likely.
- **S6** `injective.rs:1590, 1598` — the new arm's split is labelled `CertificateArm::Departure`. A budget stop on it will print `Uncertified { arm: Departure }`, the same payload as EMBEDSMOOTH's open row at this very vertex. likely.
- **S7** `injective.rs:1615` — the doc says `None` "on an analytic chart"; the code says not `Surface::Nurbs`, which also turns away `Surface::Approx`, whose fit `singular_ends` does read. sure.
- **S8** `injective.rs:1615` — a fourth reader of "the collapsed side this vertex is at", beside `certify_self`'s own find, the presentation's and `Along::collapsed`. EMBEDCHART's row logged three for EMBED; this adds one. I would look at `present_chart_in`. likely.
- **S9** `crates/sweep/tests/a_wall_against_itself_at_its_collapsed_side.rs`, the Interval pin — the row stops at its first refusing pose (turned). "Embedded a hundred units out" and "refuses on non-dyadic coordinates and mirrored", stated in the PR body, the closed row and EMBEDSMOOTH's note, are reached by no row. I did not re-measure them. likely.
- **S10** `work/embedsmooth/…pole-pair-at-interval…md`, the new note — "the blow-up's plane would also part the pair (3, 6)… about 20° wide and about 90° apart" is a prediction with numbers and no run behind it. EMBEDCHART's note cites "an env-gated probe at `certify_pair_in`" with no branch or commit. unsure.
- **S11** `injective.rs:41072` — the rows add `hull_of` beside the module's own `hull_of` at `5784`, same name and signature, shadowing it; `clearance.rs` spells the hull a third time at the call site. sure.
- **S12** `.config/nextest.toml:1141–1143` — the three rows are renamed in place under timings taken when they refused (0.47, 0.87, 4.31 s). Here they read 0.22, 0.13 and 2.9 s; two are under the file's own 0.25 s bar. sure.
- **S13** `crates/step-import/tests/a_spline_walls_pole_is_read_where_its_half_bands_meet.rs:10–14` — the header says the body's question "ends at a quarter against itself at the pole first (`CollapsedChart`, …)" and cites the row this PR closes. On the head the whole dome is `Embedded`. The doc rotted; the code is right. sure.
- **S14** `injective.rs:1784` — `monotone_at_collapse` rebuilds `collapsed()` and re-reads `singular_ends` for every meeting pair `monotone` fails on, on every face. I measured no cost. unsure.
- **S15** the fold row — it is the only must-refuse row and is degree 1 across the side, so S_t = D and `lean` is exactly zero; t-dependence is exercised by no must-refuse row. Same class as m1; I would look at any later row built on `blown_net`. sure.

## Spec deviations
- Reported by the author: no crossing reached at a door (wrong, m2); zero check at the middle only (m6, unscheduled); Interval pin stays pinned red on EMBEDSMOOTH's row.
- Not reported: the meet arm's wider scope (S5); the determinant being implied (m4); the `Departure` label (S6).

## Rubric
- Idiom and structure: 4 — small, well-factored functions; marked down for the `d = st` alias and the two-condition gate.
- Test quality: 3 — the three rows are sharp for what they hold (M2–M4 red by name), but the growth step survives 11,799 rows and no must-refuse row varies t.
- Doc and comment honesty: 3 — the blow-up and its Jacobian are stated checkably and correctly; a stale comment at the site, a cited theorem that does not quite apply, and two PR-body claims (m2, m3) that measurement overturns.

## Executed against read
- **Executed:** everything under Mutants and Probes; head and base fast sets of topo, sweep, editor-core; the three pins at three ε on head and on base; the nine waiting rows on head and base; the dome and wrapped lofts on head and base; the new rows timed alone.
- **Head runs were on the probe tree** (frozen head + probes, mutant switch unset); the base runs used head's test files over base `injective.rs`, `clearance.rs`, `shell.rs`.
- **Only read:** the PR body, the three tracker rows, `[topology.tiers]`, `singular_ends`/`spline_ends`/`collapsed_sides`, `NurbsSurface::rect_jet`'s doc and outline (its enclosure is taken as given).
- **Not done:** tour walk; clippy; `d9_mesh_goldens` on base (red on head, as the PR says); hosted CI.
- Wall clock: about 142 minutes by the box's clock, most of it six builds.
