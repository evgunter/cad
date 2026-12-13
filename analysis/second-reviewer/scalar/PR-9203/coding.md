# Blind coding: PR 9203, frozen head d4ec31e27 (unit diff 331a833e0..d4ec31e27)

Inputs: A.md, B.md and brief.md only. Instrument: DUAL-REVIEW-PROTOCOL rules 6 and 7, as SECOND-REVIEWER-PROTOCOL rule 7 carries them. "(checked)" marks a point I read at the head with `git show d4ec31e2729f:<path>`.

Verdicts: **A: NOT-MERGEABLE-AS-IS**, with 2 MAJOR, 6 MINOR and 2 NOTE. **B: NOT-MERGEABLE-AS-IS**, with 2 MAJOR, 3 MINOR and 2 NOTE.

## 1. BILATERAL

| # | One underlying finding | A | B |
|---|---|---|---|
| X1 | The f64 bracket (`one_foot.rs:217-238`) is the f64 sign of a rounded product of residuals and is not posed against the rounding reach. At shallow feet the exact foot lies outside the "proved" bracket. This repeats 9147's defect. It is sound at Interval. | MAJOR (F1), DEMONSTRATED. Exact-rational oracle: 81 of 100 brackets hold no exact sign change; misses up to 2.0e4 bands (shallow) and 3.6e5 (near-double). | MAJOR (F2), DEMONSTRATED. Six fixtures, up to 25 649 bands (ellipse at (1000,1000)); Interval holds the root in every one. |
| X2 | `geom-brep curve_face::rows::a_vertex_in_the_band_of_a_thin_ellipse_is_on_it` is red at ε=1e-12 at the head (`Escalated curve_carrier_gap 1.405e-12`) and PASS at the base. The carrier is in the box. Cause: the reach that `Foot::on_carrier` now adds to the gap has a floor of about 2 ulps of 1+\|t\| times the speed. | MAJOR (F2), DEMONSTRATED. Adds an 800×400 m ellipse probe at 1e-12. | MAJOR (F1), DEMONSTRATED. Adds a repro command and a default-ε probe (B-U2). |
| X3 | Most new reader guarantees are unpinned. These mutants stay green: reach dropped from the window, reach dropped from `foot_along`, `along` dropped from `within_span`, `gap_within_eps_along` without `along`, an unadmitted seed read as admitted. Dropping the reach from `on_carrier` goes red only in out-of-box `arc_held` rows. No row reaches `FlatSlope`. Halve-length, zero-tangent and no-bisection go red in both. | MINOR (F6), DEMONSTRATED (mutants one at a time). | MINOR (F3), DEMONSTRATED (the five survivors together over four crates). |
| X4 | `curve_foot_held_end` (`one_foot.rs:192-213`) is decided by the same unposed f64 sign. | MINOR (F4), DEMONSTRATED: 48 of 326 claimed ends are wrong, and a review row is red. | Folded into MAJOR F2 (last bullet) and claim 4. BY-INSPECTION. |
| X5 | No hosted gate ran at the head: the merge ref failed (run 49163061647) because the PR conflicts with main. | MINOR (F3), DEMONSTRATED. | Unranked (verdict paragraph), DEMONSTRATED. B also ran `run-gates.sh` locally: OK. |
| X6 | A sign-change bracket can admit a local maximum of the distance (a farthest point). | MINOR (F5), DEMONSTRATED. Parabola fixture: gap 1.0100000 against the seed's 1.0099980; `rising` is computed and never used to refuse. | Unranked (claim 3), BY-INSPECTION: "may land on a local maximum"; B built no fixture. |
| X7 | The `replace_face` corner-root row is red at 1e-12 at both base and head. It belongs to 9200, not this PR. | NOTE (F9), DEMONSTRATED. | NOTE-level (inside F1), DEMONSTRATED. |
| X8 | The PR's in-row "mutant" (`rows.rs:158`) is vacuous: it narrows a bracket already under two bands wide. | Style S6, BY-INSPECTION. | MINOR (F4), BY-INSPECTION. |
| X9 | The disclosed deviations are owed but no row is filed, and the kept-reader table is incomplete. | Style S9, claim 7 and Deviations, BY-INSPECTION. Missing readers: `Foot::seed()` consumers, `Foot::least`, `containment.rs:1053`, `edge_join.rs:1018`, step-import. | MINOR (F5) and S8, BY-INSPECTION. Missing readers: sector_face `spline_normal`, tier3 `decide_at`. The two lists do not overlap. |
| X10 | The Dual64 tangent matches a central difference on a curved carrier. At Dual\<Interval\> the tangent is −g_p/g′ at the one stored number, not the derivative of a member's own root; this is the quantity StoresCrossing documents. | Claim 5 "held", DEMONSTRATED on 3 carriers to 1e-9 relative. | NOTE (F6), DEMONSTRATED on 1 ellipse. B could not build a Dual\<Interval\> ellipse. |
| X11 | Ripple: re-bounding the 91 `StoresFoot` bounds onto `ScalarLanes` compiles except at one value-channel `parity` site. | Claim 10, DEMONSTRATED (`ring_path.rs:832`, the call). | NOTE (F7), DEMONSTRATED (`spline_wall.rs:265`, the callee's bound). Same site (checked). |
| X12 | Style, all BY-INSPECTION (A's item / B's item): shapes of "a foot and what holds it" (S1/S2); search-then-admit written three times (S2/S1); `gap_within_eps_along` as a third spelling (S3/S3); the dual lift copied (S4/S4); stale polish docs and the `curve_foot_polish` row name in `on_carrier.rs` (S5/S5); the hairpin row lost its branch pin (S7 plus a silent deviation / S6); the one_foot rows put their feet at the origin, blind to X1 (S6/S7 and F2). | Style | Style |

Severity divergence:
- X4: MINOR against a MAJOR it was folded into.
- X5 and X6: MINOR against unranked.
- X8 and X9: style against MINOR.
- X10 and X11: claim-level against NOTE.

On X1 and X2 the two severities and the DEMONSTRATED status agree.

## 2. UNILATERAL

**A only**
- **A-U1. MINOR, BY-INSPECTION (checked).** A fourth stored curve foot sits outside the door. step-import's `spline_end_param` (`build.rs:1446-1465`) stores `project_from_seed`'s `t`, and the result is ordered by a bare `t1 <= t0` (`:2723-2725`). The PR's sweep pattern does not list it.
- **A-U2. MINOR, BY-INSPECTION.** Both generic callers type `FlatSlope` and then discard it (`on_carrier.rs:761`; `pair_section.rs` `polished`). A failed admission returns the raw seed. At Dual64 only an exact zero refuses.
- **A-U3. NOTE, BY-INSPECTION.**
  - `Foot::seed()` hands an admitted T out without its bound.
  - `within_span` allows for `along` at the stop end only (`pair_section.rs:4112`).
  - At Interval, the held-end proof is read at the midpoint.
  - `replace_face` silently drops "clamped" for a root at a domain end, and an undecided end now becomes `ReanchorInconclusive`.
- **A-U4. Inside F5, DEMONSTRATED.** A foot's gap can now be worse than its seed's, which breaks `on_carrier.rs:36-37`. This is a sub-point of X6 and dedups into it.
- **A-U5. Inside F1, DEMONSTRATED.** At steep feet, 14 of 28 public `On` readings hand on a reach that the exact foot exceeds, by up to 105× (sub-band: 1e-4 of the zero at 1e-9, 0.12 of the zero at 1e-12). This is a sub-point of X1 and dedups into it.
- **A-U6. Style, BY-INSPECTION.**
  - S3: `decide_reaching` and `Reach::bands` go unused by the new readers.
  - S1: `Reach` is unwrapped to a bare f64 and its `across` dropped.
  - S8: `prove` reads a metres window its doc reserves for `decide`, and the residual product can underflow to zero.
  - S10: naming.
  - S11: `reach` locals renamed to `along` around the gate (unsure).

Unilateral MINORs at A's own severity: **2** (A-U1, A-U2).

**B only**
- **B-U1. Unranked (style S3 and claim 6), BY-INSPECTION; the call path is checked at the head.** `gap_within_eps_along` (`replace_face.rs:4745`) calls `decide_reported` directly. `gap_within_eps` (`:4572`) goes through `decided`, whose non-finite rule the new function skips, so an infinite gap reads definite past ε instead of Blocked. This is code class.
- **B-U2. Inside F1, DEMONSTRATED.** At the default ε, a 900 m in-box cubic on the domain [0, 1e-4] refuses its own exact points. This is the same floor mechanism, which A states generally ("speed × 2 ulps"), so it dedups into X2.
- **B-U3. Unranked (claim 12), BY-INSPECTION.** `curve_pair/polish.rs:97,101` has a projected Gauss–Newton foot step in `pair_held`. B itself calls it "a place, not a stored foot".
- **B-U4. Claim-level.**
  - StoresCrossing's dual refuses SplineFace as NotBuilt.
  - The three admissions use different speed bounds and `End` mappings (S1).
  - `seeded_foot` uses the whole-carrier sup.
- **B-U5. Framing inside F2.** The `Encloses` contract that the type joins the roster under is false at f64.
- **B-U6. Style S9.** A suggested fix: set the bracket's floor in the carrier's metres.

Unilateral MINORs at B's own severity: **0**. B's unilateral items are unranked or are sub-points of bilateral MAJORs.

## 3. CONTRADICTIONS

1. **The held-end-without-proof mutant gave opposite results.** A's stayed green on all four crates. B's went red on `topo replace_face::a_clamped_carrier_foot_is_the_held_end_knot` (opaque count 1→0).
   - That row (`replace_face.rs:7442`, checked) asserts `opaque: 1`, that the reading is taken, not what it answers.
   - So a mutant that drops the `prove` call goes red, and one that ignores its answer stays green.
   - The difference comes from how each built the mutant. Both agree that no row pins the answer.
2. **Claim 4 gets opposite labels.** A says "Falsified at f64" and measured it. B says "Held, with caveats" (subject to F2) and did not measure it. Both describe the same mechanism.
3. **Claim 5 at Dual\<Interval\>.** Both describe the quantity the same way. A holds the claim (the quantity is disclosed and matches StoresCrossing). B says it is not DL1's "derivative enclosures" and owes a ruling.
4. **Whether X1 reaches readers today.** A says yes (A-U5, sub-band misses at the public `On` reading). B says "latent": 3 000 in-box feet put the f64 bracket 0 bands off the Interval bracket.
   - The two use different units (whole bands against fractions of the zero), so the measurements do not conflict.
   - The impact readings do conflict.
5. **Not contradictions:**
   - The ripple site: both name the same `parity` call (checked).
   - Claim 12: B's hit stores no foot, and A says none reaches a body. B's "one hit" just omits A-U1.
   - Claim 3: A demonstrates what B suspected.
   - A's "no gate ran" (hosted CI) and B's local `run-gates.sh` OK.

## 4. TALLY (rule 6: (a) UNILATERAL and MAJOR · (b) code, test-gap or contract-API class · (c) dedup · (d) demonstrated · (e) fair pair)

| Candidate | (a) | (b) | (c) | (d) | (e) | Counts |
|---|---|---|---|---|---|---|
| A-F1 / B-F2: the f64 bracket (X1) | fail: bilateral | pass | one defect | pass, both | pass | no |
| A-F2 / B-F1: red at 1e-12 in the box (X2) | fail: bilateral | pass | one defect | pass, both | pass | no |
| A-F4: the held end (X4) | fail: MINOR, and B names it in F2 | pass | dedups into X1 | pass | pass | no |
| A-U5: the steep-foot reach | fail: sub-point of a bilateral MAJOR | pass | dedups into X1 | pass | pass | no |
| B-U2: refusal at the default ε | fail: sub-point of a bilateral MAJOR | pass | dedups into X2 | pass | pass | no |
| A-U1: the step-import foot | fail: MINOR | pass | its own | fail: inspection | pass | no |
| B-U1: the non-finite rule | fail: unranked | pass | its own | fail: inspection | pass | no |

**Tally: A 0, B 0.** Both reviews found both MAJORs (bilateral), so this pair counts as a fair pair that found a MAJOR. Unilateral MINORs: A 2, B 0.

## 5. FAIR / UNFAIR (rule 4)

**FAIR.** Both reviewers had the same brief and the same frozen head, were dispatched concurrently, and could not see each other's work. No orchestrator relaxation is recorded for either. What each left unrun is its own listed choice, not a difference in what it was permitted:
- A: wild demo, renders, the python suite at base, three reader mutants on topo and sweep.
- B: tour and wild demos, clippy, the slow set, the python suite at base.

Neither review was truncated: A's disk-full episode cost one batch of mutant logs, which A re-ran in the same session.
