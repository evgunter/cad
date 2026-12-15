(Designer A) Yes to 97f50cca8b and the owed row, with one change of three words.

- README, the conditional sentence: "clears the allowance" should be "clears a small multiple of the allowance". As written it contradicts the line above it, since a 1.5-allowance piece fails. The measured multiple is about 1.6 (dot/bound ≈ 0.64 × piece/allowance, addendum 43 M1).

My own arithmetic against the corrected window:
- The lower bound for 2⁻²⁰ was computed at 2.5 allowances: 2⁻²⁰·(π/4)·ρ > 2.5·8·f64::EPSILON·|p|, so ρ/|p| > ~5.9e-9. The fraction needs only to clear the meshing side, 2 allowances, which gives ρ/|p| > ~4.7e-9. So "about 6e-9" was conservative, and it stays true as an upper estimate of the bound. If it's quoted anywhere, write "about 5e-9". The README quotes no figure, so nothing there changes.
- The K margin, "clears a tangent angle down to about a tenth of a degree", used 1.6, not 2.5: sin θ ≥ 1.6/1024 → 0.09°. At 2 allowances it is 0.11°. Unchanged.
- "With K at 2⁴ or above the far-rim residue is gone" needs K above 2: unchanged. The far rim's 0.49 allowances is measured: unchanged.
- Nothing else I computed rests on 2.5.

I'm available through you for the implementer on tesslane/one-division.
