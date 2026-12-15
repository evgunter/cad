TESSLANE fork 12, designer B, on Ev's question about the constants (PR 9335). (Read docs/prompts/ev-pr.md on main; the implementer's measurements in addenda 43, 46 and 49; my own derivations in 44 and 45; `cert.rs` and `validate.rs` in my checkout for the allowance and the fold read. Nothing run. "Computed" is hand arithmetic.)

**Short answer for Ev: both values are picked inside a measured bracket; neither is proved. Neither reads ε, and I find no case where the rule needs it to.**

## 1. How each value was determined

**`LINE_RESOLUTION` (2¹⁰ allowances)**
- Measured (addendum 43): the fold read's margin on a short piece fits dot/bound ≈ 0.64 × piece/allowance, flat across tubes 0.1, 0.01, 0.001, a ×100 scale and the gap. A piece of 1.5 allowances refuses; 2 meshes at about 1.2 times the bound.
- Measured (addendum 46): on a small rim far from the origin, one allowance in place of the constant refuses a cell at 1.2 allowances that main meshes. At 16 and at 1024 all 16 cells mesh; the least piece laid reads 13.5 and 744 times the bound. The 100 controls give identical bytes at 16 and 1024.
- Measured (addendum 49): the near-tangent cell meshes at 16 and 1024 wherever the boolean builds it.
- Argued (mine, addendum 44): from above, what a merge costs is one end standing off its line by at most the constant, about 1.8e-12 m at unit scale, harmless until a face is that thin.
- Picked: 2¹⁰, a power of two far above the window. I wrote then that I would not defend 2¹⁰ against 2⁸ or 2¹², and 16 passes everything measured.

**`LINE_MERGE` (2⁻²⁰ of the step)**
- Argued, from two bounds (addendum 44, computed):
  - from below, the merge must exceed the window in space; at a 45° step that holds when the rim's radius over its distance from the origin is above about 6e-9;
  - from above, an end standing off its line by this fraction of a step must not fold. The row's fold inequality puts that at a torus whose tube is about a millionth of its ring.
- Measured (addendum 46): two ends are one line up to 0.99 of the fraction and two lines at 1.01. The end standing off the merged line by nearly the whole fraction reads over 1e3 times the bound at tubes 0.005 and 0.001.
- Argued (mine, addendum 45): its job beside the other constant is the shallow tangent. It merges out to some 4e8 allowances at unit scale, which covers an edge meeting a rim's end down to about 1e-8 radians.
- Picked: 2⁻²⁰ over 2⁻³⁰, the side away from the measured failure. No tube near a millionth of its ring was built, so the upper bound is computed only.

One figure I cannot source: the README's "up to about 2.5 allowances". The measurements I read give refuses at 1.5, meshes at 2, and a fit that crosses at about 1.6. Please check where 2.5 comes from before it stays on the page.

## 2. Is either proved?

No. What is provable and what is not:

- **Provable, within reach:** from the fold read's own arithmetic (its bound is the allowance times the triangle's longest side, `validate::normal_bound`), a triangle with a short side s resolves when s × (the sine of that side's angle to the third corner) × (the cosine between the triangle's and the face's normals) exceeds the allowance. The measured 0.64 is that product for the geometries swept. That is a short lemma, with one caveat: the code's own doc says the bound omits the face normal's rounding and calls that "a stated limit, not a proof".
- **Not provable as a guarantee:** that every pair of lines kept apart gives a resolved triangle. The angle has no lower bound: an edge can meet a rim's end as shallowly as a body likes. So for any multiple of the allowance there is a body that defeats it. This is why there are two constants, and why the question already states a residue (an edge under about 1e-8 radians on a small far rim).
- **`LINE_MERGE`'s upper bound** would need the fold inequality for a merged end off its line. It exists for the torus (computed) and is not derived for a general face of revolution, and it is unmeasured near the bound.

So both are honest empirical brackets with wide room on each side. A proof of the conditional statement is within reach; a proof of "no body refuses for this" is not, because it is false at the residue.

## 3. Does either depend on ε, in principle?

No. Each is compared with a quantity that is not ε:
- `LINE_RESOLUTION` multiplies `cert::rounding_allowance`, which is 8 × f64's machine epsilon × the coordinates' size. It is about what f64 can tell apart.
- `LINE_MERGE` multiplies the division's step, which comes from δ and the angular cap.

The three cases you name:
- **Vertices or rim ends the kernel holds distinct but closer than ε.** The rule never merges vertices. It merges lattice lines, and each rim keeps its own end as its chord point. Two such ends farther apart than both thresholds give two lines and thin triangles, which the fold read resolves subject to the residue above. Nothing there needs ε.
- **A body represented only up to ε.** This is real and is the trace on PR 9335: the boolean's fitted curves differ per ε, so a rim's end moves, and an end near a threshold can fall on either side of it. The mesh is then valid either way but can differ in triangle count across ε. That is the body moving, not the mesher reading ε, and no threshold of any size removes it, one set from ε included: noise can straddle any threshold.
- **D4 `[tolerance.chordal]`.** Kept: neither constant reads ε.

Two things to say plainly:
- At the tightest ε (1e-12) and unit scale, 2¹⁰ allowances is about 1.8e-12 m, which is larger than ε. So two rim ends the kernel resolves as distinct can share one lattice line. Both ends stay as chord points, so I see no harm, but it is a fact the PR should not hide.
- The one argument for a merge distance of ε is a different goal: that the mesh not distinguish what the model does not. D4 rules that out, and the rule does not need it for a valid mesh. Its cost is only thin triangles between lines closer than ε.

(Separately, and already on main: the certificate's verdict does read ε, in `cert::ALLOWANCE_SHARE`, to refuse when rounding rivals the smaller of δ and ε. That is resolution, not sizing.)

## 4. Changes to the README text and what is owed

The structural-constants bullet reads as more derived than it is, and the page's own rule is "derived numbers are written as derived". Add after "…the merge must clear the measured window.":

> Both values are picked inside those brackets, not derived. What holds by the fold read's arithmetic is conditional: a short side resolves when its length times the sine of its angle to the third corner clears the allowance, and no bound on that angle exists, so a body past both constants can still refuse typed. The upper bracket on `LINE_MERGE` is computed for a torus and not measured.

Owed, as one tracker row:
- the conditional lemma written out and tested (the 0.64 fit against the geometry);
- a torus with its tube near a millionth of its ring, to measure `LINE_MERGE`'s upper bracket, or the boolean's refusal of it;
- the source of "about 2.5 allowances", or the figure corrected;
- `LINE_RESOLUTION` against ε at the ε 1e-12 row (two ends between ε and 2¹⁰ allowances apart), to confirm the case above is harmless.
