# What a moved direction holds, and what a moved line's parameter is — round 1

Tree read: `df09918427`. Probes: `probes/` beside this file (Python, exact rational
arithmetic on `f64` inputs). `u` is one unit of roundoff, 1.1e-16.

## Recommendation (likely)

**A stored direction means the unit vector along its three numbers, `v/|v|`; nothing
measures its length; a motion keeps a line's parameter.**

1. **Meaning.** At `f64` a reader reads the stored numbers as that unit vector. At
   `Interval` the direction is the enclosure of it. This is the one-column case of "A
   stored frame" (the polar factor of one column is `v/|v|`), and the crossing to
   `Interval` already reads it so (`Real::enclose_unit`).
2. **What a mint stores.** A mint whose arithmetic rounds (an isometry's image, a swing, a
   half turn) stores its result over its own length at a point scalar. A mint that rounds
   nothing stores what it computed: a sign, a signed permutation, an image under a motion
   whose linear entries are each exactly 0 or ±1 (the frame's exact arm). At an enclosure
   scalar an image is kept as computed. Nothing is kept, squared or poisoned on a size.
3. **A line** is the curve its stored numbers state, `origin + t·dir`, as the README says
   of a conic. A motion keeps its parameter, as it keeps every other curve's. No factor
   is returned, held or multiplied in.
4. **No door takes three numbers for a direction on the caller's word**, as none takes
   twelve for a motion. A direction is made by a decision on a vector's length (`new`,
   `levered`), by a normalization that decides nothing (`squared`, `chord`), or by a
   construction whose argument types make it unit.

Why: the factor corrects one of three equal-sized roundings of a stored direction (its
length; nobody corrects the two transverse ones), its size is drift the keep itself let
build up, and measured end to end it buys nothing.

## The premise, checked

- **The frame is not built as approved at this tree.** PR 9031 stops *readers* measuring
  a frame. Its mints still keep or repair on a threshold (`KEPT_GRAM_DEFECT`, 9u), and
  `measured_frame` still poisons past `SQUARING_REACH`. The approved step is the parked
  unit `a-rigid-motion-is-made-by-a-construction-and-a-product-steps-to-its-nearest-rotation`.
  I designed against the approved text.
- **The charge lets more through than the factor ever corrects elsewhere.** The charge
  on `v·v − 1` is `16u·(v·v + 1)`, so a direction up to 16u off unit length is kept with
  its parameter unscaled. One rotation of a fresh unit vector never squares (0 of
  40,000). Squaring happens only in chains, once per 258 moves, and the factor is then
  16u to 20u: it hands back what the keep allowed over the moves before.
- **Two listed files do not read the factor.** `geom-brep/src/curve_face/stretch.rs` and
  `topo/src/boolean/stretch_reading.rs` are C5's *stretch* (an interval of a span nowhere
  off the other curve). No answer touches them.
- **`carrier_at` has no caller** in `crates`, `demos`, `tools` or `benches`.
- The factor's readers are: `map_isometry`, `session_box::placed_edge`,
  `EdgeCurve::carried`'s `stretch` argument, `Pcurve::stretched`,
  `PcurveCache::stretched`, `RowStretch`, `Unstretched`, `NurbsCurve2::knots_scaled`,
  `TransformError::Unrestated`, and the rows `Mapped::dropped` names for this cause.

## What the issue is evidence of

A type that means two things: `UnitVec3` is documented as the witness of a decision, yet
six doors make it a measured adoption of bare numbers. And a stored value that should not
exist: a rounding-sized number that spans, chart images and pcurve rows are kept in step
with by hand, with a refusal where they cannot be.

## Measured

| Question | Result |
|---|---|
| Worst `\|v·v − 1\|` along 10,000 chained moves | as computed 477u; today 33u; normalize 3.7u; one step 3.9u |
| Does normalizing move a normalized vector's bits? | yes, for 6.1% of vectors |
| A moved line's point against the exact image, at a squaring move (median) | today's rescale 0.57u; squared with `t` kept 8.1u, all along the line |
| An edge's end against its line after `n` moves, median, in `u·(\|p\| + \|t\|)` | n=100: today 6.1, normalize 6.1. n=1,000: 20.1, 20.6. n=10,000: 72.9, 52.8 |

Row three is the factor doing its job; row four is why the job is not needed. Under the
recommendation no move has 16u to hand back, because the length is within 2u of 1 after
every move. What remains is the random walk of the vertex and the origin, the same under
every rule.

## The final states

**P (recommended): meaning `v/|v|`; rounding mints normalize; the parameter is kept.**

- *Makes true.* One statement covers frames and directions. Rounding never touches a
  moved body's spans, chart images, pcurve rows or joints. A rigid move of a sound body
  never refuses for a cause in rounding: `Unrestated` goes (read from the code, not run:
  today a line with a stated fit refuses at a squaring move). A line's direction is
  within 2u of unit length after any chain, where today it may stand 16u off.
