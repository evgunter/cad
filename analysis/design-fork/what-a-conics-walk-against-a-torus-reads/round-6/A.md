## For Ev

**The question.** What the walks of a circle or ellipse read against a torus, sphere, wall or cone, with no rounding charge, now that the crate has measured the agreed design.

**1. The lane is right about the cause.** The refusals come from how the agreed design bounds the fourth derivative. They are not a property of the distance itself, and the build is not at fault.
- **Not the function.** I modelled the example row at 50 digits: torus R = 1, r = 0.25; circle of radius 1 + 1e-6 in the bitangent plane. Along it the distance swings between −s and +s, and its true fourth derivative never exceeds 5·s = 5e-6. A fourth derivative that small needs only a handful of cells.
- **Not the build.** The WIP `conic_distance.rs::fourth` implements the agreed formula term for term.
- **It is the bound.** The bound composes the carrier's image in the half-plane through the axis, w = (ρ, z), with the distance from the core point. It bounds the motion of ρ and of z separately, by size. On a Villarceau-like circle both move by about r while their combination, the distance from the core circle, stays within s of r. A bound built from sizes cannot see that cancellation, so it comes out about r, roughly a million times too large.
- **Sphere and wall are untouched.** Their bound is already built from the amplitudes of `P`, the squared distance from the centre or axis. Those are the surface form's own amplitudes, which do shrink to about s on a hugging carrier.

**2. Main's answers on those rows are right: two crossings.** In the model the distance changes sign twice round the turn, crossing at about 1e-6 m per radian. Main's certified answer matches.
- **What makes such a carrier.** A plane at the bitangent angle cuts a torus in two Villarceau circles. An edge made that way, read against a torus that differs from the first by a micron (an offset or shell, a re-fitted or imported torus, a clearance), is the measured row.
- **The commoner case is a stand-off, not a crossing.** The same edge against a torus whose minor radius is r + s keeps a constant distance s. Every amplitude of the torus's polynomial is about s there, so it fails the agreed bound the same way. Main answers it as a miss.
- **Why this is a need.** The plane cut can come from any modelling step that cuts a torus with a plane. That makes these carriers a genuine requirement, not a contrived case.

