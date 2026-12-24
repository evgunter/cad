Re-read: PR 10159 at 558b9d82c — what the fix pass made new

**Verdict on the unit as it stands: APPROVE.** The finding of the first read is repaired and holds under tighter rows than the author's. The new reading of a spline face is sound by inspection and by the rows. Two NOTEs, neither blocking. Three claims are not settled (4 in part, 3's knife-edge, the release timing).

Rows: `scalar/review-volume-tolerance-2` @ 4c97193 (no trailers), from the frozen head. Three rows, all green.

## Findings

**1. NOTE · DEMONSTRATED (measured) · sure — the looseness promised is under what a pole row gives.**
`pncad.pyi` says δ is "a few per cent over on a spline face", GUIDE "a few per cent on a spline face", `HoldsAt`'s doc "9% on an imported spline dome". An octant with one side at a pole, 1 m and 0.05 m at ε 1e-9, reads δ/(ε·A) = 1.133 (`review_boundary_move`, printed). `a_patch_with_a_pole_holds_the_shell_over_it`'s own doc says 14%. So the three user-facing sentences promise less than the kernel's own row allows. The number is sound; the sentence is short.

**2. NOTE · BY-INSPECTION · likely — the author's two rows are weaker than the brief's claim, and pass for it.**
`a_little_under_what_it_was_told…` tests `t − δ/4`, where the doc promises δ/8. `a_budget_that_ends_first…` restates the claim under the *pinned* budget, not the 128 readings it was told under. Both stronger forms hold (my rows), so nothing is wrong, but the rows as written would stay green if `TOLD_WITHIN` went to 1/4.

**3. NOTE · measured in debug only — telling the number costs.** The rod's first ask took 90.9 s in a debug build, where the asks of the first read ran 31–34 s. The author's release times were not repeated.

## Claims

1. **Told is close to the least, and always enough — held.** Rod (0.4 m × 0.6 m): bracket 0.054 of δ, told 2.754e-9 m³ (it was 3.705e-9). Holds with `t`; does not with `t − δ·(1/8 + 1e-3)`. `Contains(V, V)`: holds with the range told; does not with either end moved in by that much. Budget of 128 readings on the small rod: bracket 0.82 of δ, still `Undetermined`, and the claim holds with what it was told **under those same 128 readings**. By argument too: any round has `hi + δ ≥ hi* + δ* − width*`, and `width()` counts the area's share. At `f64` only; a lofted rod is not built at `Interval`, and the topo rows cover `Interval` on planar bodies (18 pass).
2. **Once undetermined, it stays or is proved — held by inspection.** `Told::take` ignores a refusal or poison once set, which is right: the earlier certified round already proves it. A later `Settled` cannot follow from sound brackets (`lo + least > b + τ` contradicts `hi' + δ' ≤ b + τ`), so that arm is unreachable; at a rounding scalar only derived rounds reach `take`. No row exercises a late poison.
3. **`looks_at` — held by inspection, knife-edge not settled.** It derives again on `Settled`, `Poisoned`, the first `!could`, and afterwards only when the rounded bracket tells; the exhausted walk derives its last round whatever. A claim whose rounded reading says "could" while the derived one would not differs only within rounding of a threshold. I built no such case.
4. **The ε offered — held in part.** `an_eps_is_offered_only_where_the_change_at_it_clears` passes, and the cube's ε is now 0.499–0.501 of the run's. **Not done:** validating a body at the ε offered and restating. I found no door for a `Tol` other than the witness in the time. The area is the told round's; δ's area term does not depend on ε, so that reads right.
5. **A part's reading — held by inspection and rows.** `Ball::of_vectors` of the ratio vectors holds the convex hull; `cross` and `norm_sq` round outward; a part's area is `sup‖S_u × S_v‖·du·dv` off the product ball. `a_parts_angle_and_ball_hold_what_is_in_it` passes. High weights, full-multiplicity knots, a ceiling degree and a creased chart were **not tried**.
6. **Nothing leaned on 0.25 — held.** `leaning` (tan θ exact, `H = ε(1 + 2 sin θ tan θ)`), `over_cosine`, and the trims at the steepest sine are exact in θ, not first-order. Counted at sine 0.5: walls and caps of r 0.05, 0.3, 1, 2, 9 ε all hold their shells (wall r 9: 1091 against 597; cap r 9: 917 against 142).
7. **Looseness said — both allowances true; the second is understated** (finding 1).
8. **Off the record — held.** `what_steers_the_walk_leaves_nothing_on_the_log` passes (2 and 4 logged). Ledger row is F63 after the merge.
9. **The merge — held by reading.** `--remerge-diff` is `lo()/hi()` → `certified_lo/hi`, F61 → F63, and main's `deciding_walk` dropped for `claim_walk`. `recourse_roster.rs` is gone because main removed it. Main's two asks with tolerance 0 were not run.
10. **Sections 2, 4, 6 — held.** `1/cos θ` as 1 reddens `a_part_is_charged_for_its_tilt` alone; trims dropped reddens `a_spline_faces_trims_are_charged` alone. The module says that a move leaves a body and that a face ends on its edges' stored curves; `edge_change` and `face_excess` state the at-rest premise. Python carries `change`.

## Executed

- Built the frozen head (debug). Two env-switched mutants in `boundary_move.rs`, off unless set.
- Green: geom-brep `boundary_move::tests` (7) and `review_boundary_move` (2); topo `measure_door_rows` + `props::settle::tests` (18); sweep `a_claim_on_a_volume_states_its_tolerance` (3), `review_volume_tolerance` (2), and my three.
- A dome's quarter: 431 parts, 0.35 s in debug (about 4.5 s a call at the old head).

## Not settled

- **Release timing** of a claim on a body with pole rows beside its walk: not run; the builds took the time.
- Claim 4's restating at the ε offered; claim 3's knife-edge; claim 5's hard charts; `Interval` on a quadrature body.
- Python suite, gates, hosted CI: not run.
