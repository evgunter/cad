## For Ev

**Recommendation (likely).** Read the plane's stand-off from the apex, `δ = (apex − q)·n`, **exactly**: evaluate the dot product of the stored `f64`s with no rounding error (each product split by `fma`, the terms summed exactly), then round the result once. Put this in one `geom_core` door that every scalar lane evaluates. `δ` is then a plain value with no bound beside it. The `Rounded` gap, the `rounding` closure, `e_δ`, `e_c` and `pair_bound`'s "undecided sign" arm all go away. The far-stated grazing plane gets **the tangent generator**, exactly as it does when stated at the apex: the stored plane contains the apex exactly (`(900, 900, 0)·(h, −h, 0) = 0` in the reals), so the current escalation is a false refusal produced by the kernel's own arithmetic.

**Premise correction (sure).** The brief calls the gap "well conditioned (no division)" and blames the divisor `M`. It is the other way round.
- `M = sin α·|a×n| + cos α·|a·n|` is a sum of non-negative terms. Its relative error is a few units of roundoff (`u = 2⁻⁵³`), however small `M` is (the aperture guard decides `sin α > 0` at the extent).
- The dot product `Σ (apexᵢ − qᵢ)·nᵢ` cancels. Its relative condition number is `Σ|termᵢ| / |δ|`, which is unbounded exactly where the gap is decided (near zero). It is a formula that loses digits where its result is decided, and the ratified text already says such a formula is re-posed, not charged.
- So dividing an exact `δ` by `M` is well conditioned. The start `|δ|/M` comes out correct to a few `u` relative, and comparing it with the band is sound, on a needle cone too.
- The "amplifier is a property of the carrier, not a pose" framing is true but beside the point. Nothing needs to decide `M` away once the dividend is right.

**What it makes true.**
- The verdict depends only on the real plane the stored numbers state, never on where in its plane its origin was stated. Re-stating the origin at another point exactly on the plane gives the same verdict.
- Where a re-statement is not exactly on the plane (an origin computed in `f64`, or a body moved by a rigid motion), the result is a different real plane. Its stand-off from the apex is then a real fact about the stored shape, and the kernel serves accordingly:
  - an apex outcome where `|δ|/M` is inside the band;
  - the conic where it is definitely past the band;
  - an escalation in the band's grey zone.
- That satisfies the kernel's contract: stored = real shape, and a decision that cannot be made soundly is refused.

**What changes in the code (final state).**
- One door: the stand-off `(p − q)·n` read exactly.
  - At `f64`: computed without error, then rounded once.
  - At `Interval`: the enclosure of that exact value, thin when the inputs are points.
  - At `Sym`: already exact.
  - It belongs on the plane's own reading (`SectionPlane`, beside `site`), so no plane×carrier arm writes `(p − q)·n` by hand. About nine places do today:
    - `intersect.rs` (plane×cone, plane×line, plane×sphere, plane×torus);
    - `conic_arc.rs`;
    - `extent.rs` `ruled_pivot_lever`;
    - `carrier_distance.rs`;
    - `plane_torus.rs`.
  - "A point's stand-off from a plane" is one question, so it gets one reading ([one-way.readings]). Sweeping all nine is uniform; plane×cone is the one place it changes a verdict today (likely).
- `plane_cone_section` reads the exact `δ` once and uses it for:
  - `pn_apex_on_plane`;
  - the `decide_across` swing;
  - the three reach margins `|δ|/|D|`, `|δ|/M` and `pair_bound`;
  - step 3's `t = −δ/c`;
  - step 4's semi-axes.
- `apex_start(size, sine)` takes `|δ|`.
- `pair_bound` takes `gap: T` and reads the sign of `δ` exactly.
  - Read `c`'s sign the same way: the sign of `stored_axis·n` through the door. Otherwise a `|c|` of a few `u` can pick the wrong nappe; that costs nothing in ordinary poses, but in the extreme corner (aperture at its band edge, kilometre extent) it can matter. (likely)
- Under the rest of the principle, `c`'s magnitude, `D` and `M` are read as exact.
- `Rounded` leaves this arm entirely.
- The pinned test is inverted.
  - New statement: *a far-stated grazing plane is served as if stated at the apex*, at both `f64` and `Interval`.
  - Add a row whose far statement's real stand-off (computed exactly in the test) puts the start past the band. That row is not served, at both lanes.
- The `pn_apex_reach` afar rows still read `ApexPoint`, but now through the apex lane rather than the size-mint `Zero` arms. Those arms remain for underflow only, and their comments ("the gate passes it on where its origin's rounding…") are re-worded.

