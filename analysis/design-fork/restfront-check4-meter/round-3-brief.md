# check 4 meter — round 3: two points

The meter is agreed by all three. Round 2 split on two points.

## Point 1. The wide opposite-side pair (plane at sin 1e-4 against a cylinder r = 1e-3 that curls away, both faces wide; the stored edge on the crossing ruling u = 0; the surfaces' normals parallel at u = −s, where the plane stands 5e-12 off the cylinder)

- **C: a valid tangent seam; refusing it at every description is wrong.** Moving the plane 5e-12 makes it tangent at u = −s, 1e-7 from the stored ruling; across that the surfaces are within 5e-12; "a tangency's position is only fixed to about √(2ε/|κ_rel|) ≈ 1.4e-6", so a TangentIntersection on the stored ruling describes the seam. TangentParallel's θ/κ is a position along a direction in which the geometry has not moved by ε; the displacement held should be the parting sin²θ/(2|κ_rel|) = 5e-12, so the parallelism check becomes the meter (passes where m reads Zero) and Intersection's transversality the meter's definite side: one reading, three readers.
- **A: refusing at the stored ruling is right.** TangentParallel's 1e-7 is a lateral residual of the carrier against its description ([tolerance.residuals]: a derived cache within ε of its description); if it held the parting, an intrinsic TangentIntersection would fix its locus only to √(2ε/κ) and prefer-intrinsic would mean less than it says. An ε-equal body exists that certifies (the same surfaces trimmed at u = −s), and constructing a tangency is the op's (README). Names C's position as the coherent alternative, leans against.
- **B: refusing is right, and C's √(2ε/κ) premise is wrong for wide faces.** Where the surfaces are tangent is fixed by their normals, not their offset: with both faces of width W a move inside the band tilts the plane by at most ε/W, so the tangent ruling is pinned at u = −1e-7 to about 1e-12; the stored edge is a definite 1e-7 (past K·ε) from the only tangency any ε-near body has, and moving the edge onto u = −s moves both faces' boundaries by 1e-7, also past the band. No body within ε of this one has a valid edge there.

## Point 2. HONEONE's row (`work/honeone/a-declared-tangencys-parallelism-check-is-levered-at-a-curvature-arm-the-reach-never-caps.md`)

- A: a different question (what the check means where the face stops short of the parallel curve, R < θ/κ); keep separate.
- B: same principle, fold it into the same PR as one sentence: parallelism residual = min(sin θ·R, sin θ/|κ_rel|), R the narrower run read from above (nothing tells the faces apart, or the edge lies within the band of the tangency). The wide pair still refuses; HONEONE's profile/sweep case passes (sin θ·R ≈ 7.5e-10). Can follow separately if Ev prefers.
- C: same question; the parallelism check becomes the meter m (cap-at-R alone is not enough).

Answer in ≤40 lines: on point 1, does B's pinning argument (tangency located by normals; ε/W tilt) answer C's √(2ε/κ) claim, or is C right (where does √(2ε/κ) come from, and which move realises it for wide faces)? On point 2, which form, and same PR or separate? Change position only on an argument you can state. Same rules.
