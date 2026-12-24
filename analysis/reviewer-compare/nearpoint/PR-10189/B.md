# Review B of PR 10189

## 1. Verdict
**APPROVE-WITH-FIXES.** The arithmetic is right everywhere probed and every enclosure produced is sound. The fixes are in tests and docs: two central mechanisms are pinned by no row, and three sentences claim more than the code does. No MAJOR.

## 2. Findings
**m1 MINOR. DEMONSTRATED, sure.** No row pins `(q − p)·A⃗`. Deleting `+ read.to_foot.dot(own)` (`curved.rs:7194`) passes every row, f64 and Interval, as does dropping `− stand * sin_q` from `up`, because all 46 records stand on their torus to rounding. A record that kills it: `Placed::about(700, 50, (0.4, 0.7))`, u 0.4 ± 7e-4, v ∈ (0.69, 0.71), rims at `minor + 2e-10`. Head 1.2e-13·A; mutant 2.0e-10·A, with the interval excluding the reference.

**m2 MINOR. DEMONSTRATED, sure.** No row pins topo's use of `curved_face_about`. Removing the early return at `topo/src/props.rs:5317-5321` passes the revolve and `tube_donut` rows, with misses nearly unchanged (head vs mutant over six poses, e.g. 8.2e-15 vs 1.8e-15). The body shows no measurable gain; `quad_lane.rs:166-170` has no row either.

**m3 MINOR. DEMONSTRATED, sure.** `Real::tube_stand` is not "within a few u" near the core circle. The last step `(minor² + past).sqrt()` (`real.rs:3309`) cancels. `f64::tube_stand(699.9999999990017, [0,0,-9.92e-10], 0, z, 700, 50)` gives −50.0 against −49.9999999985924, 2.8e-11 relative (~1e5 u). 2 mm off: 5.6e-13. The Interval is sound but 1.3e-8 wide. Other edges are ≤ 3.4 u over 20,000 draws. The f64 row's reference repeats the last step.

**m4 MINOR. DEMONSTRATED; sure on measurement, likely on severity.** "In ℝ it is the same number" and "any would be as sound" hold only for a loop on its torus. On m1's patch with rims at ±2e-10, flipping the pick (`curved.rs:6718`) moves f64 flux 4.0e-10·A, and the two intervals (7.2e-12·A each) are disjoint. The head's interval excludes the PR's own oracle (which reads the clause literally about the anchor) by 2.0e-10·A. The difference is (q − a)·(A⃗_stored − A⃗_torus), band × face size, and changes no decision. It differs from the letter of `.shape`'s "anchor's offset". Whether a README sentence, and so Ev, is needed is not the reviewer's to settle.

NOTEs:
- n1: `TubeSums.tube`'s `less + less − sines` (`:6849`) is order s⁵ from s³ terms (2.0e-13 on a 1 mm throat).
- n2: thin faces' error is the vector area's (3 rad × 1 µm ribbon placed: 2.0e-5·A shape miss, 6.5e-3·A wide; present on main).
- n3: the Pappus row no longer shows the f64 enclosure bracketing the truth.
- n4: no spindle sheet, reversed traversal, Dual or Sym in the new rows (probes read right).
- n5: a lift-reference mutant survives (`:6805`).
- n6: the met row is still open.
- n7: the revolve misses at most 8.2e-14, not 1.7e-13 (that is the guard).

Style:
- s1: `fold_torus_pieces`' doc still says split edges read bit for bit (`:6399-6402`); folding before the vector area would have kept bit-equality, so the loosening is a choice.
- s2: the empty rule has two dispatch sites (`:2237`, `:2300-2306`, `:2370`).
- s3: `torus_chart` re-matches the carrier with `unreachable!`.
- s4: unreachable `Defect` arm.
- s5: two `torus_loop`s and two `torus_face`s.
- s6: `axis_foot_in_range`'s doc says six inputs, `exact::tube_stand`'s four.
- s7: `Posed` payload placed by hand.
- s8: band pinned to the default ε.
- s9: the about-any-point row is bitwise by construction.
- s10: shape guards at 10–20× the misses.
- s11: "no Taylor rule" leans on `less_sin`.
- s12: docs longer than the code.

## 3. Claims
- C1 held (32 probe records against the oracle and an own double integral; f64 areas within 4e-16).
- C2 partly broken (m4).
- C3 held with m4's caveat.
- C4 partly broken (m3).
- C5 held but for n1.
- C6 held.
- C7 held (see s1, n3).
- C8 partly broken: red for five `TubeSums` mutants, rho, the tube term, plain `tube_stand`; surviving m1, m2, n5.
- C9 held as far as checked.
- C10 mostly held.

## 4. Rubric
Idiom 4; test quality 3; doc honesty 3.

## 5. Executed
New rows and cylinder rows at three ε; geom-core `tube_stand` rows; sweep revolve and `m6_tube`; geom-brep `torus iso_rectangle_door mesh10r1` (140) at default and 1e-6, 1e-12 unfinished; 15 + 1 + 1 mutants; the oracle and an own reference. Not run: main, mesh, editor-core, clippy, gates. Silent: s1, s2.
