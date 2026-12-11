## For Ev

**Recommendation (likely): remove the question at both sites.**

- **No door turns twelve numbers into a rigid motion.** Every motion is made by a construction that cannot produce anything but a rotation:
  - axis and angle;
  - origin, axis and reference, read the way STEP's `build_axes` reads them;
  - the aim and turn mints.
- **A mint that multiplies motions re-squares its product every time,** with no measuring first. At `f64`, `compose`, `carried_by`, `reflected_by` and `spun_onto` apply one polar step, `M·(3I − MᵀM)/2`. At `Interval` the product is stored as it is.
- **What goes:** `check_rigid`, `charged_margins`, `within_rounding`, `margin_finite`, `measured_frame`'s three outcomes (keep, square, poison), and `SQUARING_REACH` for frames.
- **What is then true by construction:** a stored frame is within a small constant of a rotation. No site compares anything against a rounding charge.

**Premise check.** The brief describes `check_rigid` as "the door where numbers arrive from outside". On main it has only two production callers, and neither needs it:
- **STEP import** (`step-import` `entities`, `placement_built`).
  - It keeps the file's bits when the stated fields pass the door. The code's own comment says `build_axes` "would move it by rounding alone", which is exactly what `[simple.conditioned]` says to ignore.
  - Its second call decides whether to report `PlacementReMinted`. It measures the build's move from the matrix `[ref, axis×ref, axis]`. But the same function's doc says `build_axes` "is what the fields mean, not a heal". The reader describes one thing two ways, and they disagree: if projecting the reference is the meaning, nothing moved. (sure)
- **The editor's `Frame::admission_fault`.**
  - It throws the admitted motion away (`Ok(_) => None`).
  - It guards a viewer display frame, which the layout module says is "never read by evaluation" (DI5).
  - It exists only because `editor-core::Frame` stores a general 3×3 "so an improper map stays representable and refusable". (sure)
- **Everything else is tests:** `geom::Frame::admitted` (test builds only), the `topo` and `sweep` rows, and `test_support`. The Python frame constructors already feed no API that admits a frame (a filed row).

So "what makes twelve numbers a rigid motion" has no production subject. The bad state can be made unrepresentable instead of refused.

**Is the door an instance of the admission rule? No (likely).**
- The admission rule budgets `16u·box` of rounding inside the `(K−1)ε` headroom.
- The door charges each margin `16u·(its terms)`: about `32u` on a column norm and on orthogonality. Read at the box's far corner (√3·1 km), that admits a map that moves a point up to about 3.5 times the floor away from its rotation.
- It is a per-site estimate of its own terms. That is the thing PR 8299's sentence forbids ("at `f64` nothing reads, combines or decides one").

**Why not keep a door, re-posed honestly?** Option B: decide at the band, lever it by the session box, store the polar factor. That is fork 256's rule, which you approved in passing on PR 6589. It fails at small ε:
- An honest full-precision rotation moves the box corner about 1.5e-12 m from its exact rotation.
- At the least ε the default K = 10 admits (about 2e-13 m), that lands between ε and Kε. So honest rotations are refused, which is what PR 6717's review measured.
- Making it pass again means exempting rounding-sized defects, which is the charge back. (likely)

So a rigidity test on raw `f64` numbers cannot be posed without a rounding bound. The fix is that nothing asks it.

### The final states

**A. Recommended: constructions only, products re-squared.**
- **STEP** always mints by `build_axes` (`from_axis_and_reference`). Its only refusal is a degenerate pair, decided at the direction door. The bits-kept fast path and `PlacementReMinted` go (likely on dropping the report). The report has a reader in Python and its tests. If you want writer sloppiness flagged anyway, decide the move, which is a length, against the band: no charge is needed.
- **The editor's placement `Frame`** holds a `RigidMotion<f64>`:
  - gestures mint it;
  - it composes through `RigidMotion::compose`;
  - the layout file stores origin, axis and reference, and loading rebuilds the frame with `build_axes`.

  A mirror, scale or shear then has no spelling, so `FrameFault::NotRigid`, the seven `transform_rigid_*` roster and decision-word rows, and Python's `not_rigid` tag go.
- **Products.** The defect of `compose` and its neighbours is their inputs' defect plus their own rounding. So along a chain it grows without bound. The chain is real: `sweep::skin` carries `turn = step.compose(c)` over every path station.
  - One polar step resets the defect to a few ulps, whatever it was.
  - Over the reals it does not change the rotation at all: the step multiplies by a symmetric positive factor, so the polar factor is exactly preserved.
  - So it re-writes the frame's numbers without changing the rotation the frame stands for, which matches "a stored frame means the polar factor of its axes" from the neighbouring fork.
  - It needs no division, and a frame made only of 0 and ±1 comes out unchanged.