**Alternatives weighed (each as landed).**
- **(B) Drop the charge only; read the plain `δ̂` as exact.** This keeps to the principle's wording but leaves an ill-conditioned formula in production.
  - In general `δ̂` is off by about `u·|apex − q|`, up to 3.5 bands in the pinned pose, so the verdict moves with where the origin was stated: served, grey-zone escalation or conic, on noise.
  - The `Interval` twin would escalate where `f64` serves.
  - (In the pinned pose `δ̂` happens to be exactly 0, so B also serves the generator. That outcome is luck, not design.) Rejected (sure).
- **(C) Treat `1/M` as a lever under the README's "rounding reach" clause and widen the aperture band.** That clause is for poles that no re-posing removes; this one is removed. It would refuse every needle cone near the box edge, wherever its planes are. Rejected (sure).
- **(D) Re-mint the plane at the apex's foot.** Computing the foot needs the same `δ`, and the result replaces what the user stated with a rounded copy, which the README rules out for conics in so many words. Rejected (sure).
- A is easy to reverse: one door, and the arm's own arithmetic becomes simpler.

**Ratified text (optional; lean yes; waits for you).**
- The principle needs no change: "a formula that loses digits where its result is decided … is re-posed" already covers this.
- I would add one sentence to the README's "Re-posing, never charging" bullet, so the next site does not reopen it: *"A sum that cancels where it is decided (a point's stand-off from a stated plane) is evaluated exactly at one `geom_core` door and rounded once; nothing holds its rounding."*
- The README already lists error-free transformations as legitimate production code.

**The neighbour, `Reach::turn_lever` (likely: set aside).** Its divisor `|m|` vanishes at a *pose* the plane×cylinder row can decide (the normal onto the axis), and the quotient is already capped by `off_axis`. It is owed that pose's re-posing (or reading the cap alone), not this door. It is a separate item.

**Confidence.**
- Recommendation: likely.
- The premise correction (cancellation, not `M`): sure.
- Exact `δ` makes the far grazing plane serve the generator: sure.
- `Interval` gets a thin enclosure from the door: likely.
- Reading `c`'s sign through the door is needed: likely.

## For the orchestrator

- **Errors in the brief.**
  - "The dot product is well conditioned in the usual sense (no division)" is wrong: it cancels, and its relative condition number is unbounded at `δ = 0`. That is what makes the re-posing exist; the census could not find one because it looked for a pose.
  - The pinned verdict should move; it is not a behaviour to preserve.
- **Assumptions I made.**
  - A plane's stored `(origin, normal)` is the real plane, and `Frame::axis()` is unit only to rounding. A non-unit `n` scales `δ` by `1 + O(u)`, which is harmless.
  - I did not read `geom::Frame::new` to confirm whether it re-normalizes the normal. The pinned case is symmetric either way, so its exact `δ` is 0.
- **Not run.** Nothing was compiled or run; the numbers are by hand. My Interval-width estimate for the far case (naive `Interval` dot ≈ ±2e-13, start ≈ 1e-9) is rough, but the conclusion does not depend on it.
- **Existing exact-arithmetic code is test-side or oracle-only:** `carrier_net.rs` test `exact_framed`/`grow`, `conic_oracle/exact.rs` `Dd`, and `spline_incidence/rows.rs`. There is no production primitive on `Real`, so the door is new. It needs an impl per scalar (`f64`, `Interval`, `Sym`, `Dual`, the `k_stats` `Probe`). Where it lives (a `Real` method vs a `Vec3`/`Point3` helper) is an implementer's choice. It must be a scalar-level operation so the twins evaluate one formula.
- **Off the question, same function, same track:**
  - `pair_bound` step 5 still charges the served lines' own rounding (`azimuth`: `0.5·EPSILON·turn`, plus the `τ` seam charge with its `8·EPSILON` threshold). That is a charge on an ill-conditioned construction (`acos` of a near-unit quotient near tangency, `atan2` at small `s`), owed the line construction's re-posing (e.g. `γ` from `atan2(σ·…, −cot α·c)` with `σ = √(D·M)/sin α`).
  - The brief's site list omits it; it belongs on the removal track as its own fork.
- **Residual worth a separate look (unsure).** An apex-on-plane incidence made by construction (a chamfer or countersink through an apex) and then carried through a rigid motion loses exactness to the motion's rounding. On a needle cone that can be about a band along the cone. Exact `δ` reports the stored truth honestly, but whether such an incidence should be a recorded coincidence rather than re-derived from values is a [coincidence] question, not a rounding one. I did not check whether a record exists for it.
- **Ratified text.** I did not check the provenance of the README's "Re-posing" bullet beyond the brief's statement that it was ratified on PR 6329. The optional sentence I propose is new text, so it waits for Ev under the `memories/`/README rule.
- **Scratch.** I made no worktree or scratch files; everything was read from `origin/main`.
