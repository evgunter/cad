9654 FIX PASS: done. Branch head **2eba1df1cb**: my afb445ec6c, then your rect_jet doc-link commit on top, which I've pulled.

Local timings are the gate profile (libs at opt 1, integration binaries at opt 0 through the wrapper, RUST_MIN_STACK=8388608), on this box and not scaled to a hosted runner. **No PR opened.**

**Main result: `turn` alone now proves the meet arm**, and it was the one check left unpinned. R1's argument holds (2.1), Gale–Nikaido and the determinant check are gone, and every mutant below is red on a named row.

== 1. PINS
1.1 **Growing the cell to the side.** New row `injective::presentation_rows::a_wall_folding_back_on_itself_away_from_its_collapsed_side_is_never_certified`:
- R1's P6: S = ρ(t)·F(r), ρ = 2t − 1.8t², a flat fan folding back at t = 5/9.
- `blown_net` now takes a radial profile ([0, 1, 0.2]).
- Run on XLo and YHi, with cells away from the side, depths 2 and 3.
- Asserts: no pair whose stretches of the side overlap and whose ρ ranges overlap is certified. A non-vacuity count is included.
- Red under "no growth" (`grown = (lo, hi)`). Also red with that mutant and YHi alone.

1.2 **`turn`.** New row `a_wall_folding_inside_a_cell_at_its_collapsed_side_is_not_certified_there`:
- R1's P5 sheared wall S = (t(1+3r), t(1+3r)(r+20t), 0), degree (2,2), via a new `net_face_of_degree`.
- Hulls across the fold at depths 2–4 are not certified. The first 16 hulls at depth 9, a quarter of the way to the fold, all certify.
- Under "turn dropped" (`{ let _ = turn; true }`) it is red, and so are `a_wall_leaving_…_at_no_first_order_refuses` and `a_wall_folding_back_through_itself_…`.

1.3 **No-shared-edge gate:** stated at the site as scope, not proof (`injective.rs:1638`). A pair holding a shared edge meets along it, so no plane parts it; it is refused rather than split at every depth.

== 2. THE PROOF
2.1 **R1's argument holds. I checked it step by step:**
- For p, q, take the path (t₁,r₁) → (t₂,r₁) → (t₂,r₂). It stays in the grown rectangle.
- S(p) − S(q) = Δt·A + Δr·S̄_r, where S_r = t·D_r, so S̄_r = t₂·B. Here A is in S_t's hull and B in S_tr's: integral averages, convex boxes, piecewise smooth, so a knot either way is covered. `rect_jet` hulls every knot cell.
- Projected on (c, e) this is [P(A), P(B)]·(Δt, t₂Δr), whose determinant is exactly `turn` over the same two boxes.
- So `turn` one sign gives p = q, or both on the side, which is x. It also keeps S_t ≠ 0 (flaw e) and every point off the side off x.
- Written at `monotone_blown` (`injective.rs:1840`) as the site's proof.
- **Dropped: Gale–Nikaido, the determinant and D·c.** D·c is implied too.

**Certificate gain**, on R1's probe file (ba69bd0129), base 2c5dd48099 against head, gate profile:

| probe | base | head |
|---|---|---|
| P5, hulls certified of 2016 (372 hold the fold) | 325 | 999 |
| P2, hulls certified of 13,800 (60 nets) | 1,983 | 2,976 |

- P2 pairs are unchanged: 22,510 of 66,000.
- **All six of R1's probes pass on head with `turn` alone:** no certified pair or hull crosses, and none holds a fold (P1, P3, P4, P6 too; P6 reads 921 hulls certified of 3,228, none of the 824 holding the fold).

2.2 S_t and D are named apart. `monotone_blown` reads only the S_t and S_tr hulls (`st`, `str_`). `parted_at_collapse` reads D as the S_t hull over the grown cell, and says so.

2.3 Fixed the "each scaled by (D·c)²" text at the const (`injective.rs` ≈403) and in `docs/predicate-dimension-audit.md`; that row is rewritten for the turn.

== 3. SCOPE, CLAIMS, DOCS
- 3.1 **One gate:** `collapse_end` (`injective.rs:1687`) is asked by both arms, and `side_line` (1704) is the one reading of the side's line. The doc states the difference truly: the meet arm reads null-edge vertices at a spline side, and no edge bars it.
  - `CollapsedChart`'s doc (`clearance.rs:1086`) is rewritten to match.
  - `Boundary::collapsed`'s doc made no claim about readings, so it is unchanged.