- *Leaves possible.* A caller can normalize a vector never meant as unit. That is
  `squared`'s stated meaning, and no longer a claim the type carries.
- *Each door.*
  - `measured`, `kept_or_squared`, `SQUARING_REACH`: deleted.
  - `through_isometry(Mat3)`: deleted. A motion's image is `RigidMotion::turn`; a
    reflection's is the half turn about its unit normal, negated. A non-isometry then
    has no spelling, so nothing has to refute one.
  - `half_turned`, `swing`: stay as constructions, storing over the length at a point
    scalar. `swing` takes a typed unit pair (`UnitVec2`) where it now trusts `(c, s)`.
  - `checked`, `held`: deleted. Their callers are of four kinds. A fixture's literal
    takes `squared` or an exact axis. A frame's axis dropped to a bare vector and wrapped
    again reads the frame's typed axis. A swing takes `swing`. A cross of a square unit
    pair handed to `squared_about_stated` takes the squaring mint, which normalizes it.
  - `stated`: deleted. A file's ratio triple is a user's vector and takes `new` under
    the import's band; the import's computed directions take their constructions. The
    refusal "a line direction unit to rounding", decided by a rounding charge, goes.
- *Each reader of the factor*: deleted, as listed above. `carrier_at` returns the
  carrier alone, or goes for want of a caller.
- *Reversible*: yes.

**S: as P, but a rounding mint takes the frame's step, `v·(3 − v·v)/2`.** The same
defect to within rounding, no root or quotient, and the frame's formula on one column.
It loses because the step is first-order only: for a vector of length 2 it returns
`−v/2`, the reversed direction. That is harmless behind typed constructions and wrong
behind any door a bare vector reaches. `v/|v|` is the meaning in closed form and
`squared` exists, so P has one kernel fewer; a frame steps only because its polar factor
has no cheap closed form. Close: I would not object to S for the typed images.

**K: keep the measurement, drop the factor.** It puts a 16u jump along every line at
each squaring (the 8.1u row) and still decides on a rounding size. Loses on both.

**T: today.** The rescale is correct arithmetic. It loses because the factor is what PR
8299's sentence names, and for what hangs on it: restated spans and chart images,
dropped and re-derived rows, removed joints, and a refusal to move a valid body.

**C: store every image as computed.** The length walks to 477u in 10,000 moves, and
every reader that reads the direction as unit inherits it. "A stored frame" already
rejects this for a product.

## Each type the signatures admit

- `f64`: the rounding of one unit vector, within 2u of unit length.
- A dual over `f64`: the same in its value; the tangent is the quotient rule's.
- `Interval`, and duals or forms over it: an enclosure of one unit vector per point its
  inputs enclose. Images are kept, so no width is added.

## Ratified text

- **Add** one bullet to `crates/geom-core/README.md`, "Float rounding", beside "A stored
  frame": items 1 to 4, with the normalization and the exact arm as current means.
  Nothing ratified is retired: neither that README nor `DESIGN.md` mentions the rescale.
- "A stored frame" says a product "takes one step"; under P a direction is stored "over
  its length". I would word both as one principle (a rounding mint stores the nearest
  thing of the kind it means), each formula its current means.
- **Provenance not checked.** The checkout is shallow, so `git log -S` puts
  `map_carrier_stretched` and `SQUARING_REACH` at a graft. I assumed both are agent text
  never put to Ev.

## Confidence

- The parameter is kept and the factor goes: **sure**.
- The meaning `v/|v|` and its `Interval` reading: **sure**; the crossing already does it.
- Normalize over one step (P over S): **likely**. They differ in robustness and kernel
  count, not in numbers.
- Deleting `checked`, `held` and `stated` outright: **likely**. A caller at an enclosure
  scalar that moves from `checked` (kept) to a normalization widens its box by one
  interval quotient. I did not measure that. The alternative keeps `checked` at enclosure
  scalars only, on the caller's stated argument, as today.
- A direction needs the exact arm: **sure**. Without it a translation would move 6.1% of
  line directions.

## For the orchestrator

- Assumed: this lands under PR 9580's admission floor (32·u·D). A line direction's 2u of
  length over the box diagonal is inside it, and is the size of the direction's own
  component rounding, which is there already.
- Not run: any kernel test. The probes model `Mat3 · Vec3` and the charge in plain
  `f64`, not the crate's code.
- Off the question, not filed (I changed no tracker file): `carrier_at` is public with
  no caller; `RigidMotion::swing` trusts `(c, s)`.
- Rows that pin the removed behaviour and go red under P:
  `a_brick_moved_forty_times_keeps_its_lines_unit_and_on_their_vertices` (asserts some
  chain stretches a span), `an_image_past_its_rounding_is_squared_and_says_by_how_much`,
  `a_jogged_shared_row_line_is_restated`, and
  `a_rotation_squares_a_line_direction_how_often`, whose question goes.
