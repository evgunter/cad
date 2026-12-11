## For Ev

**Recommendation (likely): promise the tangent joint's place only to the stretch where the fillet and the leg agree within ε.** Fit and reach read the fillet's centre, ρ refuses only within its band, and there is no band on ρ at the rounding reach. This is state 3. All three reports now recommend it, but it turns on one sentence that is yours to rule on (section 3).

Terms:
- **ρ** = R ∓ r is a circular leg's offset radius.
- **P** is the fillet centre and **O** the leg's centre.
- The **joint** is the stored tangent point: O pushed out to the carrier along the line through P.
- The **slide** Δ is how far the joint moves along the leg between two computing frames. Measured: about 1.4e-15·scale·R/|ρ|.
- The **contact stretch** W = √(8rRε/|ρ|) is the length over which fillet and leg lie within ε of each other.
- The **rounding reach** is `Tolerance::rounding_reach`, charged at the whole 1e3 m session box.

**1. What moved me, and what of my round-3 argument stands.**
- **The rule's own words cover what is decided, not what is stored.** "Float rounding" sends a pose to the rounding reach "where what is decided is singular at that pose and no re-posing removes it". Every decision that read the joint (fit, reach) can be re-posed onto the centre. I had stretched the rule to a stored place. The same section already states a stored form's limit without banding it: "fixes a point of its arc only to the rounding of the centre's distance and directions".
- **The band costs far more than the exposure it removes.**
- The slide passes ε = 1e-9 only when |ρ| < about 1.4e-6·scale·R. The band refuses |ρ| < 2e-4·R: roughly 140 times more in a unit scene.
- At ε = 1e-12 the slide passes ε for |ρ| < about 1.4e-3·scale·R, while the band refuses 0.2·R.
- A 10 mm arc in a 0.1 m part never has a joint off by ε at any buildable ρ, yet the band refuses its fillets within 2 µm of the arc's radius.
- The band cannot be aimed at the exposure: it reads the box by ruling, and a guard reading the scene's scale is a different and unratified rule.
- **My loft argument was overstated.**
- Sections pair segment by segment, by index (`skin::check_shapes`). A joint sliding along its own circle moves the wall mostly within itself.
- The wall moves off itself only by a fraction of Δ, where neighbouring sections twist.
- That is still a first-order difference between frames in the narrow window above, but it is not the general shape error I claimed.
- **What stands of my round-3 argument.**
- Under state 3, readers that use the vertex as a place see Δ in that window: a STEP vertex, a dimension to the joint, a seam edge, a lofted wall ruled from it, a boolean of a body against a twin built at other coordinates.
- Up to about 1e-7·scale·R at the edge of ρ's band, which is 100ε for a 1 m arc in a 1 m scene.
- "One promise for every vertex" is a real simplicity that state 3 gives up, and it needs a sentence to do so.
- I now weigh that below what the band refuses.

**2. What the kernel promises today: unsaid.**
- `[placement.frame]` says "the body up to that rigid map … the same in any frame".
- `[intrinsic.absolute]` says "within ε of what it describes".
- Neither says whether a vertex inside a tangent joint describes the exact contact point or a point of the contact. `[topology.census]` already treats the neighbourhood two cells share as "not a coincidence" whose extent nobody reads. That is the nearest ratified stance, and it leans toward state 3.

**3. The decision as I would put it to you.** Each way is one sentence in DESIGN `[placement.frame]`, after "the body up to that rigid map":

- **State 3 (recommended).** "A vertex where two of the body's curves meet tangentially is the same to ε across those curves, and along them to the stretch over which they agree within ε; no verdict reads its place along that stretch."
- **Makes true:**
  - Every fillet with ρ decided nonzero builds.
  - Every decision is well conditioned, and no verdict outside the sliver band differs between frames.
  - The loop agrees between frames to ulps.
