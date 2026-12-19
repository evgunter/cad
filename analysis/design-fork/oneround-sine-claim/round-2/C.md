# Designer C, round 2 (sine-claim fork)

**What I ran:** one probe, `dprobe.py` in my scratch (Python, f64 against exact rationals), for Q2. It takes 20,000 random pairs of unit normals with `|n₁×n₂| = m·u` and measures how far the f64 `d̂` turns from the exact direction of the stored normals. Worst cases: 0.082 rad at m = 9, 0.036 rad at m = 18, 0.0073 rad at m = 100. Everything else is reading and arithmetic.

**Where I move:**
- **Q2:** `line_pairs` needs no budget read. B is right and my premise 2 does not bite at that site.
- **Q3:** do not dispatch the spline row as written. A is right that a length along the edge is the wrong budget.
- **Q4:** my open check is closed. I hold against B's under-proof claim.

**Where I hold:** Q1 (the definite arm that only divides is a licence, not `SomeNonzero`) and Q5. Q6: A's arithmetic is right, and no outcome moves.

## 1. The definite arm where a formula divides

**I hold: it is a licence.** It is the band's verdict on the divisor, held at the length the quotient is consumed over, and read from below. **A's strip does not reach this position.** It shows two readers taking different arms only where one number serves both as geometry and as a licence. In the final state I recommend, the arm is chosen by the claim alone:
- `AllZero` by the range means the book's rule, and no division happens.
- `SomeNonzero` means pairing along the line.

A licence is read only on an arm the claim has already chosen. It either refuses in band or proceeds, and it never asserts geometry. On the strip the claim reads `AllZero`, so the licence is never consulted and there is no second reader.

**My premise 2 against A still holds in general.** A's `SomeNonzero` at `p` gives `sine > Kε/|p − c|`. That is a licence at the length `|p − c|`, not at the length the quotient is used over. When the known point stands within that length (`|p − c| ≤ L`), the claim implies the licence. Otherwise it does not.

**The final state that survives both arguments:**
- Geometric arms are decided by the claims.
- An arm that divides needs the licence, unless the claim's known point already implies it. That makes A's "one fact decided twice" a case to skip, not a reason to merge two facts measured at two different lengths.

**A's own exemption converges with this.** Every offset site whose output is re-decided with no sine in it is a selection by A's definition:
- `solve_planar_corner`: the concurrence residuals;
- `cap_pair_corner`: both full planes and the circle residual;
- the Newton iterate: the root's residual.

A selection still has to decide its divisor in order to divide, and that decision is the licence. So A and I differ only in the name of the definite arm at sites where nothing geometric is read from it. "Licence" says what it proves; "`SomeNonzero` unless exempt" puts a claim where none is acted on. (likely)

## 2. `line_pairs`

**I move to claims only.** The probe settles B's unrun argument.
- **Keys:** the keys are `line.height(c)` along the f64 `d̂`. If `d̂` is turned by δ from the true line ℓ, a key difference is `Δs·cos δ + (offsets of the two crossings across ℓ)·sin δ`. Crossings of a plane face lie on ℓ to within rounding, so those offsets are far below ε. The order is decided at the band (`split_join_line_order`). So δ can flip only a gap below about `ε·tan δ`, which the band already reads as Zero. A gap just over Kε can at worst fall into the band and escalate. It is never ordered wrongly.
- **How large δ gets:** `SomeNonzero` at a vertex gives `|d| > Kε/dist(v, ℓ) ≥ Kε/(√3·box)`. The admission floor gives `ε ≥ 16·u·box/(K − 1)`, so `|d| > 9u` even at K = 2. There the probe's worst δ is 0.082 rad (cos δ ≥ 0.996).

So the claim is enough. A budget read at the spread would refuse bodies that order correctly. U2a stands as specified, and its mutant "Positive from the spread restored" stays a mutant. My premise 2 is true as a statement about lengths, but this consumer uses `d̂` as a direction, not over the spread. (sure for the arithmetic and the probe)

## 3. The spline lanes' parked row

