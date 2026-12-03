# Review B — PR 8142, second-order-arm, frozen head `04fefe7f4`

**Verdict: APPROVE-WITH-FIXES.** On its own the head is sound as far as I could test. Its CI kernel reds are only
the brief's list: cone-legs, `recourse_roster` (`containment_test_gap`, main's) and the two inherited slow rows.
Fix before merge: M1 (no row pins the soundness guards), M4 (mirrored tie `sides`), M2 (composed with 8153, the
three witnesses refuse).

**Probes** (`embedcorner/review-second-order-arm-b`): `crates/sweep/tests/review_second_order_arm_b.rs` and
env-gated mutants `REVB_MUT` in `injective.rs`. The mutant set is 21 `injective` unit rows plus 149 `sweep::all`
rows (the 89 `wedge_end_doors`, the kiss, the tie fact, near-tangent, tang, parallel-cylinder, ruling, knife and cusp
rows). The base passes 148 of 149; the one red (`pi_seam_and_kiss…a_rim_offset…`) is a known main red (`work/green/`).

## Per claim
1. **HOLDS**, but the edge half holds for a reason other than the one the docs give (N1).
   - Vertex: the arm decides both conceded terms at the tie's arm (slopes Zero; the bend's sagitta past K·ε), so an
     unread crossing is at most (ε/arm)²/2κ ≤ ε/4K deep.
   - Edge: the arm does not decide the first-order term. Tier 3's End fold decides the sine and κ_rel at
     `folded_lever_arm` = min(curvature arms, reach) (`dihedral.rs:1164`), and that is what bounds the crossing at
     ε/4K. `extent_of`'s run can be much longer than that arm: the kiss has run 2 against reach 0.5.
2. **HOLDS.** Taylor covers all of R for a cell larger than the run; a short run only refuses more. `cellrun` reds
   the kiss and the box (reproduced); `lever` (edge run ×10⁶) reds only 2 unit rows; `vlever` reds nothing (M1).
3. **HOLDS.** No `HORN_PIECES` or horn reader is left. The cap horns are read on main's paths: crease pairs by the
   carrier arm or a plane, the walls by `tied_apart`; every pose is `Embedded`. Per-cell arm not traced (unsure).
4. **UNSURE.** Undecided splits, and `Err` depends on the face, not the cell. But at an End edge the pair refuses
   at once if *either* face is `stuck` (`injective.rs:11767`), a cell state; the first-order path needs
   `stuck_together`. No row reaches this.
5. **HOLDS** (`embedded_in_every_pose` mirrors). The direction is not load-bearing for soundness: `anysign` (either
   strict sign of the bend certifies) reds nothing, and either sign does prove the curves apart. `toward` reds the
   tangent hole (reproduced). So the fact's direction gates completeness only.
6. **UNSURE** (by inspection; no bodies built). Three faces and a shared edge are handled by `vertex_alone` and the
   per-pair reading; a line on both faces by the 8097 settle. The faces' sines off ψ get no band (M3).
7. **HOLDS.** `Facts::new` takes `across` = parting/|parting|. Neither `kappa_rel` nor `TiedVertex::across` is read in
   `injective.rs`. An out-of-plane bend lifts a side off ψ, `on_side` fails, and the pair refuses.
8. **HOLDS** on the set: nothing moves to a refusal or away from `Crosses`. TANG's fat∖thin has two coincident
   π-seam edges and no End edge, so the arm never runs (its `Crosses` is the distance arm's; the PR's 8.9e-16, not
   re-measured). Tier 3 refuses curvatures in band first. The arm has **no negative row** (M1).
9. **HOLDS for the lane's set** (`cellrun`, `toward` reproduced), but every lane mutant that reds a witness makes the
   arm refuse more. The soundness guards survive:

   | `REVB_MUT` | what it drops | reds |
   |---|---|---|
   | `opp` | `sx == flip(sy)` (faces on opposite sides of ψ) | **nothing** |
   | `slope` | the slopes decided equal at the vertex | **nothing** |
   | `onside` | `curving`'s zero side on ψ at the band | **nothing** |
   | `vlever` | the tie's arm ×10⁶ | **nothing** |
   | `lever` | the edge run ×10⁶ | 2 unit rows |
10. **HOLDS.** The diff has no `tied_germ_turn` call and no Zero/Singular policy.
11. **FALSIFIED** (M2). The refusal shape matches; where it is placed does not.
12. **HOLDS.** Kernel reds are the brief's list; the PR body's "red on three tests" omits `recourse_roster`.

**Added — the moved fact under motions and mirrors: FALSIFIED for `sides`** (M4). Ray, across, parting, κ_rel,
horn, End classes and runs all match a fresh tier-3 read of the image (turn and mirror), in the carried edge order.

## Findings
- **M1 MAJOR (DEMONSTRATED): no row pins the arm's soundness guards.**
  - `opp`, `slope`, `onside` and `vlever` each leave all 170 rows green.
  - No unit row reads `tied_apart` or `tied_side`.
  - By the PR's own rule ("a guard no row can red is a finding"), each guard needs a negative row that goes red
    without it. Example: two faces on one side of ψ that meet off their tied sides; `opp` certifies them.
