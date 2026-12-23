# Designer A — a carrier graze past a face's end

**Recommendation (likely).** The guard's rule is about two faces, so the guard should ask the section only where both faces can be, and should answer a shared rim by how the wall leaves it. Today it asks over the wall's whole knot rectangle and refuses on any tangency found there. Two parts, one rule:

1. **The reach.** The guard reads a spline × implicit pair over a sub-rectangle of the wall's knot rectangle that holds every point not certified outside the partner face's cover (`topo::cover`, the region a face can occupy). The sub-rectangle's cut sides lie certified outside that cover. Nothing is decided outside it. A component that ends on a cut side has a point outside a face and clears as W3 does.
2. **The rim.** Where a side row of the wall is an edge of the partner face (a record, as `spline_known` already reads shared rows) and the wall leaves the face's cover across it at first order, the strip beside the row is outside the face. The reach there is the row alone, which is an edge of both faces.

The reason: the klein refusal is a true tangency of the two carriers, but it sits where no point of the cylinder's face is. The alternatives either resolve hard geometry exactly where the answer cannot matter, or hide the rest of the pair's section.

## Corrections to the premise (measured, branch tip 47b1c9146, ε 1e-6 and 1e-9)

- **The graze is an exact tangent point of the two surfaces, not a rounding artefact.** The loft is planar, so the wall's U-high side lies in the plane y = 0.275 exactly, tangent to the cylinder along its ruling x = 0. Along that side φ = x²/2R ≥ 0, with a double zero where the fitted centreline crosses the axis: v = 0.0068733, z ≈ 3.052. For u < 1, φ changes sign across v ≈ 0.0066–0.0069, so a transversal arc of the section ends at that point. `pair_section` refuses `Pinched{ssi_boundary_crossing}` in 11–14 ms at both ε.
- **The wall is not tangent to the cylinder along the rim.** At u = 0, S_v = (−0.127, 0, 5.873): it leaves the rim 1.24° inside the cylinder, dips to φ = −2.0e-4 m and comes back out at z ≈ 3.04. It is tangent only at the rim point (0, 0.275, 3), the wall's corner (U high, V low). "Within 1.5e-7 m at the crown" is the U-high side between those two tangent points (φ ≤ 1.3e-7 m).
- **Removing the off-face graze does not get the pair through.** I cut the wall to sub-rectangles by knot insertion and ran today's classification:

| window in v | ε 1e-6 | ε 1e-9 |
|---|---|---|
| [0.02, 0.5] | apart, 0.5 ms | apart, 0.4 ms |
| [0.012, 0.98] | reaches sides (far end, z ≈ 0.6) | same |
| [0.003, 0.012] (holds the tangent point) | graze | graze |
| [1e-4, 0.003] | `ssi_boundary_strip` on U high | reaches sides |
| [0, 0.003] | cell budget, 5 s | cell budget, 6 s |
| [0, 1e-6] | `CoincidentSurfaces` | cell budget, 12 s |

  So every window holding the rim refuses. The question as asked covers half the pair; part 2 above is the other half.
- **The boolean did not reach the guard for me.** `subtract(bulb, top)` at ε 1e-6 returned `GermFrameUnsupported{6v1 Cone, 3v3 Nurbs}` after 68 s. The guard is raised after the join's refusals, so the pair-level refusal is what I reproduced. "16 pairs" and wall 3 are not checked.

**What the issue is evidence of.** A tangency is a local fact, and the classification turns it into a refusal of the whole pair. The guard already has the missing concept elsewhere: the analytic arms read "only inside the pair's reach" (`Reach`, module docs), and the touch arm clears a point touch outside a face. The spline arm has no such notion.

## Ratified text I would change

- **C3** (`crates/geom-brep/README.md`): "No face's trim sizes a domain." Provenance: PR 6121, written from the designer pair's report ("A face's trim must never size a domain"), approved by Ev, whose own words in the thread were "i like that this is simple" and a question about balls versus rectangles. The report's supporting claim was "on a rectangle, a region could at most cull work and would change no verdict (sure)". The klein pair falsifies that. `git log -S` returns only graft commits in this shallow checkout, so I read the thread instead.
  Proposed: "No face's trim sizes the domain of a section value held per surface pair. A reader whose rule is about two faces asks over the pair's reach: a part of that domain that holds every point both faces can occupy."
- **C5**: "...decides its tangency and coincidence once, in its classification, on the composite φ = f∘S over the NURBS face's knot rectangle, before any march, and every reader reads that verdict". Same PR and provenance.
  Proposed: "...once per domain it is asked over, in its classification, on the composite φ = f∘S, before any march, and every reader of that domain reads that verdict. The domain is the knot rectangle for a reader of the whole section (the join, the section table); for the interior-loop guard it is the pair's reach in that rectangle, currently a sub-rectangle whose cut sides lie outside a face's cover."
- **C3's "refuses a graze by name"** and **[one-way.readings]** stand. A cull by a cover is the clause's own example of a stage, and reading "an edge that already is the section" is exempt there.
- Two descriptions disagree and should be reconciled in the PR: the 6121 thread says PR 6127 retires `section_cert::Reach` as "a face-pair extent inside a reading keyed by surface pair", yet `Reach` is in the tree and its module docs lean on it. My answer sides with the tree.

## Worked example 1: klein 4v1 / 3v3

