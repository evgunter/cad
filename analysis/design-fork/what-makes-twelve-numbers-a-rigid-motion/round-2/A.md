## For Ev

**Recommendation (likely): store the columns as now and admit no rotation from twelve numbers anywhere in production; every motion is a construction, and a product's linear part is reset to its rotation unconditionally.** I withdraw the quaternion I proposed in the first round. I also withdraw the band-decided matrix door, with one fallback below.

**The final state, point by point.**

1. **Stored form.** `RigidMotion` keeps its origin and three columns, and a stored `f64` frame means the rotation nearest its columns (the *polar factor*), as this week's neighbouring answer has it. Every mint leaves its frame within a fixed few roundoffs of that rotation by its construction:
   - the Rodrigues, aim and least-turn formulas;
   - `inverse` (a transpose, which adds no rounding);
   - signed permutations, which are exact;
   - products, by point 3.
   Nothing measures it. `charged_margins`, `within_rounding`, `margin_finite`, `measured_frame` and its √ε poison arm all go.
2. **No door from twelve numbers in production.** `check_rigid` goes.
   - **STEP** builds every placement by `build_axes`. That is a construction, and it is what the file's fields mean.
   - **The editor's placement frame and the viewer's display maps** become `RigidMotion<f64>` end to end:
     - a gesture mints its frame;
     - frames compose through `compose`;
     - a layout file stores origin, axis and reference, and loading rebuilds the frame by the same `build_axes`.
   A mirror, a scale or a shear then has no spelling, so there is nothing left to refuse. `FrameFault::NotRigid`, the seven `transform_rigid_*` rows and the viewer's own re-squaring of maps (`display::rigid_of`) go too. *Fallback*, if a format that carries a raw matrix is ever added: it gets its own door. That door decides the matrix's stretch over the session box at the *input band* K·ε (DESIGN `[tolerance.recourse]`'s ε_input) and stores the nearest rotation, never the given bits.
3. **Products.** At `f64`, each mint that multiplies a held frame (`compose`, `carried_by`, `spun_onto`, `reflected_by`) applies one polar step to the product's linear part, `M·(3I − MᵀM)/2`, every time. Two exceptions:
   - where a factor's linear part is a signed permutation, read exactly off its bits, the product is exact and is kept as it is;
   - at an enclosure scalar (`Interval`, and the symbolic and dual scalars over an enclosure) the plain product is kept, because its enclosure already holds the product of the rotations.
4. **STEP's `PlacementReMinted` report goes.** A reference that is not square to its axis is what ISO 10303-42 tells `build_axes` to project, so nothing has moved and there is nothing to report.
5. **ASSEMBLY.md A6** would read: "Every pose is proper. A placement frame is a rigid motion built by a construction (a gesture, or an origin, axis and reference); a mirror, scale or shear has no spelling. A mirror is the construction `Mirror { body, plane }`." The sentence naming `admission_fault` and `check_rigid` as the one predicate goes. That sentence was re-worded by agents (PR 6717) with no comment of yours. The part you decided, that every pose is proper and a mirror is a construction, stays, and the type now enforces it.

**Why this and not the alternatives.**
- **Quaternion storage, which I proposed and now drop.** A quaternion makes every stored value a rotation, but it costs the kernel two things it uses everywhere:
  - A frame's `w` stops being the caller's axis, bit for bit and node for node. Decisions about axes (coaxial, parallel) read that axis, and at `Sym` they depend on its expression.
  - It widens `w` at `Interval`. I measured it: over 2,000 aimed frames with a 1e-9 bracket, `w` read back from the quaternion is a median 2.9 times and at most 4.1 times as wide as the stored aim.
  The advantage I claimed was that `f64` and `Interval` read one formula. But under the polar-factor reading the stored columns are within a few roundoffs of their rotation, and the admission rule already covers that inside the box. (likely)
- **A door decided at ε, as my first report had it.** It refuses honest rotations at small ε, because the two band edges give different answers:
  - An honest `f64` rotation is up to about 7 roundoffs off, about 1.6e-12 m at the 1 km box edge.
  - The least admitted ε at K = 10 is `EPS_MIN` = 16u·1000 m / 9 ≈ 3.9e-13 m, so at band ε those rotations land in the undecided zone and are refused.
  - At the input band K·ε they pass in every admitted run, because the admission rule makes (K − 1)·ε ≥ 16u·box.
  The other reports' two pieces of arithmetic are therefore both right; each is about a different edge of the band. That is why the fallback in point 2 decides at K·ε. (sure, from the constants `SHORT_CHAIN_ULPS = 16`, `SESSION_BOX_EXTENT = 1e3`, `EPS_MIN`)
- **Gram–Schmidt about `w` for products, which I preferred in the first round.** The polar step is the better re-posing:
  - In exact arithmetic it does not change the rotation at all: it multiplies by a symmetric positive factor, so the polar factor is the same. A re-mint therefore keeps the frame's meaning. Gram–Schmidt moves the rotation by about the defect and favours `w`, which a product has no reason to favour.
  - It needs no square root and no division.
  - It leaves a frame of exact 0 and ±1 bit-identical; I checked that.
  Drift, measured on a 5,000-product chain of one 0.37 rad turn: the bare product ends 2,144 roundoffs off a rotation, the stepped product 1.7.
- **The bare product, kept.** Its defect grows without bound along real chains (the sweep's per-station `compose`, placements nested in `Framed`). The type promises it cannot be non-rigid, and that promise would fail under its own product.
- **Non-idempotence.** One of the other reports measured that the step is not idempotent: repeated on its own output it wanders within about 4 roundoffs. That is why point 3 keeps an exact product as it is, read by its form (a signed-permutation factor, checked on its bits), rather than re-stepping it. This matters: DESIGN carries a finished body's certificates "wherever that support is bit-identical", so a move by the identity or a written turn must not touch the bits. (likely)

**Premise check.** `check_rigid` is not an instance of the admission rule. It holds a 16-roundoff charge per margin at `f64` and decides on it, which is what PR 8299's sentence forbids. (sure) Its production callers are two in STEP and the editor's display predicate, and that predicate throws away the motion it admits; everything else is tests. (sure)

**Ratified text.**
- `check_rigid`'s and `measured_frame`'s contracts are agent text (PR 6717 in fork 258, "not to Ev"; PR 7349) and change with the code.
- A6 as in point 5.
- "Float rounding" and `[simple.conditioned]` are unchanged: this state is what they say.
- Your one ruling in your own words, on PR 6589, that admitting a near-orthonormal matrix bit for bit "seems like a real problem", is met: nothing is admitted bit for bit.

**Confidence.**
- The whole: likely.
- That no production subject needs a matrix door: sure.
- The polar step over Gram–Schmidt: likely.
- Dropping the quaternion: likely. The width figure is measured; its consequence for decisions is inferred.

## For the orchestrator

- **What moved me.**
  - One other report's objection to the quaternion: it loses `w`'s bits and nodes and the symbolic lanes' expressions. I measured the `Interval` width side.
  - Both other reports' point that there is no production matrix subject.
  - Both other reports' polar step: the reasoning that it preserves the polar factor is sound, and I measured its drift.
  - One report's input-band arithmetic, which resolves the dispute in point 2 of your summary.
  - The point that the step is not idempotent, and so needs exact arms by form.
- **What did not move me.**
  - Keeping a door in production for a layout file's numbers. The layout is the viewer's own format: store a construction (origin, axis, reference) and the door has nothing left to admit.
  - Firing `PlacementReMinted` "where the build's move over the box is not zero at the band": under `build_axes`'s meaning nothing moved.
- **Is my first argument answered?** Partly.
  - The two-curves issue (`a-stored-frame-reads-as-two-curves-a-rounding-of-the-size-apart`) is not dissolved by the columns. It is held to a few roundoffs by construction, and within the box at admitted ε that fits the headroom. Its measured excess over ε is at 3 km to 10 km (outside the 1 km box), or at ε = 1e-12, which is above `EPS_MIN`. So that issue should be re-read once the units in flight land: either it is closed by the admission rule, or it is evidence the box statement is wrong.
- **Measurement method.** A Python model, run with `-I` in a removed temp dir under `~/.local/share/cad-work/`:
  - interval widths without outward rounding;
  - the Gram defect read in exact rationals.
  The crate was not built and nothing is left behind.
- **Unchecked, for the build lane.**
  - Whether any reader needs `compose` to equal `Affine3`'s product bit for bit beyond the test `compose_is_the_affine_product_bit_for_bit`.
  - Whether `spun_onto`'s "placed sketch direction bit for bit" has a reader (`swept::sketch_right_vector`).
  - Whether `CARTESIAN_TRANSFORMATION_OPERATOR` in STEP carries a matrix or scale that needs the fallback door; A6's "STEP refuses a mirroring placement" depends on it.
  - The cost of the layout file's format change in the viewer.
- **Same class, unfiled.** `UnitVec3::measured` and its doors (`through_isometry` included), and `map_carrier_stretched` reading the divided length. They get the same answer: normalise an image unconditionally at `f64`, and take isometry types, not a bare `Mat3`.
  - `reflected_by(&Affine3)` should take a reflection type.
  - The suites' doors should mint at `f64` and lift by the polar read.
- **Order.** Land after, or with, the polar-meaning unit and the cross-product squaring unit, sharing one re-mint kernel with them.