- **The other mints store their result without re-squaring:** Rodrigues, the aim mints, `inverse` (a transpose) and the signed permutations. Each is one formula over an input already within a constant, so its defect is bounded with no chain to grow.
- **One sentence per scalar kind:**
  - at `f64` (or a dual over it), the product's entries are a few ulps from its rotation by construction;
  - at `Interval`, `Sym` and the duals over an enclosure, the product's enclosure holds the product of the rotations, so nothing is measured.
- **Still possible that should not be:** a library caller who has a matrix must name a construction. Passing two of its columns as axis and reference silently ignores the third. That is the caller choosing a meaning, not the kernel guessing one.
- **Reversible: easily.** A future format that carries a matrix (3MF and glTF can also carry scale) would pose its own door with its own semantics.

**B. Keep a door, decided at the band and levered by the box; products stay measured.** Refuses honest rotations at small ε, as above. Rejected (likely).

**C. Today's code, with the door's comparison re-stated against `ADMISSION_FLOOR`.**
- Smallest change, and it keeps a door that tells a matrix typist they are wrong.
- It still reads and decides a rounding bound, which conflicts with the 8299 sentence.
- It keeps the editor's general matrix and the measured squaring.
- Defensible only if you want a public matrix door now, which nothing on main uses.

**A sub-choice inside A, the form of the re-squaring:**
- the polar step, which I recommend (likely);
- or Gram–Schmidt about `w`, the cross-product form a unit in flight is building.

Both give the same bound. Gram–Schmidt moves the rotation by about an ulp and favours `w`, which a product has no reason to favour. Either is fine. Ideally there is one kernel shared with that unit.

**Worked example.** A 5,000-station swept path:
- Today, each `compose` is measured against `16u·terms`, and squared once its defect has grown past the charge.
- Under A, each `compose` applies the polar step unconditionally, so every station's frame is within a few ulps of its rotation. No comparison against a rounding charge runs.

**Ratified text I would change**
- **`ASSEMBLY.md` A6** ("`Frame` stores a general linear part … refused … by one predicate (`Frame::admission_fault`, the `f64` door `check_rigid`)") becomes: "A placement frame is a rigid motion, handed in as a construction; a mirror, scale or shear has no spelling."
  - Provenance: it was written by an agent in PR 5607 (intent G (c)). I found no comment of yours there in your own words. The part you decided, "every pose is proper; a mirror is a construction", stays and becomes enforced by the type.
- **`rigid_motion.rs` module docs** ("The `f64` door", and the bullet on admitted motions) and `topo/transform.rs` ("admitted within rounding at the `f64` door") are not ratified text. They change with the code.
- **"Float rounding" and `[simple.conditioned]`** need no change: A puts the code in line with them.

**Confidence**
- The overall recommendation: likely.
- No production caller needs the door: sure.
- B fails at the least ε: likely (the numbers are order of magnitude, from the door's own measured 0.47).
- The polar step preserves the rotation over the reals: sure.
- Chains on main are unbounded in length: sure for the skin station carry.

## For the orchestrator

- **Provenance.**
  - Fork 256 (PR 6589) wrote the decision "re-minted at the door + box-levered band". Your reply set that out, and Ev's comment was "seems like a real problem".
  - Fork 258 / PR 6717 replaced it with the band-free `16u·t` rule and logged it as "an application, not to Ev". Ev never saw that rule. So `check_rigid`'s current contract is agent text.
  - `measured_frame` is agent text from PR 7349 (carrier-directions), with no Ev comment.
- **Ev's original worry still partly holds.** The door's doc says its charge is "the admission floor's own statement". Numerically it admits displacements up to about 3.5× the floor at the box's far corner, which can exceed ε_min. The claim is false as written (likely).
- **A test door shapes production behaviour.** `measured_frame`'s `Exact` arm compares against a charge only so that `test_support::rigid`'s point boxes (an enclosure of no rigid frame) keep their bits. Under A, that test door should mint real enclosures (`enclose_rotation`) instead.
- **The same pattern elsewhere, off-question, worth a row:**
  - `UnitVec3::measured` (kept, squared or refuted against `rounding_charge`), and the "stretched parameter" that `topo::transform` gives a line squared mid-chain.
  - The same treatment applies: normalise an image direction unconditionally at `f64`.
- **Not checked; to verify when this is built:**
  - whether anything depends on `RigidMotion::compose` equalling `Affine3`'s product bit for bit (only the test `compose_is_the_affine_product_bit_for_bit` was seen);
  - whether a sweep reader depends on `spun_onto`'s "placed sketch direction bit for bit". That should become a read of the frame, not a bit equality.
- **Order with the units in flight.** The polar-factor-meaning unit and the cross-product squaring unit should land first, or with this. The re-squaring kernel should be one function shared with `squared_about`.
- I did not read any `analysis/*` or `oneround/*` branch. The one scratch file I made under `~/.local/share/cad-work/` has been removed, and no worktree was created.
