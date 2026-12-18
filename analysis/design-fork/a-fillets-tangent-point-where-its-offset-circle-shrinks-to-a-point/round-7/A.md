## For Ev

**I sign D2, and D1 and D3 with three amendments.** None of them changes the state. One closes the joint question inside D1, and two fix D3's statement of the newly refused class.

**Amendment 1, to D1's first clause: add "in any frame".**
> A place along curves that agree within ε, a tangent joint as much as a crossing's root, claims nothing along them **in any frame**; what is decided from it reads how far points of the body would move.

Reason: `[placement.frame]` promises "the body up to that rigid map … the same in any frame". A reader could take "the body" to include a vertex's place. With these three words, D1 itself says that the joint's place differing between frames by its slide is no breach. The round-4 DESIGN sentence then has nothing left to decide (point 1).

**Amendment 2, to D3 (1): the class is not only nested fillets.** The pointwise window in run length is K·ε·R/(min(R, |ρ|)·s), where s is the sine of the sweep under a quarter turn and 1 beyond.
- It widens past main's Kε in two cases: on a nested leg (|ρ| < R), and for any fillet sweeping under a quarter turn (s < 1), nested or not.
- So "A nested fillet whose leg runs on…" should read "A fillet whose leg runs on…".
- Main refused at most Kε of run; a fillet sweeping 6° on an outside tangency now refuses up to about 10·K·ε of run.

**Amendment 3, to D3 (2): state the class by its rule, and mark the numbers as the current means.**
> (2) A fillet near a half turn whose offset curves are not decided tangent, where the rounding of its inputs, levered to its arc, would move the arc past the headroom; today roughly 0.01° at ε = 1e-9 and ten-odd degrees at 1e-12.

Reason: the margin's exact factor and form are the builder's to settle (point 3). A factor of 2 there doubles both angles, so D3 should not pin them as exact.

## Answers to the three points

**1. The joint: D1 replaces the `[placement.frame]` sentence; nothing needs to stand beside it.** (likely)
- That sentence asked one thing: does "the body … the same in any frame" cover a tangent joint's place along its curves? D1's first clause, amended, answers it.
- The answer is also where PR 9181 put the same principle for a crossing's root: the stored place claims nothing along the curve, and readers ask a form the sine does not enter.
- The joint is a tangent contact, not a crossing, so it follows 9181 by analogy and not by its letter. That is why D1 names the joint explicitly.
- The test that puts the joint on the claim-nothing side is D1's own second half: its rounding moves no point of the body. The slide stays inside the stretch where the fillet and the leg agree within ε.
- PR 9013 should say the sentence is withdrawn in favour of D1, so Ev is not asked the same thing twice.

**2. The 3.78 ε clause: true still, but D3 rightly leaves it out.** (likely)
- *The report that drops it gives the wrong reason.* The pointwise margin bounds how far the *arc* would move if the fillet ended at the leg's end. It does not bound how far the leg's run stands off the fillet's circle, x²·|ρ|/(2rR). Where s = 1 (a quarter turn up), the pointwise window in run length equals the unit's, K·ε·R/|ρ|. A run at its top still stands up to K²ε²R/(2r|ρ|) off the circle: 3.78 ε at |ρ| = 1.2·K·ε.
- *Why it can stay out anyway.* That figure was needed only to correct the false claim that refused runs lie within ε. D3 no longer makes that claim. It says the window refuses and drops nothing, and that a Zero fit's arc is within ε of the asked one, which the pointwise margin does guarantee. A refused run's distance from the circle decides nothing, so it is not worth a clause.
- If any text keeps "within ε of the fillet's circle" for the K window, the clause must come back.

**3. The margin's factor: the builder settles it, in one place, against `least_turn`; D1 is unaffected.**
- D1 names no factor, only "its pose's band reaches to the rounding reach as the least turn's pole's does".
- The form on cos(sweep/2) is the better one: it needs no side test, and on the small-sweep side cos(sweep/2) ≈ 1, so nothing there can refuse by construction. I would ask the builder for that form, read through the one `Tolerance` door, with the lever stated the same way `least_turn` states its `2·arm`.
- D3's angles move with the factor, hence amendment 3.

**Reach and floor.** The numbers in D3 are at today's reach. The pending restatement of the admission floor (32u of the box's diagonal) changes them only through the door, by about a factor of 2, and leaves every sentence above as written.

**Confidence:**
- Signing with these amendments: likely.
- Amendment 2's widening for outside tangencies under a quarter turn: sure. It follows from the window's formula: s < 1 with min(R, |ρ|) = R gives K·ε/s > K·ε.
- Point 2's distinction: sure, as algebra.

## For the orchestrator
- Nothing was run, and `/home/user/cad` was not touched. I re-read `origin/main`'s "Float rounding" for the crossing sentence (it sits about line 662 of `crates/geom-core/README.md`).
- **Amendment 2 changes the class Ev is told.** Fillets sweeping under a quarter turn on outside tangencies now newly refuse within K·ε/s of run, where main built at runs above K·ε. The `[ev]` PR's statement of the class and the unit's `crates/profile/README.md` text should both carry it.
- **Correct round-6 report 1** before anything is copied from it: "the pointwise fit removes the 3.78 ε case" conflates the arc's movement with the run's off-circle distance.
- **PR 9013:** withdraw the `[placement.frame]` sentence, citing D1 and PR 9181, so Ev is asked once.
- **For the builder:** use the cos(sweep/2) form of the half-turn margin. Pin a row at a 6° outside-tangency fillet showing the K·ε/s window, and a row on the small-sweep side showing the half-turn margin stays positive.
