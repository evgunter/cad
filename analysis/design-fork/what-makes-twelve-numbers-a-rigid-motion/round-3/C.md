## For Ev

**Recommendation (likely).** A pure translation leaves a frame's stored axes exactly as they are. A product one of whose factors is a written turn is stored as computed and is not stepped. I keep the exact arm. The other reports give no reader that breaks without it, and I looked harder and found none either. I keep it because of what the step is for, and because a new measurement shows that the step, repeated, is not always harmless.

Terms:
- **u**: one rounding unit of `f64`, 1.1e-16.
- **Step**: the polar step `M − ½·M·(MᵀM − I)`, which all three reports apply to a product of two general frames.
- **Written turn**: a turn whose nine entries are each exactly 0 or ±1. The identity (so every pure translation) and quarter and half turns about the axes are written turns.
- **General frame**: any other frame, for example a tilted face's.
- **ε, K**: the run's band. A length within ε is zero; past K·ε it is apart.

### 1. What moved me, and whether my argument is answered

- **Moved me: there is no reader to point at.** The report that steps every product says it found no production reader of a frame's axes by their bits. That is right for decisions. DESIGN's own rule says there can be none: `[one-way.readings]` exempts "identity of stored bits on which no topology decision depends". So I cannot rest the arm on something that would fail, and I do not.
- **Did not move me: "an exact frame is a fixed point of the step".** That is true, and it covers a product of two written turns. The case in dispute is a written turn times a general frame, where the result is a general frame, and the step moves a general frame. That report concedes the move ("moves a last bit") and calls it rounding. So my measurement is accepted there and judged harmless; it is not answered.
- **Did not move me: the ground the third report gives for the arm.** It cites DESIGN's sentence that a certificate is read "wherever that support is bit-identical". A translated body's support is never bit-identical, because its origins moved. The same sentence covers a move separately: "a finished body moved by an isometry stays finished". The arm is right, but not for that reason. (likely)

### 2. The final state on this point

**A pure translation of a general frame does nothing to its stored axes.** Only the origin changes. The same holds for the identity and for a quarter or half turn about an axis: the entries are moved and negated, never recomputed.
- This is what main does today. Over 4,000 general frames, `translation.compose(f)`, `f.compose(translation)`, `f.carried_by(translation)` and the identity on either side all kept the axes, 4,000 of 4,000.
- The named mints agree with the general door today: `f.translated(v)` equals `translation(v).compose(f)`, and `f.quarter_turned()` equals `f.compose(quarter turn)`, 4,000 of 4,000 each.
- The arm is chosen by an exact read of a factor's nine entries. At a point scalar that carries a tangent, the read is of the value parts (unsure; not built).

**What reads the difference: no decision at any ordinary band.** What I found that does read stored bits:
- **The enclosure lane.** `map_scalar` to `Interval` reads the rotation nearest the stored axes. Of 1,944 frames a stepped translation moved, the enclosures before and after are disjoint in 148 (7.6%). In those the kernel's exact lane holds that a translation turned the frame.
- **Pose readings at the smallest admitted band** (computed, not run).
- One stepped translation moves an entry by up to 4u, which is 4.4e-13 m over the 1 km box.
- The least ε at K = 10 is 1.97e-13 m. The origin's own rounding stays under 1e-13 m.
- So at that ε a translated copy's face can land past ε from where it stood, undecided where it was coincident. With kept axes it cannot. From ε = 1e-12 upward nothing reads it.
- **Fast paths and structure, deciding no topology.**
- `sweep` `skin`'s still step and `topo` `injective`'s `stated_parallel` both read line directions, not frame axes.
- The editor's `Frame::is_identity_bits` marks an identity by its bits.
- The mate coset's equality is documented as for tests and diagnostics only.

**What the step does when repeated.** This is new. Applying a stepped translation over and over to one frame:

| Outcome | Sample of 300, to 1,000,000 translations | Sample of 3,000, to 200,000 |
|---|---|---|
| Moved by the first translation | 290 (97%) | not counted |
| Settles at a fixed point (within 100) | 253 | 2,376 |
| Never settles, cycles near the start | 46, within 3u | 624, within 6u |
| Never settles, drifts steadily | 1 | 0 |

- The one drifting frame is 24u from its start after 100,000 translations and 244u after 1,000,000. It stays within 1.5u of a rotation throughout, so it is turning, at a steady rate.
- That is 1 frame in 3,300, and 244u is 2.7e-11 m over the box. It is small and rare, but it is unbounded, and it is a rotation produced by moves that do not rotate.

**The defensible alternative.** Step every product, with no arm. `compose` then has one rule and no read of values. The cost is everything above:
- the identity is not an identity for 97% of frames;
- two spellings of one move store two frames;
- a translation turns a frame by a last place, and for a rare frame keeps turning.

If you weigh a branch-free `compose` above those, that state is coherent, and nothing at ε ≥ 1e-12 decides differently under it.

### 3. The question beneath

**It is a different question: what is the step for?** (likely) The stated question is whether `compose` should know a factor's form. But all three reports already leave some mints unstepped: `inverse` (a transpose), `translated`, `quarter_turned`, `half_turned`, `with_signed_axes`.
- The step would move those results too, since a general frame is not its fixed point.
- They are left alone on one ground: they move entries around and round nothing.

So all three reports already hold the rule "a mint steps where its arithmetic can add stretch, and nowhere else". A product with a written turn is the same operation as those named mints. The measurement above shows they are one frame today.