**I move: recast it, and do not dispatch it as written.**
- **What the per-sample read guards:** the conversion from residual to distance at that sample, and the class gate against `TangentIntersection`. A point within ε of both walls lies within about ε/sine of the true curve, measured across the edge in its normal plane. So the length the conversion is consumed over is a length across the edge, capped by `1/κ`. Neither the span's diameter nor the span's reach from the sample is that length: both run along the edge, and every point of the edge is on both walls (A's argument; my round 1 missed it).
- **What proves transversality over the span:** an every-point claim. It is proved by the uniqueness tube's bound over its box chain (limb 3), not by seven samples. B and A agree on this.

**The recast row:**
- (a) Check whether the class certificate rests on the tube for every point. If it rests on the samples, that is a defect of its own.
- (b) The per-sample budget is a length across the edge, which is README Open item 1's question ("what a dihedral along a curved edge holds each face against"). Hold that half for Open item 1.
- (c) `point_arm`'s `1/κ` cap stays.

Replacing the diameter with the reach from the sample changes one wrong length for another. (likely)

## 4. `meeting_lines_hold`'s Zero arm

**`reach_from` is a cover's far distance, read from above.** `ScopeRegion::reach_from` (`offset_axial.rs`) returns `LeverBounds::Between`:
- `above`: the far distance from the pivot to the hull of the scope's faces' `face_cover`s (`hull_of_covers`, built at the frame's construction);
- `below`: the farthest scope vertex.

`decide_levered` acts on Zero only where both bounds agree, and Zero at `above` implies Zero at `below`. (sure)

**B's under-proof does not hold for what the skip acts on.** The skip acts on "no meeting line inside the reach", not on `AllNonzero`.
- In the cross-section, let `f` be the foot of the axis origin `o` on plane A. Any point `q` of A inside the region has `|q − f| ≤ |q − o| ≤ reach` (Pythagoras), so B's stand-off along A is `s_B(f) + sine·t` with `|t| ≤ reach`.
- Zero gives `sine·reach ≤ ε`. A meeting point inside the region then needs `|s_B(f)| ≤ ε`.
- So **either** the line lies past the region (`|s_B(f)| > ε`: B's case of a stand-off between ε and Kε falls here and is skipped correctly), **or** the planes are within 2ε over the region, one plane to the band.
- Parallel planes never meet, whatever each pose's offset. So the skip is sound in both poses.

This is an every-point claim on the stand-off's variation, read from above. Do not file B's issue. B's point stands only if the skip were read as `AllNonzero`, which no consumer does. (likely: arithmetic, not run on a body)

## 5. Ratified text

**Yes, PR 7948's lever bullet forbids main's from-below reads.**
- With the "a definite sign reads the extent from below" clause cut, "A lever is never shorter than the region its verdict governs" leaves no permission for a read from below. `corner_arms`, `piece_reach_bounds(..).below()`, `ScopeRegion::reach_from`'s `below` and `point_arm` all pass a length shorter than the region as a `Lever`.
- On main the sentence is coherent only because of that clause. After PR 7948 lands it is not.
- **The smallest change is to scope the sentence:** "a lever held as a width over a region is never shorter than that region; the length a quotient is consumed over is read from below". The final state is B's `Licence`/budget type, built with the offset doors' unit, so neither length can reach the other's door. The type has no design content beyond the scoping, so it is not a second question for Ev.
- This text is beside Ev's approved PR 7948 wording, so it waits for Ev.
- I also back B's "Where a verdict acts on claims and none is proved…", which closes the vacuous reading.

**My wording for the clause the re-posing bullet gains:**

> What a pose's definite arm proves is that the formula is posed: it is the band's verdict on the divisor, held against the length the quotient is consumed over (today a bound from below of that length), and it says nothing of where any point stands, so the quotient's result is proved where it is used. An arm acted on as where an extent's points stand (parallel so nothing meets inside, a face in a plane, a graze) is a claim over that extent and is decided as one.

## 6. `cap_pair_corner` on a meridian arc

**A's arithmetic is right.**
- A point of the arc in cap A stands off cap B by `sine·dist(point, common line)`. The common line lies near the axis.
- On a pole-to-pole meridian of radius R, that distance peaks at R (the equator) and is about 0 at the far pole. The arm read from the corner is the chord 2R.
- So a stand-off reading would be overstated by up to 2, and the far vertex, which stands off by about 0, is the wrong known point.

**No outcome moves.**
- **Under the licence reading:** the 2R arm is the length the corner must stay within, which is correct as a budget. Nothing about stand-off is read from it.
- **The typed "parallel" refusal:** it reads the swing from above, which is sound and loose by about 2. That loose read can push a pair into the band rather than to Zero, which changes nothing on a natural body.
- **Under A's claim reading:** the newly refused bodies are lunes with `sine·R ≤ Kε < sine·2R`. At ε = 1e-9 and R = 1 that is a wedge under 1e-8 rad, a sliver nobody models.

So A's figure is a reason not to read stand-off from that arm, not a change of outcome. (sure for the arithmetic)

## Corrections to my round 1

- **(c) is closed:** the read is a cover's far distance, read from above.
- **`line_pairs`:** I drop "plus one retained budget read".
- **The spline row:** I drop "unblocks the parked row as PR 7661 wrote it".
- **Defects (a) and (b)** stand. B also found (a), and A found (b) in the same function.
