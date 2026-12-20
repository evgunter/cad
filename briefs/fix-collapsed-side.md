# Fix pass: PR 9654, the collapsed side (`embed/collapsed-side-certificate`)

You built this unit. Both reviews are in: APPROVE-WITH-FIXES, no MAJOR, and no false certificate in either reviewer's probes. They are on `analysis/second-reviewer/embed-collapsed-side`, under `analysis/second-reviewer/embed/PR-collapsed-side/`, as `R1-report.md` and `R2-report.md`; read both in full. The probe branches are `embed/collapsed-side-review-fd32dd` (R1, ba69bd0129) and `embed/collapsed-side-review-233b4b` (R2, e7cd164268). Their probes and env-switched mutants are there to reuse.

The branch head is now 2c5dd48099. The orchestrator merged main into it (one `.config/nextest.toml` line) and it is green. Pull it first. Push to `embed/collapsed-side-certificate`. Open no PR.

## 1. Pins (each red under its mutant; name the row)
1. **Growing the cell to the side** (`blown_jet`) is load-bearing for soundness and pinned by no row.
   - Under "no growth", R1's P6/P2 and R2's fold net get false certificates: 96 and more.
   - Every PR fixture is degree 1 across the side, so `S_t` does not depend on t, and every cell asked is `at_side`.
   - Add a must-refuse row of degree ≥ 2 across the side, whose `S_t` varies with t, with cells that do not reach the side. Take R2's "fold opening at t = 0.556" net, or R1's P6 radial fold ρ = 2t − 1.8t². It must be red under no growth.
   - The fold row is `XLo` only. Run the must-refuse row on a high side too.
2. **`turn`** must be load-bearing in some row. Today the "turn dropped" mutant survives everything. If 2.1 below holds, `turn` carries the proof alone, so pin it with a row red under "turn dropped": R2's determinant-fold wall `S = t(1+a·r)·(1, r+b·t, 0)`, or R1's P5 sheared wall.
3. **The no-shared-edge gate in `certify_self`** (R2's M11): pin it, or state at the site that it is scope only (the plane proof does not use it).

## 2. The proof, and the determinant
1. **Gale–Nikaido is cited outside its hypothesis.** Φ is only piecewise C¹ across a C⁰ knot, and every fixture is degree 1 along the side with a knot that the hull straddles. R1 (m4) gives a shorter argument that covers that case:
   - project S − x onto the (c, e) plane;
   - for two points the mean-value matrix is [S̄_t, τ·R̄], with S̄_t in the S_t hull, R̄ in the S_tr hull, τ > 0;
   - its determinant is τ·(S̄_t × R̄), which is `turn` with S_t in D's place;
   - since D and S_t share one hull, `turn > 0` alone proves the map one-to-one.

   Check this argument yourself, step by step. If it holds, write it at `monotone_blown` as the site's proof. Drop Gale–Nikaido, and drop the determinant check, which R1 finds implied by `turn` (pointwise det·(D·c)² = (D·c)·(S_t × D_r)) and which costs certificates: P5 certifies 325 hulls with it and 999 without. Report the certificate gain on P5 and P2.

   If the argument has a gap, keep the checks and say why. The orchestrator will have R1 delta-check whichever you do.
2. `let d = st;` (injective.rs ≈1766): D and S_t are different quantities sharing one hull. Name them apart, or say at the site that they share one enclosure and why that is sound. With 2.1, say which check uses which.
3. The "each scaled by (D·c)²" nit (injective.rs 401–405, `docs/predicate-dimension-audit.md:844`): D·c is not scaled. Fix the sentence there and in the audit doc.

## 3. Scope, claims and docs
1. **The scope gate is two conditions in two places.**
   - `certify_self` asks for no near edge and `collapse_end`.
   - `monotone_at_collapse` asks for `collapse_end` and the rectangle reaching the side's line, with no edge condition, and it walks `collapsed()`, which holds null-edge vertices. It returns `Some(Certified)` on a side with a null edge (R2's `probe_the_scope_gate` (c)). That is sound, but `CollapsedChart`'s doc (clearance.rs ≈1091, injective.rs 1150–1155) and the PR body say otherwise.
   - Either make it one gate, or state both truly and correct the docs.
2. **The stale comment** at injective.rs 1563–1566 ("Refused, never certified"): say what is true now.
3. **A crossing does reach the gate.** R1 (m2) built lofts that turn forward past a full turn: the lune at 0, 2.2, 4.4 and 6.6 rad, at six sections to 6.5 rad, and the pinned square. They pass the loft door and tier 3 and read `Crosses` on the head, against `Refused(CollapsedChart)` on the base. Take one or two as door-level must-not-embed rows, slow if need be, and correct the PR body's "could not be reached".
4. **The waiting rows.** "The rows that waited on this: 9 of 11 pass" is no evidence: all nine pass on the base too, and nothing on the production path asks this question of a loft. The PR body says so (I'll write it from your report).
5. **A zero of S_t off a cell's middle** ends at the budget, not at a named refusal. `[topology.tiers]` says such an order is not enough at any depth. File a row for it (EMBED, your call on band and cost), and make `unled_at_collapse`'s doc say it reads the middle only.
6. The split on the new arm is labelled `CertificateArm::Departure`, the same payload as EMBEDSMOOTH's open row at this vertex. Give it its own label, or say why not.
7. `None` "on an analytic chart" (≈1615): the code turns away everything not `Surface::Nurbs`, `Approx` included, whose fit `singular_ends` reads. Say which is meant.
8. **The Interval pin** stops at its first refusing pose (turned), so three of the poses the PR claims are reached by no row. Make each pose its own assertion or row. R2 measured them: a hundred units out reads Embedded; non-dyadic and mirrored read `Uncertified {3v1, 6v1, Vertex 1v1, Departure}`.
9. **The EMBEDSMOOTH note's** "the blow-up's plane would also part the pair (3, 6)… about 20° wide and about 90° apart" is a prediction with no run behind it. Run it, or mark it as unmeasured. EMBEDCHART's note cites "an env-gated probe at `certify_pair_in`" with no branch or commit: add them.
10. **The imported spline dome** (`step-import` `spline-pole/dome.step`, `dome30.step`) now reads Embedded whole (3.2 s), against `CollapsedChart` on the base. Pin it with a row (slow if need be), and fix `a_spline_walls_pole_is_read_where_its_half_bands_meet.rs` 10–14, whose header says it ends at `CollapsedChart`.
11. **The duplicate `hull_of`** in the rows (≈41072) shadows the module's at 5784, and `clearance.rs` spells it a third time. Use one.
12. A fourth reader of "the collapsed side this vertex is at" (≈1615) sits beside `certify_self`'s, the presentation's and `Along::collapsed`. Use one if you can, or file it with the readers EMBEDCHART logged.
13. `.config/nextest.toml` 1141–1143 carry timings taken when the rows refused. Re-time them alone and move any row now under the 0.25 s bar to the fast set.
14. Cost: `monotone_at_collapse` rebuilds `collapsed()` and re-reads `singular_ends` for every meeting pair `monotone` fails on. Measure it on the dome and the lune. Hoist it if it is measurable; otherwise state the number.

## Then
Run:
- the slow-set filter for the diff;
- topo's, sweep's and editor-core's fast sets;
- new rows alone;
- fmt, clippy `-D warnings`, `scripts/run-gates.sh` and `work.py lint`.

Report as a fix pass: each item → what you did (file:line, rows), the mutants red by name, the numbers from 2.1, the timings and the head sha. Use send_message to the orchestrator, starting "9654 FIX PASS". Then end your turn.
