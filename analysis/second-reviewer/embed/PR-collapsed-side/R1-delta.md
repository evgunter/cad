9654 DELTA — head 2eba1df1cb, the two non-merge commits afb445ec6c and 2eba1df1cb read against e989e91be6; the main merge 2c5dd48099 left out. No MAJOR, no MINOR. Probe branch `embed/collapsed-side-delta-b8260b` (e41ed3c3a4; no PR): the head plus my six probes and three env-switched mutants.

**(1) Turn-only: HELD.** I checked the doc at `monotone_blown` against the code line by line.
- The path (t₁,r₁) → (t₂,r₁) → (t₂,r₂) stays in the grown rectangle, which is convex and holds every point's segment to the side.
- A is an average of S_t on the first leg, so it lies in the S_t box. S̄_r = t₂·B with B an average of D_r, itself an average of S_tr, so B lies in the S_tr box. Both are averages of a piecewise-smooth chart, and `rect_jet` hulls every knot cell the rectangle meets, so a knot on either axis is covered.
- The projected matrix's determinant is exactly the coded `st·c * str_·e − st·e * str_·c`, evaluated with the two boxes independent.
- One sign forces Δt = 0 and t₂·Δr = 0: the same point, or both on the side. t₂ ranges over the whole grown reach including 0 (and ≤ 0 on a high side); the argument needs no sign of it. The "swap p and q" remark is harmless but unnecessary, since Δt = 0 already puts both on the side.
- Gale–Nikaido, det and D·c are gone from code, the site constant and the audit row.

**(2) Growth pinned: HELD.** Under "no growth" (`grown = (lo, hi)`), `a_wall_folding_back_on_itself_away_from_its_collapsed_side_is_never_certified` goes red; the other four rows stay green.

**(3) Turn pinned: HELD.** Under "turn not read" (`return true`), red on `a_wall_folding_inside_a_cell_at_its_collapsed_side_is_not_certified_there`, `a_wall_folding_back_through_itself_…` and `a_wall_leaving_…_at_no_first_order_refuses`. Under "S_t·c alone", red on the first two.

**(4) Six probes on the head: HELD, the lane's numbers reproduced.**
- P1: 48 configurations, no false certificate.
- P2 (60 nets): 22,510 pairs and 2,976 hulls certified, none crossing.
- P3: every row `bad 0` (24 of 24).
- P4: no certificate at a first-order zero.
- P5: 999 of 2,016 hulls certified, none of the 372 holding the fold.
- P6: 921 of 3,228 hulls certified, none of the 824 holding the fold; 2,270 pairs.

**(5) Gate and label: HELD.** Both arms go through `collapse_end`, and `side_line` is the one reading of the line. `CertificateArm::CollapsedSide`'s doc names only the plane reading, which is the only place it is used. No other match on the enum needed an arm.

**Newly broken: nothing found.**
- Fast sets (topo, sweep, editor-core; ci profile, RUST_MIN_STACK=8388608): 11,824 / 11,824.
- Slow rows of the two edited files: 10 / 10, including `a_loft_turning_past_a_full_turn_crosses_itself` (3.8 s) and `a_spline_dome_is_embedded_whole` (7.6 s). Neither runs in the fast set.

**NOTE (none blocks):**
- A meeting pair at the side that the turn does not decide still splits as `CertificateArm::Monotone` (`clearance.rs`, the meet branch), so a budget stop there will not say `collapsed_side`. The label's doc does not claim otherwise.
- `CollapsedChart`'s doc lists three refusals and omits a fourth the code has: a vertex at no one side (`collapse_end` → `None`).
- `a_pinned_corners_wall_is_embedded_at_interval_as_built_and_far_out` is in the fast set. It read 0.175 s in a ten-row run and 0.364 s inside the full parallel run here, against the lane's 0.15 s alone. It is near the 0.25 s bar for an added row; I did not time it alone three times.
- The PR body's "could not be reached" and "9 of 11 waiting rows" sentences are the orchestrator's to correct, as the lane says; I did not re-read the body.

Not run: the tour walk, clippy, hosted CI, and the ε 1e-6 and 1e-12 rows.

CLOSED