- **M2 MAJOR (DEMONSTRATED): this PR and PR 8153 do not compose.**
  - Probe: the head merged with tied-interim `1ebad3427`, both `Facts` fields kept, this PR's test file kept.
    It builds; I committed it locally only (`ca8cca1d5`).
  - All three witnesses refuse at **depth 0**: the kiss `Vertex(3v1)`, the tangent hole `Vertex(11v1)`, the box
    `Vertex(6v1)`, each `Uncertified { Vertex, SecondOrder }`.
  - Why: 8153 refuses every pair that would *split* near a tied vertex. This arm reaches its verdicts through
    splits: the End branch splits a wide cell (its `sin²+cos²` does not decide), and `tied_apart` reads at depth.
    The caps' horns are tied vertices, so the strut's pairs are caught too.
  - 8153's `a_solid_holding_a_tied_vertex_refuses_second_order_naming_it` pins the tangent hole to refuse, and
    passes on the merge.
  - The PR body's "keeps its refusal only where `tied_apart` does not certify" is false. Whichever PR lands second
    must re-scope the interim, which needs a ruling.
- **M3 MINOR (BY-INSPECTION, unsure): `tied_apart` holds no band on the pair's opening.**
  - Every other separator in `departure` sums the two sines through `parts` (`injective.rs:11896`). Its doc says
    that sum is what stops an ε-move turning the faces through each other.
  - `tied_side` reads each sine for sign alone (`departing`). Two faces near ψ, within ε of each other over an area,
    certify. The conceded points stay in band, so this is a policy gap, not a crossing shown.
- **M4 MINOR (DEMONSTRATED; `the_moved_tie_fact_matches_a_fresh_read_of_the_image` reds): mirrored `sides` arrive.**
  - After a mirror, every carried tie's `sides` arrive at the vertex. That breaks `TiedVertex::sides` ("leaving the
    vertex; a horn's leaving side first", `rest_facts.rs:82`).
  - A fresh read names the mates, in the other order.
  - `Tier3Facts::moved` ("every other fact is … a key, the same on the image") is false for that key.
  - Nothing reads it today: `injective` reads `edges`, and check 9 reads its own body. The §5 sweep missed it.
- **M5 MINOR (likely): a known gap lost its row.**
  - `a-horn-on-a-curved-faces-chart-is-read-by-no-corner` was filed at `5390a52f0` and deleted with the horn reader
    at `03e5df4c5`. Its finding (`curve_onward` reads no cusp on a curved chart) did not depend on that reader.
  - Its parent closed on evidence from plane caps alone. E7 still promises second order where "a face's two edges"
    leave a vertex (`ERROR-DESIGN.md:412`).
- **N1 NOTE (likely):** the concession (`injective.rs:143-149`) should cite tier 3's fold arm for the edge, not
  "tier 3's run" (claim 1).

## Style
Exercised Q1–Q6 (Q3 by mutation) and Q7 as below. Q8: `rest_facts.rs` read whole; `injective.rs` (37.5k lines)
only in the diff and its callees.
- **Q1, likely.** `link/second_order.rs` already reads sheets along one ray parting one order down (`parts`, `cusp`).
  - It **charges** the first-order residue (`Reading::charged`, `LINK_SECOND_ORDER`); `tied_apart` **concedes** it.
    That is two policies for one germ question.
  - The relative-curvature sagitta is now decided at four K sites: `MATERIAL_CUSP_SIDE`, `tied_vertex_parting`,
    `LINK_SECOND_ORDER`, `SELF_INTERSECTION_SECOND_ORDER`.
- **Q1, sure.** The "side lies on ψ at the band" predicate (the side's box, then `on_side … is_zero`) is now written
  three times: `sign_on` `injective.rs:11403`, `curving` `:1323`, `tied_side` `:1507`. The copy is self-declared
  ("as `sign_on` reads a zero side").
- **Q2/Q7, sure.** The name `across` holds the distinction its own doc warns about. The question's `Tie::across`
  is the *whole* parting's direction; `TiedVertex::across` is the in-plane one the PR exists to avoid.
- **Q4/Q5, sure.** Stale prose:
  - `CertificateArm::SecondOrder`: "Not built; a pair that needs it refuses" (`clearance.rs:978-981`, public);
  - `cusp`: "the second-order arm that would read it is not built" (`injective.rs:12945`);
  - `CUSP_DEPTH`: "the second-order arm (`work/embed/…`) retires the dial" (`clearance.rs:223`). The arm is built,
    the dial stays, and the path has moved to `work/embedsmooth/`;
  - `Geometric`: "facts … never read against a body they were not decided on" (`rest_facts.rs:296`). A moved body's
    facts are derived.
- **Q5, sure.** The new audit row says the curvature is "decided one strict sign (`departing`)". `departing` reads the
  faces' sines; the curvature's sign is the sagitta's lower bound.
- **Q3, sure.** `the_class_decides_which_separators_run` pins only that two flat faces split, the completeness
  direction. Nothing reaches the End branch's stuck refusal.
- **Q6, likely.** Pitfall 5 is called binding, but it guards completeness only (`anysign`). The rationale and the
  code disagree, and neither says why.
- **Q7, unsure.** `tied_side` never checks that the side it finds on ψ is the tie's edge. That is harmless
  (claim 5), but past choosing `toward` the fact's `edges` do nothing.
- **Q2, unsure.** The End branch has its own refine/split exit beside the first-order one, with a different stuck
  rule (claim 4): two near-parallel exit policies in one function.
