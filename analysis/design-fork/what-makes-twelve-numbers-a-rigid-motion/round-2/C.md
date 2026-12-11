## For Ev

**Recommendation (likely).** Nothing takes twelve numbers. A frame stays three stored axes. A product of motions is re-squared by one polar step every time, except where the product is exact, and there it is kept. I measured the disputed points on the crate. I drop the door I proposed first, and I keep two things neither other report holds: columns over a quaternion, and the exact arm.

Terms used below:
- **u**: one rounding unit of `f64`, 1.1e-16.
- **Stretch**: how far a 3×3 is from a rotation (half the size of `MᵀM − I`), in u.
- **Polar factor**: the rotation nearest a matrix.
- **Polar step**: `M − ½·M·(MᵀM − I)`. It brings a near-rotation to about 1u of its polar factor without changing which rotation that is.
- **Gram–Schmidt about `w`**: keep the third axis and rebuild the other two perpendicular to it.
- **Written turn**: a turn whose nine entries are each exactly 0 or ±1. The identity (a pure translation) and quarter and half turns about the axes are written turns.
- **ε, K**: the run's band. A length within ε is zero; past K·ε it is apart; between the two, nothing is decided.

### The final state, on the five points

1. **Stored: the three axes, as today** (likely). A frame means the polar factor of its axes, as the neighbouring fork agreed.
2. **No door from twelve numbers** (likely).
 - `check_rigid`, `charged_margins`, `within_rounding`, `margin_finite` and `FrameFault::NotRigid` go.
 - The editor's placement `Frame` holds a `RigidMotion<f64>`, and gestures mint it.
 - The viewer's layout file stores origin, axis and reference, and loading rebuilds the frame by `from_axis_and_reference`.
 - Suites mint their frames.
 - If a format that carries a matrix ever arrives, its door stores the nearest rotation and decides the stretch. Which band it decides at is then your choice; the measurements below bear on it.
3. **Products** (likely).
 - At a point scalar, `compose`, `carried_by`, `spun_about`, `spun_onto` and `turned_onto` apply one polar step unconditionally. Nothing is measured and nothing is poisoned.
 - The exception is a product one of whose factors is a written turn. That product is exact (each entry is another entry, signed), so it is stored as computed. The arm is chosen by an exact read of the factor's entries, the kind of selection `aimed` already makes.
 - At an enclosure scalar the product is kept.
 - Rodrigues, the aim mints, `inverse` and the signed permutations store their formula's result.
 - `reflected_by` takes a typed reflection, not a raw `Affine3`.
4. **STEP** (likely). Every placement is minted by `build_axes`. The bits-kept fast path and `PlacementReMinted` go. ISO 10303-42 makes projecting the reference the meaning of the fields, so nothing was moved and there is nothing to report. If you want writer sloppiness flagged anyway, decide the move, which is a length, at the band.
5. **A6 and who holds a matrix** (likely). `editor-core/ASSEMBLY.md` A6 becomes the sentence one of the other reports wrote: "A placement frame is a rigid motion, handed in as a construction; a mirror, scale or shear has no spelling." Nobody in production then holds a matrix from outside:
 - the layout's numbers are the viewer's own, stored as a construction;
 - `display::rigid_of` goes, because the frame it re-squares is already a motion.

### What I measured

All runs are on the crate at `origin/main`, with its own `Mat3`, `RigidMotion`, `Interval` and symbolic prover.

| Question in dispute | Result |
|---|---|
| Does a door deciding at the run's band, levered over the 1 km box, refuse honest rotations? | Yes at small ε, no at large ε. At the smallest ε that K = 10 admits (1.97e-13 m), 28.7% of single axis-angle rotations and 85.6% of products of three land past ε and are undecided. At ε = 1e-9 none are. |
| Does the same door at K·ε refuse any? | None, at every ε tried. The worst honest displacement is 1.38e-12 m against a least K·ε of 1.97e-12 m. |
| How does a chain of 10,000 products grow? | Bare product: 8,031u. Polar step each time: 0.5 to 0.9u. Gram–Schmidt each time: 0.2 to 1.8u. |
| Does "re-square every time" leave an exact product alone? | No. Translating a general frame gives that frame's bits exactly, and re-squaring then moves a last place in 97% of frames (polar step) or 99% (Gram–Schmidt). Neither step is a fixed point of itself: applied to its own output, the polar step moves 86% and Gram–Schmidt 45%. |
| How much wider is an `Interval` frame built from a quaternion? | Aimed frame over a box of directions: ×2.6. Product of two: ×1.8. Rotation over a wide angle: ×1.1. At stated points: ×2.5 to ×4.6. |
| Does a quaternion lose the symbolic lane's proofs? | No. Every identity I tried proves under both forms. |

