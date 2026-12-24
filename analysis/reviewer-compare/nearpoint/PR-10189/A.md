# Review A of PR 10189

## 1. Verdict
**APPROVE-WITH-FIXES.** The maths is right. Every `TubeSums` primitive was checked by hand, and the probe records (spindle, senses, multi-loop, off-torus, near-apex, throat) agree with an independent quadrature and an exact re-implementation. No interval missed its own model's value. Fixes: one demonstrated f64 regression on small far rims, two test gaps, and doc overreach. The full four-crate suite was stopped after ~1,400 rows.

## 2. Findings
**MINOR-1. DEMONSTRATED, sure.** A small rim far from the origin reads its azimuth at the world origin's distance (an f64 regression). `torus_chart`'s arms `(start − centre, end − centre)` subtract the stored centre from carrier-evaluated ends, so the direction is off by ~ulp(coord)/ρ, and `ΔU − Δsin U` multiplies that by the strip. The record is a lemon (R −0.5, r 1), u ∈ (0.2, 1.5), v to v* − 1e-7, upper rim radius 8.7e-8. Flux miss over area:

| Pose | main | head |
|---|---|---|
| home | 2e-16 | 5e-17 |
| placed 600 m | 4.6e-13 | 4.0e-8 |
| placed 1.2e4 m | 8.7e-12 | 6.1e-7 |

It grows linearly with distance, and the interval is equally wide. The fix is radius·(cos t·x + sin t·y). Everything else the PR improves; near-apex patches go from 1e-5 to 1e-13.

**MINOR-2. DEMONSTRATED, sure.** Dropping `(q − p)·A⃗` (M1) survives 142 rows, because every record's vertices are on the torus. An off-torus record 1e-10 out goes from 5e-14 to 1.0e-10, and its own-lever interval becomes unsound. `the_interval_lane_encloses_every_torus_face` passes the mutant because it checks only about the origin (~1000× wider).

**MINOR-3. DEMONSTRATED, sure.** Nothing pins topo's `curved_face_about`: mutant M6 keeps `flat_bulge` and `m6_tube` green (the carry rounds a 700 m centre ~1e-13, under `RECORD_ROUNDING`). `quad_lane`'s branch has no test.

**NOTE-1. DEMONSTRATED.** `tube_stand` is not within a few u near the core circle: 1e-6 m off a 50 m tube it is 1.3e-9 relative off, while the plain formula is 7e-17 off. The interval is sound, 2e-8 wide. Other edges read to 1e-16.

**NOTE-2. DEMONSTRATED.** Only the loop's own reading keeps its bits whichever edge it starts from. The face flux changes under rotation of the start edge (3 of 4 rotations of a 200 km patch, up to 2.9e-11·A placed, via `loop_vector_area`'s order), and a split rim moves the area 1 ulp placed.

**NOTE-3.** The oracle re-uses the kernel's chart parse and the closed-loop vector area, so it is not fully independent. Six tight-throat records "miss" the oracle at 3.8e-13 while holding the kernel's own model.

**NOTE-4.** "No Taylor rule" leans on `less_sin`.

**NOTE-5.** "Area widths the same placed as at home" fails for a near-apex sliver: 1.1e-14 at home, 2.6e-10 placed (1e-20 m² absolute).

**NOTE-6. DEMONSTRATED.** Two unmentioned reds at 1e-6, both panicking in `geom` fixture constructors: `certified_torus_answers_hold_against_the_true_distance` and `every_torus_touch_holds_against_a_sampling_oracle`. Not verified on main.

**NOTE-7.** The head no longer merges cleanly with main.

**NOTE-8.** A wrong-first-rim mutant is equivalent in ℝ, caught only by a 4-ulp check.

Style:
- `curved_face_about` is a second empty-rule dispatch (matters most).
- `tube_stand` hand-copies `axis_foot`'s scaffolding in seven files, and the two range-check spellings differ (matters most).
- `from_middles` overloads `StoredRim`.
- The about-any-point row is bitwise by construction.
- The fold's justification has gone partly stale.
- The near-core limit is undisclosed.

## 3. Claims
- C1 held (spindle apple and lemon, both senses, near-apex, apex-to-apex wedges, two holes both orders, top and bottom, seamed band, off-torus; spindle at home to 1e-16).
- C2 held: per-loop q sums to S(l) in ℝ, and the choice of p moves the value only by the record's inconsistency off-torus. A README `.shape` line is owed.
- C3 held with caveats (70 records at three reference points).
- C4 held except near core (NOTE-1).
- C5 held.
- C6 held, with gaps in MINOR-1 and MINOR-3.
- C7 justified (pad 0 states nothing of rounding; folding pieces could have kept bit-equality).
- C8 partly broken: M2, M3a-c, M5 killed; M1, M6 survive; M4 equivalent.
- C9 held for the named reds; see NOTE-6.
- C10 mostly held.

## 4. Rubric
Idiom 4; test quality 3; doc honesty 4.

## 5. Executed
Four crates' tests built; touched rows at three ε; torus/spindle/lemon/tube subsets (geom-brep lib 164, topo 165) at three ε; named reds; seven mutants; a pre-PR reader on the same records; the oracle, an independent quadrature and an exact re-implementation. SILENT: MINOR-1 and NOTE-1.