The cylinder face's cover is z ∈ [2.58, 3]. The wall's side V low is the rim, an edge of both faces. Along it z_v ≈ 5.87 m per unit v, one-signed over a strip, so every wall point with v > 0 in the strip has z greater than its row point's z, which is the face's top. The strip's far side is certified above the cover; the rest of the wall is outside by its box (z up to ~5, and the far end at z ≈ 0.6 < 2.58). The reach is the rim row. The guard reads one component, the row, which reaches a side that bounds the wall (W1′) and is evidenced by the rim's edge contact. The tangent point at z = 3.052, the near-tangent stretch of U high, and the corner tangency at (0, 0.275, 3) are never asked: the first two are outside the face, and the third is on the row. Verdict: cleared. Truth: the faces share the rim arc and nothing else.

## Worked example 2: a real small loop beside a shared tangent rim

Fixture (built and measured): a 3 × 5 rational patch whose V-low row is the cylinder's rim quarter-circle, whose second row sits on the cylinder (so it is tangent along the rim), and whose interior dips 2 mm inside except for one raised control point. φ > 0 on 2170 of 10201 samples, a closed loop within 7.2 mm of the rim.

- **Folded down** (z ∈ [2.9928, 3], inside the face's range): a real loop inside both faces. No cell is outside the cover, and z_v < 0, so there is no departure. The window is the whole rectangle and the reading is today's: refused (cell budget after 4.7 s, R-reach). Never cleared.
- **Going up** (z ∈ [3, 3.0072]): the same loop, outside the face. z_v > 0 on the whole rectangle, so the reach is the row: cleared, correctly.
- **Up, then hooked back below z = 3** (not built): the departure is certified only while z_v is one-signed, so the strip stops before the hook. The cells below z = 3 are in the window and are read.

## Why it is sound, including beside the rim

Only three things clear anything. (a) A cell certified outside a face's cover: covers contain their faces. (b) The strip beside a shared row: for the cover's trim constraint g that the rim attains (a rim's axial bound, currently), g(S(u,v)) − g(S(u,0)) is the integral of a certified positive derivative, and the row is the face's edge by record. That is exact at any distance from the rim, with a first-order margin, and compares no small length to ε. It is the same fact C4's `Junction` already states for analytic rims ("owes no second-order margin"). (c) Whatever today's stages certify on the window. A loop inside both faces lies inside both covers, hence in the window's interior. The window is a rectangle, so the sweep's argument (a closed loop encloses a critical point) still holds, and the loop is read as it is today. That is why the window is a sub-rectangle and not a union of cells: around a hole that argument fails.

## Other pairs whose answer changes

- Refused to cleared or read: any spline wall against a plane, cylinder, sphere or torus face whose only refusal (graze, side tangency, in-band escalation, coincidence, cell budget) arises outside the partner face's cover or on a rim the wall leaves at first order. A tube lofted on from a cylinder's end is the common case.
- Nothing whose contact is inside both covers changes.
- A wall that leaves a shared rim tangent to the rim's plane (a flange) gets no strip and still refuses.
- The same principle would clear analytic tangencies off both faces (a torus tangent along a parallel beyond a face's end, R-tan today) and applies to two spline walls. I would state the principle for all and land spline × implicit first.

## Alternatives, and why each loses

- **Localised verdicts**: one classification over the whole rectangle, each refusal carrying its place, the guard clearing places outside a face. It keeps C5 verbatim. It loses because the classification must then resolve and enclose every degenerate place, here two tangent points and a 5 cm near-tangent stretch, where the answer cannot matter; holes break the loop-free stage; and it does nothing for the rim.
- **Decide a tangent point on a side as interior ones are** (touch or node, by its Hessian). This is the well-posed form of the graze and is worth building for a tangent point that lies on both faces. As the answer here it loses: the table shows the pair then refuses on the strip, then on the rim.
- **Exempt the pair as a glued junction.** It says nothing of the rest of the pair's section; the no-crossings exemption already demands the tangent parallel be the whole section for that reason.
- **Let the operation's region cut the rectangle.** The operands' boxes overlap across the rim, so it would not exclude z = 3.05 (inferred).
- **Fix the scene** so the loft is exact at the rim. The part is valid either way.
- **Keep refusing.**

## What would prove me wrong

- A face whose cover does not contain it.
- A stage of the classification that is unsound on a sub-rectangle. Side rows are net rows only on the whole rectangle; my prototype used f64 knot insertion, which moves the surface by rounding. The real means should be certified sub-rectangle nets.
- A reason the guard and the join must share one classification that I have not seen. They can differ in band; the join's refusal is raised first, so I see no wrong body from it.
- A departure certified from a row that is not in fact the partner's edge.

## Confidence

- **Measured**: every premise correction; the window table; both fixture runs.
- **Read**: the guard, the boundary pass, the classification order, `spline_known`, C3, C5, [one-way.readings], C4's `Junction`, the PR 6121 thread.
- **Inferred**: that the tangent point is a crossing of two arcs continuing into the neighbouring wall, and that a sliver arc hugs U high between the two tangent points (from the equal-radius geometry, not sampled); that parts 1 and 2 together clear 4v1 / 3v3 (the departure stage is not prototyped); the operation-region claim.
- Recommendation: likely. Soundness of the cull: sure. The rim stage: likely.

## Off the question

- The boundary pass's graze message says "the plane grazes" for a cylinder partner.
- A window holding a rim-coincident side burns the 200000-cell budget for 5–12 s and then refuses as intractable, not as a tangency. Belongs under `work/sectarms`.
- The klein wall departs from the neck's cylinder by ±0.2 mm and 1.24° at the rim, while the scene's docs call the two "literally the same cylinder". Belongs with the demo.

Nothing is pushed or filed. The probes are `demos/tour/examples/graze.rs` and `graze2.rs` in a scratch worktree in my container. Available for further rounds.