### What moved me

- **"No door at all."** My first report kept a door that stored the nearest rotation and decided the stretch at K·ε. The other report is right that main has no production subject for it:
- STEP's fields are a construction;
- the editor's check throws its answer away, on a display frame that evaluation never reads.

The measurement says my band would not have refused honest rotations, but a door nobody needs should not exist. I drop it.
- **STEP's report.** The same function's doc says `build_axes` "is what the fields mean, not a heal". A report that something moved contradicts that. I drop the report.
- **The quaternion's symbolic cost.** I claimed in my first report that it would lose provability. That was wrong, by measurement. I withdraw it.

### What did not move me

- **The quaternion as the stored form.**
- *Width.* Its enclosures are wider on every frame placed by a direction, which is every plane and cylinder. The kernel's own tie-break between two spellings of one quantity (W1) prefers the narrower enclosure and the spelling that is the quantity's definition. An aimed frame's axis is, by definition, the direction it was given.
- *The f64 and Interval readings.* It does not close the gap between them, a rounding of the part's size. With cached columns, the `f64` lane reads a rounding of `R(q)` while the `Interval` lane encloses `R(q)`. What it changes is the gap's name: one formula's evaluation rounding, where today it is a stored defect. That is cleaner, but the issue that measured the gap found no decision that differs.
- *Chains.* It bounds a chain no better than columns with a polar step (under 1u at 10,000 either way).
- *What it does give.* A mirror or shear has no representation, and a translation is exact with no special arm. Points 2 and 3 give both with columns.
- This is a width cost I measured against a conceptual gain, so it is likely, not sure. My quaternion formulas were the ones the other report named, written plainly. A tuned spelling might narrow the gap.
- **A door at the run's band.** It is refused by the first row of the table. It works only for runs with ε well above 1e-12, and it would make a matrix's admission depend on the run.
- **Re-squaring with no exact arm.** Both other reports say a frame of 0 and ±1 comes out unchanged. That is true of such a frame alone, but not of its product with a general frame, which is the common case: translating a solid would rewrite the last place of every tilted face's axes although no rotation happened. I found no reader that this breaks. The two production readers of stored bits I found read line directions, not frame axes. So the arm rests on "an exact result is stored as it is", not on a known failure. If you would rather have no value-read at all, dropping the arm is defensible, and costs a last place per move.
- **Gram–Schmidt for products.** It gives the same bound, it is also not a fixed point, and it favours `w`, which a product has no reason to favour. It remains right where the aim is the meaning (STEP's axis, an aimed frame).

### Is my first argument answered by the others?

- **The door: yes.** It is answered by there being no caller. I also overstated the support for it. DESIGN gives K·ε as the size below which a stated input is "too close to a coincidence"; I found no native door that reads "within K·ε" as "accept as coincident". If a matrix door is ever built, that band is a choice for you, not an application of existing text.
- **Products: partly.** One of the other reports reaches the same polar step. Neither answers the exact arm; the fourth row of the table is new.

### Ratified text I would change

- **A6**, as in point 5. It is agent-written (PR 5607); your own ruling, that every pose is proper and a mirror is a construction, stays and becomes true by type.
- **The contracts of `check_rigid` and `measured_frame`** are agent text (PR 6717, PR 7349) with no comment of yours. Your only words here are the PR 6589 comment that admitting a nearly orthonormal matrix bit for bit "seems like a real problem". With no door, that problem has nowhere to occur.
- **"Float rounding" and DESIGN `[simple.conditioned]`** need no change.

### Confidence

- No door, and STEP always built: likely. That no production caller needs the door: sure.
- Columns over a quaternion: likely. The widths are measured; how to weigh them against the conceptual gain is a judgement.
- Polar step for products: likely. The exact arm: likely; it is the least settled piece.
- How the exact read behaves at a dual number over `f64`: unsure, not checked.

## For the orchestrator

- **Method.**
- A detached worktree of `origin/main` at `675b634c06`, with one test module added to `geom-core` in that worktree only.
- Built through `local-scripts/with-build-slot.sh`; four probe tests passed.
- The worktree and target directory are removed and `git worktree prune` is run. `/home/user/cad` has a clean `git status`. Nothing of mine is running.
- **Figures behind the table.**
- *Stretch.* Over 4,000 `RigidMotion::<f64>::rotation` turns the worst stretch is 7.94u for one rotation, 12.42u for a product of three, and 1.69u after one polar step.
- *Displacement over the 1,000 m lever.* The worst is 8.82e-13 m for one rotation and 1.38e-12 m for a product of three.
- *Share past ε:*

  | ε | One rotation | Product of three |
  |---|---|---|
  | 1.97e-13 (`eps_min(10)`) | 28.7% | 85.6% |
  | 5e-13 | 1.8% | 15.6% |
  | 1e-12 | 0% | 0.2% |
  | 1e-9 | 0% | 0% |

  The share past 10·ε is 0 at every one of these.
- *Chain stretch:*

  | Products | Bare | Polar step | Gram–Schmidt |
  |---|---|---|---|
  | 10 | 9.6u | 0.91u | 1.76u |
  | 100 | 80.9u | 0.90u | 0.90u |
  | 1,000 | 826u | 0.92u | 1.63u |
  | 10,000 | 8,031u | 0.53u | 0.18u |

- *Fixed point, over 4,000 products.* The polar step moves its own output in 3,456 (at most 2u); Gram–Schmidt moves its own in 1,808 (at most 4u). The two differ from each other by at most 4.25u on one product.
- *Translation then re-mint, over 4,000 fresh frames.* The polar step moves bits in 3,892 and Gram–Schmidt in 3,965. The product identity·f was asserted equal to f bit for bit. A quarter turn about z is kept exactly by both.
- *Interval width.* 500 samples at each of the widths 1e-12, 1e-9 and 1e-6, with the same ratios at each. The comparison is the mean widest entry of today's columns against columns derived from `q`. At zero width the ratios are ×4.6 for an aimed `w`, ×4.1 for an aimed `u`, ×2.5 for a rotation and ×3.0 for a product.
- *Symbolic.* `proves_zero` at the question's 64-term budget proved all of these under both forms: an aimed frame's `w` equals its direction, the derived `w` is unit, `u·w` is zero, a turn about z has `u.x = cos t`, and a turn then its reverse is the identity.
- **Corrections to my first report.**
- The symbolic objection to a quaternion is withdrawn.
- "K·ε is ratified vocabulary for accepting a matrix" was overstated.
- Its Python figures are superseded by the crate figures above. They agree in order of magnitude.
- **Arithmetic in the other reports, checked.**
- "An honest rotation lands between ε and K·ε at the least ε": confirmed, with 8.8e-13 m as the worst single rotation where that report estimated about 1.5e-12 m.
- "A band-levered door admits honest rotations": true only from about ε = 1e-12 upward.
- "A frame of 0 and ±1 comes out unchanged": true of the frame, false of its product with a general frame.
- **Not checked.**
- The per-read cost of a quaternion.
- Whether a tuned quaternion spelling narrows the width ratios.
- Whether any reader needs a product's bits or `spun_onto`'s `u` bit for bit. A grep of `.is_exactly(` in non-test code found only `sweep` `skin`'s still-step test and `topo` `injective`'s `stated_parallel`, both on line directions.
- Whether every editor gesture can mint a `RigidMotion` as a construction. `placement.rs` was read in round 1 and I believe so, but did not trace each gesture.
- W1's provenance.
- A typed translation mint, which touches only the origin, as an alternative to the exact read for the commonest case.
- **Off the question, same class, not filed.**
- The `UnitVec3::measured` / `kept_or_squared` / `through_isometry` family, and `topo::transform::map_carrier_stretched`, which reads the length it returns.
- `RigidMotion::square_to_rounding`'s 2⁻³⁰.
- The suites' door `admitted_for_a_suite` / `as_given`, the only reason `measured_frame`'s enclosure arm checks anything.
- **Rows that flip under this state.**
- The seven `transform_rigid_*` rows and Python's `not_rigid` tag.
- `sweep/tests/a_frame_within_its_rounding_is_kept_and_one_beyond_it_refuses.rs`.
- `topo/src/transform.rs`'s `a_brick_moved_by_a_motion_off_rigid_keeps_its_frames_and_its_ends`.
- `compose_is_the_affine_product_bit_for_bit`, which holds only on the exact arm.
- The STEP rows that read `PlacementReMinted`.
- **Order.** The polar-factor-meaning unit and the unit deleting `RigidMotion::rounding` land first or with this. The polar step should be one function, shared with `enclose_rotation`'s formula.
- I read no `analysis/*` or `oneround/reposing-census` branch, and no brief or round directory other than the two I was given.
