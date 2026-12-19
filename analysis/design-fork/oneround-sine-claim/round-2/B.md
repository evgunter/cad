# Designer B, round 2

I read: A's and C's reports; `ScopeRegion::reach_from` and `decide_levered` → `decide_at_lever` → `settle_at_bounds`; and the `line_pairs` arithmetic, worked below. Nothing was built or run. The arithmetic is checkable by hand.

## 1. The definite arm where a formula divides: licence (hold), not `SomeNonzero`

- **A's strip, against me.** The strip shows two readers of one pose taking different arms only when a number times a lever is itself read as the pose. My final state forbids that: the site decides the pose as a claim first, and reads the divisor only on the claim's definite arm, as a licence that nothing reads as geometry. On the strip, `line_pairs` reads `AllZero`, so the book's rule applies and the licence is never asked. No reader takes "crosses" from `|d|·spread`. So the strip refutes the fused reading (one number serving both arms), and that is the reading today's code holds. It does not refute licences. I hold.
- **C's premise 2, against A.** It holds. A `SomeNonzero` at `p` bounds the divisor at `Kε/|p − c|`, a length set by where the known point happens to be, not by where the quotient is used. On single-number sites (the determinant of three normals) the known point is a proxy made up for the purpose. A's "one decision serves both" is true only where those two lengths coincide (line edges straight out of a corner).
- **What survives both.** The pose, wherever an arm is read as geometry, is a claim (`AllZero`, or `AllNonzero`/`SomeNonzero`). The divisor is a licence, decided only on the claim's definite arm, at the quotient's own budget. A licence's failed arm is "not licensed": it refuses in band or skips the candidate, and its words assert no pose. **A's selection exemption is this licence**, seen from the other side: a result re-decided with none of the sine in it is a quotient whose licence is the only thing the sine proves. A and I differ only on whether the licence is also called `SomeNonzero`. Premise 2 says it should not be.
- **Where I move (toward A):** "the degenerate arm cannot be a fact about one number". True wherever that arm is *acted on as* geometry, and I now say that every typed "parallel", "grazes" or "share a line" refusal is such an act: either it is proved at the swing from above (C: `cap_pair_corner` already does this), or its words go.

## 2. `line_pairs`: claims, plus a rounding licence; not the spread budget (move, partly toward C)

The arithmetic, which settles it without a probe. The crossings `p_i` are stored vertices; nothing recomputes them from `d̂`. Let `d̂` be the true direction turned by `δ`, and let `e_i` be a crossing's offset from the line across it, within the plane. Then `k_i − k_j = s_ij·cos δ + (e_i − e_j)·sin δ`. A gap decided past the band (`> Kε`) keeps its true sign wherever `|e_i − e_j|·tan δ < Kε/2`.
- **`δ` is float rounding of `n_face × n_plane`**: about `u/|d|`. It is not band motion of data, because nothing rebuilds the crossings from `d̂`.
- **`e` is at most `ε/|d|`**: a point within ε of both planes is within `ε/|d|` of their line.
- So the order is sound wherever `2ε·u/|d|² < Kε/2`, i.e. **`|d| > √(4u/K)` (about 1e-8)**. That is a pure-rounding floor. It does not depend on the spread, so `|d|·spread > Kε` is neither the needed condition nor sufficient for it.
- **`SomeNonzero` at a vertex `D` from the line gives `|d| ≥ Kε/D`.** That clears the floor at ε = 1e-9 on a 1 m box (`|d| ≥ 8e-9`, borderline). It fails at ε = 1e-12 on the same box: there the flip threshold is `2uD²/(K²ε) ≈ 3e-6 ≫ Kε`.