- **What refuses:**
  - ρ within its band: about |R − r| ≤ Kε, escalating between ε and Kε.
  - Nested fillets (|ρ| < R) whose run past the joint is below Kε·R/|ρ|. These escalate, or land on the anchor when below ε·R/|ρ|, where today a run above Kε builds. This is the fit window widening by R/|ρ|: tenfold at r = 0.9·R, a thousandfold at r = 0.999·R. Every run it drops lies within ε of the fillet's own circle.
- **Newly builds:** small ρ on the outgoing leg. Today 143 of 150 refuse at ρ = 1e-5; under state 3 all build down to 1e-6.
- **What differs between frames** (unit scene, ε = 1e-9, measured):

| ρ | joint differs by at most |
|---|---|
| 1e-4 | 7.7e-12 |
| 1e-6 | 1.7e-9 |
| 1e-7 | 1.2e-8 |

  Loop, centre and the other joint agree to within 5e-15. For comparison, today's outgoing joint moves 2.7e-8 at ρ = 1e-4.
- **Text it changes:** the sentence above; `crates/profile/README.md` states the joint's promise and the nested fit window.

- **State 2.** "Every vertex, a tangent joint included, is the same to within the band in any frame."
- **Makes true:**
  - One promise for every vertex.
  - Every downstream reader of the vertex is frame-stable: joints within (K−1)·ε in a box-sized scene, about 0.02·ε in a unit scene.
  - Fit stays in metres along the leg, as today.
- **What refuses:** |R − r| < 2e-4·R at ε = 1e-9, 0.02·R at 1e-11, 0.2·R at 1e-12. These are fillets whose loop is right to ulps, at any part size.
- **Text it changes:** "Float rounding" would extend the rounding reach from what is decided to what is stored.

- **Both are reversible.** State 3 → 2 adds one decision; 2 → 3 removes it and re-poses fit.

**Facts the reports still state differently:**
- **Does a following fillet on the same leg inherit the slide?** One report says yes: the next verb reads the stored joint as the leg's end. Another says no: the arc door's incoming side is the authored `incoming.anchor`. I confirmed the arc door passes `incoming.anchor` into `arc_fillet_trims`. I did not trace what that anchor holds after a previous fillet, so this is unsettled.
- **How a loft's wall moves.** First order in Δ, but only through the twist between sections; tangential otherwise. This is now agreed in substance, but no report has measured it.
- **Reach's spelling.** Today's sign on the setback, or P's side of the line through O and the corner. The signs agree. I would spell it at the centre so nothing reads the joint.
- **The flattening read.** A fillet arc whose sagitta is near ε, with |ρ| within a decade of its band at ε = 1e-12, could flip between frames under state 3. Unmeasured.

**Confidence.** State 3 recommended: likely. The price of state 2: sure. The window where state 3 exposes more than ε: likely, scaled from the unit-scene measurement.

## For the orchestrator

- **Nothing run this round.** The measurements are from the third report's probe on `origin/main` 4b3825279ae9. If one measurement is wanted, it should settle the inheritance question: in a chain with two fillets on one arc leg, does the second fillet's `incoming.anchor` hold the authored point or the first fillet's stored joint? A static read of `path.rs`'s pending-arc state would settle it without a build.
- **Unmeasured and worth filing as checks for the implementer:**
- The flattening read at ε = 1e-12.
- The `Interval` lane: the joint's enclosure there is R/|ρ| wider.
- The re-posed fit, which no report has prototyped.
- **Provenance.** `[placement.frame]`'s sentence traces to `de87a9fd39` ("FORK-S3P final", 2026-10-08). The `[ev]` PR should confirm Ev's own words there before proposing the sentence.
- **Still to file:** the second lever (offset carriers crossing near tangency, centre error about u·ρ·ρ/half-chord), beside `work/profile/a-line-arc-near-tangent-crossing-resolves-coarser-than-eps.md`.
- No worktree, target directory or files this round; `/home/user/cad` untouched.