- 3.2 The stale "Refused, never certified" comment is rewritten (`injective.rs` ≈1628).
- 3.3 New sweep row `a_loft_turning_past_a_full_turn_crosses_itself`: the lune and the pinned square at 0, 2.2, 4.4, 6.6 rad both read `Crosses` (slow set, 4.1 s). **The body's "could not be reached" is wrong. Correct it.**
- 3.4 The waiting rows are yours for the body.
- 3.5 New row `work/embed/a-first-order-zero-off-a-cells-middle-at-a-collapsed-side-ends-at-the-budget.md` (P3/M). `unled_at_collapse`'s doc now says it reads the middle only, and cites the row.
- 3.6 New arm label `CertificateArm::CollapsedSide` ("collapsed_side", `clearance.rs:1614`). The new arm's split uses it.
- 3.7 `collapse_end`'s doc: None on every chart but a spline net's. Analytic charts are discharged by kind; Approx is a fit the blow-up does not read.
- 3.8 The Interval pin is now pose by pose. `embedded_at_its_side` asks each named pose and names every one that is not embedded.
  - New `a_pinned_corners_wall_is_embedded_at_interval_as_built_and_far_out`: Embedded. Fast set, 0.15 s.
  - The pinned-red row now requires all three refusing poses by name with their payload: turned, non-dyadic, mirrored, each `Uncertified{3v1,6v1,Vertex 1v1,Departure}`.
- 3.9 EMBEDSMOOTH note: **marked unmeasured.** The 20.15° fan width was measured; the ~90° separation was computed by hand; no plane was run on (3,6). The EMBEDCHART note now cites its base (`embed/p1-remeasure` 7051ca621e) and says the probe was local and never pushed.
- 3.10 Dome pinned by `step-import` `a_spline_dome_is_embedded_whole`: dome.step and dome30.step both Embedded (slow set, 7.4 s). The file header is rewritten.
- 3.11 One `hull_of` (`injective.rs:5865`, now pub(crate)): the rows' copy is removed and clearance's meet branch calls it.
- 3.12 Filed `work/embed/the-collapsed-side-a-vertex-is-at-is-read-in-four-places-in-the-embedding-question.md` (P3/M). It names all four readers: `certify_self`, the whole-patch guard, `Along::collapsed`, `collapse_end`. Not unified here, since three are on the departure's ground.
- 3.13 Re-timed alone (fastest of two):

| row | time | set |
|---|---|---|
| f64 corner | 0.26 s | slow |
| Interval pinned | 0.28 s | slow |
| lune | 2.86 s | slow |
| crossing | 4.12 s | slow, added |
| dome whole | 7.36 s | slow, added |
| Interval as-built/far-out | 0.15 s | fast |

  The five topo rows take 0.010–0.106 s (fast).
- 3.14 Cost (temporary env-gated counter, removed): `monotone_at_collapse` takes about 10 µs a call. At least 200 calls (≈2 ms) on the lune's 2.5 s, at least 1,200 calls (≈13 ms) on the dome's 7 s. **Not hoisted.**

== MUTANTS (red, by row)
- **no growth** → `a_wall_folding_back_on_itself_away_…` (also with YHi alone);
- **turn dropped** → `a_wall_folding_inside_a_cell_…`, `a_wall_leaving_…`, `a_wall_folding_back_through_itself_…`;
- **grown the wrong way** → all four certify/fold rows;
- **zero check skipped** → `a_wall_leaving_…_at_no_first_order_refuses`;
- **plane signed one side** → `a_wall_folding_back_through_itself_…`.

== RUNS (all at afb445ec6c; your later commit is doc only)
- fmt clean.
- clippy -p topo,sweep,editor-core,step-import --all-targets --all-features -D warnings: clean.
- scripts/run-gates.sh: rc 0.
- work.py lint: ok.
- Fast sets, ci profile: **topo 5445/5445, sweep 3052/3052, editor-core 3372/3372.** The tilted_cap reds have gone on main.
- Slow rows of the two edited files: sweep 6/6, step-import 4/4.
- The five topo rows also pass at ε 1e-6 and 1e-12.
- Tour walk not re-run: no tour body reached this arm before.