**So:** U2a's claims, plus the pole clause's rounding licence on `1/|d|` (the re-posing bullet's reach `R`, through the one `Tolerance` door), not C's spread budget. U2a's mutant "Positive from the spread restored" stays a mutant. The unit owes one row: a face at `|d|` near `Kε/D` at ε = 1e-12 with crossings closer than `3e-6`. Whether admission already guarantees the floor wherever `D ≤ box` I could not settle from `R`'s definition. If it does, the claim suffices and no read remains. (likely on the arithmetic; unsure on admission)

## 3. The spline row: recast, do not hold for Open item 1

- **What the per-sample read guards:** two things, both at the sample.
  - The residual-to-distance licence: a point within ε of both walls is within `ε/sine` of the locus, and that distance is held at `point_arm(κ, extent)` from below, which is a budget.
  - The class, transverse against `TangentIntersection`.
  - `min_sin_theta` is otherwise only reported (only tests read it).
- **What proves transversality over the span:** a bound over the cover, the uniqueness tube's (agree with A). Seven samples prove it at seven points. I did not check whether `tube_separated` and the residual × NURBS tube actually bound the sine from below over the span, nor which analytic lanes run no tube.
- **Against A:** README Open item 1 is about what a dihedral holds each *face* against across a curved edge. The certificate's samples are points on both walls, and their licence is not a dihedral verdict. Holding the row for item 1 parks a budget question behind a question it does not depend on.
- **Recast as two parts:**
  - (a) Each sample's budget is the span's reach from that sample, read from below (C, and the row as PR 7661 wrote it), justified as a budget, not as a claim. Its "which claim" note is answered "none".
  - (b) A check that the Intersection class's whole-span transversality rests on the tube, not the samples. Where a lane has no tube, that is a defect of its own.

## 4. `meeting_lines_hold`'s Zero arm

- **The lever is a cover's far distance from above (C's check: yes).** `ScopeRegion::reach_from` returns `Between { below: the vertices' farthest, above: ExtentBall::of_cover_from(hull of face covers, pivot) }`. `settle_at_bounds` serves a Zero only at the bound from above.
- **It under-proves (hold, narrowed).** A Zero from above proves the swing: the stand-off of B against A varies by at most ε about its value at the axis origin `f(o)`, which is never read. "No meeting line inside" stands where the stand-off is past the band everywhere (`AllNonzero`), or where the planes coincide within ε (`AllZero`). Where `|f(o)|` is within about Kε, the line's place is uncertain by `ε/sine ≥ reach`, and the honest reading is in band. Today it is skipped. The fix is the All door over the region's cover.
- **Newly refused:** a near-duplicate, non-adjacent axis-parallel wall within Kε across the whole scope. Not natural: exactly coplanar distinct records read `AllZero` and still skip.
- **I withdraw** my round-1 "newly passes" claim (a line far outside the region). The wall check reads whole surfaces by design, so whether skipping it there is right is unsure.

## 5. Ratified text

- **Does the lever bullet forbid main's from-below reads? Yes, literally.** "A lever is never shorter than the region its verdict governs" forbids a `Lever` read from below. `corner_arms`, `piece_reach_bounds(..).below()` and `point_arm` are budgets, sound from below.
- **The smallest change is both, as principle and means:**
  - One sentence scoping the bullet, beside its own "Rates are not levers": *"A length that a quotient's displacement is held under is its budget, not a lever, and is read from below."*
  - As the current means, a `Budget<T>` type minted only from a read from below of consumed geometry or `1/κ`, so that a budget cannot reach a swing's door or a claim door, or the reverse (DESIGN `[unrepresentable]`).
  - I lean to the type: today the direction is chosen at each call by `.below()`, which is the thing kept in step by hand.
- **The re-posing clause** (one or two sentences, principle first):
  > *Where the pose's definite arm only lets the formula divide, it is the band's verdict on the divisor and claims nothing about any point: it is held under the length the quotient's result must stay within, its budget, read from below (today `.below()` on a `LeverBounds`; for a pure-rounding divisor, the reach `R`). An arm a site acts on as where geometry stands over an extent is one of the claims over that extent, decided as one before the divisor is read.*
- **Retracted:** I no longer propose qualifying PR 7948's "Where none of the claims…". The clause above settles the vacuous reading from the re-posing side, so Ev's text stays untouched.

## 6. `cap_pair_corner` on a meridian arc

- **A's arithmetic is right.** A pole-to-pole meridian arc of radius `r` reaches `2r` from the pole, read from below at the far vertex. That vertex lies on the axis, which at rest is the caps' common line, so its stand-off from the other cap is 0. The fattest point is at the equator, at `ρ = r`, standing off `sine·r`. Read as a stand-off's lever, the far vertex overstates by 2 and is the wrong known point.
- **Under my answer no outcome moves.** That arm is the corner's budget (`ε/sine` held under the edges' reach, from below), not a stand-off's lever. The typed "parallel" refusal is already proved from above.
- **Under A's answer** outcomes move only for wedge angles between `Kε/2r` and `Kε/r` (under 1e-8 rad at ε = 1e-9, r = 1). Not natural.

**Summary.** Hold: licence ≠ `SomeNonzero` (1); `meeting_lines_hold` under-proves (4); recast the spline row (3). Move: typed pose refusals are claims or lose their words (toward A); budgets get a type (toward C); `line_pairs` keeps a rounding licence, not the spread budget (2, away from both). Withdrawn: "newly passes"; PR 7948 qualifier.
