## For Ev

**Recommendation (likely): keep the exact arm, and let it follow from one rule: a product is re-squared exactly where its arithmetic rounded.** When one factor's linear part is a *written turn*, `compose` stores the product as computed. A written turn is a matrix whose nine entries are each exactly 0 or ±1: the identity, which every pure translation has, and the quarter and half turns about the axes. Every other product at a point scalar takes one *polar step*, `M − ½·M·(MᵀM − I)`, which brings a near-rotation to within about a roundoff of its rotation without changing which rotation that is. An enclosure scalar keeps its product as computed.

**What a pure translation does to a general frame's stored axes: nothing.** The axes come back bit for bit, and only the origin moves, by one rounded addition.

What reads the difference:
- **The kernel's own other spellings of the same motion** (sure). `RigidMotion::translated`, `with_origin` and `standing_at` already keep a frame's axes bit for bit. Without the arm, `compose(translation(t), f)` and `f.translated(t)` would store two different frames for one motion, a last place apart. That is two descriptions of one thing disagreeing.
- The other report that has the arm measured on the crate that stepping after a translation moves a last place in 97% of general frames.
- The step is also not a fixed point of its own output (86% moved), so moving a part away and back, or applying an identity placement repeatedly, would wander the axes within a few roundoffs instead of leaving them alone.
- **The editor's split/inline round trip** (likely). `editor-core` `placement.rs`, "Exactness", says the offsets a split moves "compose back with zero arithmetic, so D-4's bit-level volume identity never meets a rounding step". `fixture::round_trip` holds a split then an inline to one document. Once the placement frame is a `RigidMotion<f64>`, which all three reports now agree on, that promise holds only if composing with the identity, or with a translation, keeps the operand's axes.
- **No geometric decision** (likely). Every decision reads axes at a band, where a last place is nothing. I found no production code that compares frame axes by their bits.
- So the arm is not there to avert a wrong verdict. It is there so that one motion has one stored frame, and so that the editor's stated round trip stays true.

**The question beneath the difference** (likely). It is not "should `compose` know a factor's form". It is: **what is the step for, and so when does it run?**
- The step exists to absorb the rounding a product adds, so that a chain cannot drift. It is the re-posing of a product that rounds.
- A product with a written-turn factor adds no rounding: each entry of the result is an entry of the other factor, perhaps negated. There is nothing for the step to absorb.
- Stepping it anyway does not make anything more rigid. The other factor is already within its own mint's bound, so the step only rewrites a result that was exact.
- So the trigger is a fact about the arithmetic, "this product rounded", and the exact read of the factor's entries is how `compose` knows which arithmetic it ran. It selects a formula the way `aimed` selects its arm; it decides nothing about geometry and reads no rounding bound.
- Stated this way, the arm is no special case. It is the rule's other half: **a stored result is either exactly the construction or the construction re-posed to a rotation, never a re-posing of an exact result.**

**Why not the alternatives.**
- **Step unconditionally.** The argument that an exact frame is a fixed point of the step is true of the frame alone, but false of its product with a general frame, which is the common case (moving a solid). It leaves `compose` and `translated` disagreeing, and it makes the editor's round-trip promise false. Its one gain, that `compose` never reads entries, is small. (likely)
- **Carry the form as a flag set by the mints.** This would avoid reading entries, but the flag and the entries would then be kept in step by hand. A written turn is recognisable from its own entries, exactly, so derive it. (likely)
- **Make callers name the exact mint** (`translated`, `with_signed_axes`) and let `compose` always step. Identities arrive as values (`RigidMotion::identity()` defaults, unmated poses, placement chains in `Framed`), not as named calls, so the disagreement between the two spellings would return wherever a value happens to be the identity. Named mints stay as sugar, and the arm keeps `compose` consistent with them. (likely)

**The whole state, unchanged from round 2 apart from this point.**
- Frames are stored as three axes, meaning the rotation nearest them.
- No production door takes twelve numbers: `check_rigid`, its margin helpers, the √ε poison arm and `FrameFault::NotRigid` go.
- STEP always builds by `build_axes`, and `PlacementReMinted` goes.
- The editor's and viewer's frames are `RigidMotion<f64>`, and a layout file stores origin, axis and reference.
- The ASSEMBLY.md A6 re-wording ("a placement frame is a rigid motion, handed in as a construction; a mirror, scale or shear has no spelling").
- `measured_frame`'s measure goes. Products step, except on the exact arm.
- No ratified text of yours changes. The contracts being replaced are agent text (PRs 5607, 6717, 7349).

**Confidence.**
- Keeping the arm: likely.
- That a translation leaves the axes bit for bit under it: sure, by form.
- The editor round trip as a reader: likely. Its promise is stated in `placement.rs`; I did not trace whether the D-4 path reaches a frame's axes once the frame is a motion.
- That no geometric decision reads axis bits: likely, by search.

## For the orchestrator

- **What moved me.**
- The other arm-keeping report's crate measurements: 97% of frames moved by translate-then-step, and 86% non-idempotence. They turn my round-2 argument, which was about certificates carried where a support is bit-identical, into a measured fact.
- Its candour that it found no reader that breaks. That made me look for the actual reader.
- **What did not move me.**
- The no-arm report's fixed-point argument. It holds for written turns alone, not for a written turn times a general frame.
- **Is my round-2 argument answered?** Partly.
- My certificate reason (DESIGN's at-rest row carries certificates "wherever that support is bit-identical") is weak for a translation: the origin changes anyway, so the support is not bit-identical regardless, and the moved door carries the verdict by isometry.
- I replace it with the two readers above: agreement with `translated` and `with_origin`, and the editor's split/inline exactness promise.
- **Checked by reading only, at `origin/main` `863b3823a0`.** Nothing was built or run this round. No worktree or scratch files are left.
- A search found no production frame-axis bit comparison; the `bit_eq`s that exist are editor document and mate types.
- `editor-core/src/placement.rs` "Exactness" names the D-4 round trip, and `editor-core/tests/fixture/mod.rs` `round_trip` is its comparator.
- **Not checked.**
- Whether D-4's split path actually composes a frame through `RigidMotion::compose` once `placement::Frame` becomes a motion. If it uses `translated` or `Option` for the identity throughout, that reader falls away, and the agreement argument stands alone.
- How the exact read behaves at a dual over `f64`. It should read the value channel's bits and require a zero tangent; unverified.
- **For the build lane.**
- The arm is one function, "linear part is a signed permutation, read exactly", shared by `compose`, `carried_by` and `spun_onto`.
- Add a row that `compose(translation(t), f)` stores `f`'s axes bit for bit and agrees with `f.translated(t)`.
