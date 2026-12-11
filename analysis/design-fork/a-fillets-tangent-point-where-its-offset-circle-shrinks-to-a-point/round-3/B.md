## For Ev

**Recommendation (likely): the joint's place along its leg is held, as any vertex's is. ρ refuses at the rounding reach, and fit and reach keep reading the stored joint as they do today.** This is position 2. I held it in round 1 and left it in round 2; I now return to it, and agree with the third report's round-2 state.

All three reports still agree on the rest:
- The centre is placed by `geom_core::Circles`.
- The fitted lever law, its tripwire and `FilletOffsetLeverTooShort` go.
- ρ is classified once on every circular leg.

Terms:
- **ρ** = R − σ·τ·r is a circular leg's signed offset radius.
- **P** is the fillet centre. It sits |ρ| from the leg's centre O.
- The **joint** is the stored tangent point, O + R·(P − O)/|P − O|.
- The **slide** is how far one rounding of P moves the joint along the leg: about 10·u·scale·R/|ρ|.
- The **rounding reach** is `Tolerance::rounding_reach`: the longest lever whose rounding still fits the headroom (K−1)·ε.
- The **sliver band** is the margins between ε and Kε, where the kernel refuses rather than decides.

**1. What moved me.** My round-2 argument was that the slide lies deep inside the stretch where the fillet circle and the leg's carrier agree within ε. That stretch is √(8rRε/|ρ|) long (about 0.9 m at ε = 1e-9, ρ = 1e-8), so no reading could see the slide. The argument is true of the loop as a point set. It is answered for readers that use the joint as a place:
- **Loft and skin.** They pair sections segment by segment, by index over the authored loop (`sweep/src/loft.rs`, "Correspondence"). The skin between two sections is fixed by where each segment ends. A joint slid by s moves which part of the fillet arc meets which part of its partner. So the lofted surface moves at first order in s, not s²·|ρ|/(2rR). That is a shape error downstream, not a label. (likely: I read the pairing doc, not the skinning code.)
- **A body against its moved copy.** With the joints a slide apart, there is a strip as wide as the slide where one body's fillet face lies over the other's leg face. These are two different carriers within ulps of each other, so the comparison falls in the sliver band. With the joints within the headroom, the cells line up. The strip is created by the slide, not by the shape.
- **Fit.** The third report's scan at ε = 1e-9 found that one ulp of r flips the fit verdict at 11 to 62 of 241 leg-end positions once R/|ρ| passes about 3.5e6. Its two-frame measurement, with the centre placed well, puts the joint 12ε apart at ρ = 1e-7 while the loops agree to 1.6e-15. Re-posing fit to read the centre fixes the door's own verdict. It does not fix the readers above, which take the vertex as stored.
- **The window.** Reading fit at the centre measures the undecided window in metres of the centre. Along the leg that window is R/|ρ| times wider for every nested fillet: ten times wider at r = 0.9·R. That is honest about the shape, but it widens what a dimension to the joint or a following verb sees.

**The other side's cost, answered in part.** The second report says position 2 charges for a slide that costs no shape. Loft says otherwise. The price is still real: fillets whose loop is right to ulps refuse. The admission rule reads the whole box rather than the scene, so a 1 cm part pays what a 1 km one does. That harshness lives in the reach, in one place, and is a separate question you could take up there.

**2. What the kernel promises of a tangent joint's place, and by which text.**
- **The promise:** the same as any vertex. It lies within ε of where it should be, and it is the same in any computing frame outside the sliver band.
- **Where it is written:**
- DESIGN `[placement.frame]`: "the body up to that rigid map, its names and every verdict outside the sliver band are the same in any frame". It entered at the fork that made profiles frameless, FORK-S3P, so it is likely your ruling.
- `[intrinsic.epsilon]`: "every point lies within distance ε of where it should".
- `[intrinsic.contingent]`: frame and rounding decide nothing.
- **How it is kept:** the geom-core README, "Float rounding". Where a quotient singular at a pose is consumed and no re-posing removes it, the pose's band reaches as far as the lever passes the rounding reach. Here the consumers include loft and skin, which no re-posing inside the fillet door reaches.
- **Where the texts leave a gap:** whether "the body" and "every point" cover a vertex's place along a smooth joint, or only the set of points the body occupies. These two sentences would settle it:
- For position 2, in `[placement.frame]`: "A cell's place is part of the body: a vertex, including one inside a smooth joint, is within ε of where it should be and the same in any frame."
- For position 3, the opposite: "A vertex inside a smooth joint is held only as a point of the body; its place along the joint may differ between frames."

**What each reader of the joint is owed under position 2.** Each gets a joint within the headroom (K−1)·ε of its exact place: about 0.02·ε in a unit scene at the band's edge, and at most (K−1)·ε in a box-sized one.

