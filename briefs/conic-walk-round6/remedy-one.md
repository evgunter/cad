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