So the real difference is whether that rule is keyed on the operation or on the method name. Keyed on the name, one exact move stores two different frames depending on how the caller spelled it. Production spells it through `compose` constantly: the mate solver builds `translation(shift).compose(turn)`, and a turn about a point is written as translate, turn, translate back. I answer: keyed on the operation. The step repays rounding, and where nothing rounded there is nothing to repay.

### A second result from the same probe, outside this one difference

**The agreed step breaks a shared axis; squaring about `w` keeps it.** (unsure what to do with this) Take two frames that share their `w` bit for bit, as a cylinder and its cap plane do at construction. Over 4,000 such pairs moved by a general turn:

| Rule for the product | Pairs still sharing `w` afterwards |
|---|---|
| Bare product (main today, within its charge) | 4,000 |
| Squared about `w` (Gram–Schmidt) | 4,000 |
| Polar step | 370 (9%) |

- No decision reads this at ordinary bands, for the same reason as above. At the smallest admitted ε it turns an exact zero (a cap square to its axis) into a value of a few u levered over the box.
- In round 2 I argued that a product "has no reason to favour `w`". For a carrier's frame it has one: `w` is the axis or normal that neighbouring carriers share. The measurement undercuts my argument.
- I would now square a carrier's moved frame (`carried_by`) about its `w`, and keep the polar step for a product of two motions (`compose`). Whether that is worth two rules is your call.

### Ratified text

- None changes on this point. `[one-way.readings]`' exemption and `[simple.conditioned]` stand as written.
- The editor's placement rule, "A BIT-exact identity is a fast path, and only a bit-exact one may be", is the same rule already stated for the identity alone. I did not check who wrote it.

### Confidence

- The arm, and that a translation leaves the axes alone: likely.
- That no decision reads the difference at ε ≥ 1e-12: likely. This is from a search of the code and DESIGN's rule; no pose reading was run.
- The measurements: sure for the samples stated. The drift is one frame in 3,300.
- The shared-axis result is measured. What to do about it is unsure.

## For the orchestrator

- **Method.**
- A detached worktree of `origin/main` at `4367ae7298`, with one in-crate test module in `geom-core`, in that worktree only.
- Built through `local-scripts/with-build-slot.sh`. Six probe tests passed.
- The worktree, target directory and scratch directory are removed, `git worktree prune` is run, and `/home/user/cad` has a clean `git status`. Nothing of mine is running.
- **What "the step" is in the probe.** It is my plain spelling, `M − ½·M·(MᵀM − I)` with the Gram entries as `f64` dots, applied to the crate's `Mat3` product. A different spelling may change the rates and whether a drifting frame exists; it will not make the step a fixed point.
- **What "today" is.** The crate's own `RigidMotion::compose`, `carried_by`, `translated` and `quarter_turned`, compared by value, so `+0` and `−0` agree. `translated`'s doc notes that the product through `compose` can change a zero's sign.
- **Figures not in the tables.**
- After one translation, the largest move of an entry is 4.00u.
- Frames at a fixed point: 10 of 300 before any step, 243 after 10 translations, 253 after 100, and no more up to 1,000,000.
- The drifting frame's distance from its start: 1.0u at 1,000; 2.5u at 10,000; 24.5u at 100,000; 48.9u at 200,000; 122.2u at 500,000; 244.2u at 1,000,000.
- Shared `w` after a pure translation: 515 of 4,000 with the polar step, 4,000 of 4,000 with Gram–Schmidt.
- **Where the exact read already lives on main.**
- `editor-core` `placement`: `Motion::Identity` is marked from `Frame::is_identity_bits`, and `Frame::compose` returns the other operand verbatim. Its doc says this is what makes the split/inline round trip exact.
- `viewer` `display` and `session` skip the kernel map for a bit-identity frame.
- `sweep` `skin` skips its `compose` on a still step ("the identity with no rounding").

Once the placement `Frame` holds a `RigidMotion<f64>`, the kernel arm is the one home of that rule, and `Motion` goes.
- **Production sites that pass a written turn through `compose`.**
- `editor-core` `mate/value`: `RigidMotion::translation(shift).compose(turn)`, and the translate, turn, translate-back spelling.
- `eval/anchor` `lifted`: `on.compose(lift)`.
- `eval/wire/pose`.
- Every body moved by a translation reaches carrier frames through `geom::Frame::moved`, which calls `carried_by`.
- **Not checked.**
- No pose reading was run at the least ε; the band consequence is arithmetic from the measured 4u.
- How the read should be spelled at `Dual<f64>`. `UnitVec3::is_exactly`'s doc says an exact read exists only at `f64`; the arm needs the value part alone.
- Whether carriers really share `w` bit for bit after the sweep and boolean doors. I inferred it from the mints' "kept bit for bit" contracts and did not trace a body.
- The provenance of the editor's exactness rule.
- **For the build lane, whichever way it goes.**
- Rows that assert a moved cylinder's cap normal equals its axis by bits will flip under the polar step.
- `compose_is_the_affine_product_bit_for_bit` holds only on the exact arm.
- If `carried_by` squares about `w`, it shares `squared_about`'s kernel with the unit in flight, and `compose` alone uses the polar step.
- **The shared-axis result touches a point the three reports had agreed.** I raise it because the probe showed it. It needs its own weighing; it is not a late change to the round-2 state.
- I read no `analysis/*` or `oneround/reposing-census` branch, and no brief or round directory other than the one given.