| Reader | What it gets under position 2 |
|---|---|
| `fillet_leg_fit`, `fillet_leg_reach` (through `Leg::setback`) | Verdicts outside the band are the same in every frame. A Positive fit means a run above Kε, so the leg piece is longer than ε and never reverses. |
| `end_side_at`, `run_in_end`, `retrim_first`, `bound_run_out`, the next verb's `leg.len` | Unchanged. A Zero fit lands on the anchor as today. |
| `centre_split`, `seg::joint_tangency`, `build_seg`, `Profile::validate` | Unaffected at any ρ: tangency comes from P, O and the joint being collinear. |
| `nearest_joint` | A selection between candidates; changes only at true ties. |
| Refusal payloads | Tell setbacks correct to within the headroom. |
| Sweep edges, loft and skin pairing, cell comparison, `step-export`, dimensions to a `ProfileVertexRef` | The joint's place is frame-stable to within the headroom. |

**3. The whole final state.**
- **The centre** is placed by `Circles` (on line × arc, the product form of the decided margin). The fitted law, its tripwire and `FilletOffsetLeverTooShort` go.
- **ρ** is decided once per circular leg, both legs, on arc × arc and line × arc alike:
- Negative: refuses as the enclosing class, as today.
- Otherwise the margin is `reach·|ρ| − box·R`, read through the one `Tolerance` door, the way `least_turn` decides its conditioning. Not Positive refuses, with one story: the fillet's circle is too nearly the leg's own to place its tangent point. The recourse is valued and monotone: move r at least R·box/reach away from R.
- A ρ within the band of zero falls inside this, so there is one story for both.
- The refusal joins the envelope rather than aborting the resolve, because the twin corner may build.
- **Fit and reach** read the stored joint, as today.
- **What newly refuses.** |R − r| below 1.97e-4·R at ε = 1e-9, 0.2·R at 1e-12, and about 2e-7·R at 1e-6.
- On the outgoing arc leg this is close to today: about 1.3e-4·R at 1e-9 on the pinned witness. The witness still builds at 1e-9 and refuses at 1e-12.
- It newly applies to the incoming leg and to line × arc, where today a small ρ builds unchecked.
- **What newly differs between frames.** Nothing outside the sliver band. Joints agree to within the headroom; everything else agrees to a few ulps.
- Today, on the outgoing leg, joints can differ by 27ε (third report's measurement at ρ = 1e-4).
- Today, on the incoming leg, a small ρ is ungated and joints differ by the full slide.

**4. The split with the second report, for you to rule on.**
- **Position 2** (above). It makes true: every vertex, a tangent joint included, is frame-stable and within ε, so the DESIGN text above stands without an exception, and loft and skin get a stable correspondence. It costs: nested fillets refuse within 2e-4·R of the arc's radius at ε = 1e-9, and within 0.2·R at 1e-12, even where the loop would be right to ulps.
- **Position 3** (the second report). Fit reads the centre, and everything with |ρ| beyond the band builds. It makes true: every fillet whose loop is right builds, and no decision in the fillet door flips on a rounding. It costs:
- A written exception in `[placement.frame]` for vertices inside smooth joints.
- Joints that differ between frames by up to about 3u·scale·R/|ρ| (12ε at ρ = 1e-7, measured).
- Lofts through such a section that differ between frames at first order.
- A fit window R/|ρ| times wider along the leg for every nested fillet.
- A flattening-read decade the second report itself names as unmeasured.
- **Reversibility.** Either can be undone. Position 3 → 2 adds one decision. Position 2 → 3 deletes it and re-poses fit.
- **If the reach's box charge is what you object to**, that is a question about the reach, and it would ease `least_turn` too.

**Confidence.**
- Position 2 recommended: likely.
- Loft moves at first order in the slide: likely.
- The refusal numbers: sure. They are read off the reach's definition at K = 10 and a 1e3 m box.

## For the orchestrator

- **Nothing run this round.** The two-frame figures and the one-ulp scan are the third report's, run on `origin/main` 4b3825279ae9. I checked the loft pairing at `sweep/src/loft.rs` ("Correspondence — the vertex order you wrote") but did not read the skinning code. If one number is wanted, take it there: loft a nested-fillet section against a partner in two frames at ρ = 1e-7, ε = 1e-9, and measure the skin's pointwise difference.
- **Where the reports now stand.** The third report and this one agree on position 2. The second report holds position 3. The second report's flattening residual is moot under position 2, since the slide stays within the headroom.
- **Provenance.** The `[placement.frame]` sentence is from `de87a9fd39`, "FORK-S3P final" (2026-10-08). I did not open its PR to confirm Ev's own words.
- **To file regardless of the ruling.** The centre's second lever: offset circles crossing near tangency, with centre error about u·ρ·ρ/half-chord. All three reports leave it untouched.
- No worktree, target directory or scratch files this round. Nothing in `/home/user/cad` was touched.