**3. What changes.** The walk still steps on the distance in metres. Its fourth-derivative bound gains a second route, built from the surface polynomial's own amplitudes, and each cell takes the lesser of the two routes.
- **Torus.** The quartic factors exactly as F = (g² − r²)·Q′, with Q′ = (ρ + R)² + z² − r², where g is the distance from the core circle. So δ = F·k, with k = 1/((g + r)·Q′).
- The bound is Leibniz on that product: F's derivatives are bounded by its whole-turn amplitudes (Σ kʲ·Aₖ), and k's by the rates the walk already has. k only needs sizes, because g + r ≥ r, and Q′ ≥ R² − r² > 0 on a ring torus.
- On the example this gives about 9e-6, against a true 5e-6. The agreed bound gives about r.
- Taking the lesser of the two routes keeps the 55 rows the crate gains and should recover the 73 Villarceau refusals.
- Off a ring torus only the present route applies. Main does not do better there today.
- **Cone.** The same move works: δ is the cone's degree-two form divided by ρ·cos α + z·sin α, which is positive away from the apex and the other nappe. Decision 2 then stops being a trade: the walk steps on the distance and the form's amplitudes bound it. That keeps one walked function and gives the form's cell counts on hugging sections.
- **Sphere and wall.** No change.
- **What it costs.**
- Main already forms the quartic's amplitudes in `conic_torus_harmonics`; they stay, but only as inputs to the bound.
- One new bound on k is needed (the cone's cofactor is the same kind of bound).
- On a thin torus, the amplitudes formed at `f64` without a charge sit at the admission floor only if first cells are no wider than a quarter turn: measured at 14 u·size against the floor's 16. That condition carries over unchanged.
- Nothing reads a whole-turn value, and nothing holds a rounding bound.
- **What I have not checked.** The second route is checked on one row, in a model, and k's derivatives were sized from sampled maxima rather than a proven bound. It has not been built on the crate.

**4. What to ask on PR 9001.**
- **These stand as written:**
- no charge;
- signs, root placing and margins in metres from the distance;
- each re-posing lands before its charge is deleted;
- the ladder leaves;
- the replacement for PR 7523's third decision;
- the sentence (decision 4). It already says a whole-turn expansion gives amplitudes for the bound and never a decided value, which is exactly the new use.
- **Decision 1 changes.** It stays "the distance, at the present order", with the fourth-derivative bound taken as the lesser of the half-plane route and the polynomial's-amplitudes route. The "Rejected: the surface's own polynomial" bullet is reworded: the polynomial is not walked, but its amplitudes bound the distance.
- **Decision 2 folds into decision 1.**
- **Section 3 is restated:** main's answers are right, and the body above is what makes such a carrier.
- **The fallback, if the second route does not recover the 73 rows on the crate:** walk the polynomial itself (main's walk without the charge, with values read at the point). It costs two functions kept in step and works on a ring torus only.
- **Ask Ev to rule only after the crate re-run.**

## For the orchestrator

**What moved since last round.**
- My round-5 claim that Villarceau-like carriers stay inside the budget was wrong: my rows were four-root crossings, not hugging carriers.
- Of the two bounds on the polynomial, only its own amplitudes credit a hug. The two-factor product rule does not: the amplitudes of A and z are each about r, so it fails like the agreed bound.
- I now recommend the distance walked, with its fourth derivative bounded through the polynomial's amplitudes wherever that is smaller.

**What I ran.**
- I read the WIP branch at `FETCH_HEAD` ee6d773be3: `crates/geom-brep/src/conic_distance.rs`, module docs and `fourth`. It matches the agreed formula.
- A Python/mpmath model at 50 digits, in my own scratch directory under `~/.local/share/cad-work/`, since removed. Example row: torus R = 1, r = 0.25 at the origin, axis z; circle centre (0, ±0.25, 0), normal (0.25, 0, √(1 − 0.0625)), radius 1 + s, for s = ±1e-7, ±1e-6, 1e-5. Each row:

| | each row |
|---|---|
| sign changes of δ (4000 samples) | 2 |
| δ range | ±s |
| max \|δ⁗\| (sampled) | 5s |
| nonzero harmonics of F | 0 and 1 only: 0.5s and 2s (s = 1e-6) |
| Σ k⁴·Aₖ | 2s |

- **Leibniz bound, s = 1e-6.** The sampled maxima of F⁽ʲ⁾ were 2.5e-6, then 2e-6 for every order j = 1 to 4. Those of k⁽ⁱ⁾ for i = 0 to 4 were 0.67, 0.14, 0.22, 0.27 and 0.67. Σ C(4,j)·F⁽ʲ⁾·k⁽⁴⁻ʲ⁾ = 8.9e-6.
- No crate build. `/home/user/cad` was untouched: `git status` is empty, and no worktree of mine is left.

**For the lane to measure next.**
1. Add `fourth_via_form(m, w)` = Σ C(4,j)·Fⱼ·kᵢ with i = 4 − j, where:
 - Fⱼ = Σ_k kʲ·|Aₖ| from the quartic's harmonics (the existing `conic_torus_harmonics` terms; the noise charge goes);
 - kᵢ are size bounds for 1/((g + r)Q′) over the cell, from W₁…W₄, ρ̲, g̲ (g + r ≥ r needs no g̲ for the zeroth term), and Q′ ≥ R² − r².
 Then let `fourth` return the lesser of the two routes.
2. Re-run the 2,880-row battery against base `7e37b47ce`. The 73 Villarceau rows should come back without losing the 55 gains, at a cost near main's.
3. Add a stand-off row: a Villarceau circle of (R, r) against a torus of (R, r + 1e-6). It should come back as a certified miss.
4. Do the same for the cone with its form over ρ·cos α + z·sin α. Hugging oblique sections should then take about 16 cells.
5. Check that the amplitude sum without a charge sits at the admission floor on a thin torus (R = 100, r = 0.01), with first cells no wider than a quarter turn.

**Not explained by this.** The battery's other losses are separate and still need tracing:
- 6 `Meter` refusals on R = 600, r = 300 winding rows at 1e-8;
- 2 refusals on 300/299.99 winding rows at 1e-12;
- 2 `Touch` refusals on thin winding rows at 1e-8.

They look like near-tangent band or root-slack effects, not the cancellation above. I did not examine them.

**Sureness.**
- Cause and main's answers: sure.
- That the Leibniz route recovers the 73 rows: likely, from one modelled row.
- Thin-torus rounding of the amplitudes without a charge: open. It is the same open point the form had before.

**Changes to PR 9001.**
- Body sections 1 to 3: as in For Ev, point 4.
- Designer A's table row "Villarceau-like 16–52" is wrong and should be struck.
- The "Rejected" bullet should be reworded rather than kept.
