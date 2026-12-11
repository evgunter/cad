## For Ev

**Recommendation (likely): one rule for every product at a point scalar. Re-square by squaring about `w`: keep the product's third column's direction and rebuild the other two square to it, Gram–Schmidt from the axis. Drop the polar step.** The polar step was the re-squaring formula all three reports agreed in round 2, `M − ½·M·(MᵀM − I)`. The rule covers a carrier's frame moved by a motion (`carried_by`) and a product of two motions (`compose`) alike. The exact arm agreed in round 3 is unchanged: a product with a factor whose entries are each exactly 0 or ±1 is stored as computed. Products at an enclosure scalar are kept as computed.

**1. One rule or two, and what "share an axis" means.**
- **Under the stored frame's meaning, a shared stored `w` is an accident of bits.** A frame means the rotation nearest its three axes (its polar factor). That rotation's axis depends on the frame's `u` and `v` as well as its `w`. So a cylinder and its cap plane with the same stored `w` but different seams mean axes a rounding apart. (sure)
- **The kernel's fact is elsewhere.** DESIGN `[one-way.readings]`: "Coaxiality is one `Axis` read twice, directly or as projections of one construction". That fact is held by the construction, proved structurally at the symbolic tier, and kept in coincidence records. At `f64` the shared `w` is the shadow of that construction: the same unit vector, stored twice.
- **The shadow is still worth keeping, at no cost.** Squaring about `w` makes the moved `w` a function of the motion and the old `w` alone. So two frames that stored one `w` store one `w` after any common move, by construction and with nothing read. The other report's measurement is 4,000 of 4,000 pairs this way, against 370 under the polar step.
- **This does not favour `w` arbitrarily.** `w` is already the column the kernel keeps throughout: the aim mints store the aim as `w` verbatim, the squaring mints keep `w` bit for bit, `spun_onto` keeps `w`, and a carrier's frame is built from its axis and a seam reference (`geom::Frame`).
- **What I give up.** In round 2 I preferred the polar step because it does not change the rotation over the reals. Squaring about `w` moves the rotation by about the product's own rounding, a few roundoffs. Under `[simple.conditioned]` that is rounding, and a product's arithmetic already perturbs the rotation by that much.
- **Measured bounds** (the other reports, on the crate and in a model): chains of 10,000 products stay within 0.2 to 1.8 roundoffs. Translating a frame and re-squaring leaves `w` shared 4,000 of 4,000 times. Neither step is a fixed point of its own output, which the exact arm already handles.
- **Why one rule and not two** (polar for `compose`, about `w` for `carried_by`):
- Squaring about `w` meets both needs: it bounds the drift of a chain of motions as well as the polar step does, and it also keeps shared axes.
- Two rules would be two kernels, and a motion's frame and a carrier's frame are one type, so which rule applies would hang on the method name.
- One rule is one kernel, the same as the squaring the unit in flight is building (`squared_about`, in cross-product form).
- The defensible alternative is the two-rule state one other report proposes. It is coherent; it costs a second kernel and gains only invariance of the rotation over the reals for motion products, which no reader uses. (likely)

**2. What reads a shared axis.**
- **By bits: no production reader.** `UnitVec3::is_exactly` has two non-test callers, `sweep` `skin` (its still step) and `topo` `injective` (`stated_parallel`), and both read line directions, not frame axes. (sure, by search)
- **By value: the pair pose reading** (`[one-way.readings]`: coaxial, parallel axes, coincident). It decides at the run's angular band, ε over the lever arm. The structural question (is the Zero structural) is decided at the symbolic tier, where products are kept as computed, so no re-squaring touches the expressions it reads.
- **After a general move, under my state.** Two carriers that shared `w` still store one `w`, so the pose margin between their axes is exactly zero at every ε.
- **Under the polar step instead:**
- The margin becomes a few roundoffs times the lever.
- That is decided Zero for ε from about 1e-12 m upward.
- Near the smallest ε K = 10 admits (2e-13 m) it lands in the band and is refused. That is the other report's arithmetic from its measured 4-roundoff move; I did not run a pose reading.

So the difference is read only at the smallest admitted ε. There, squaring about `w` keeps a construction's coaxiality decidable after a move, and the polar step can refuse it. (likely)

**3. What else changes in my round-3 state.**
- **Only the re-squaring formula changes, from the polar step to squaring about `w`.** Everything else holds:
- columns stored, meaning their polar factor;
- no production door from twelve numbers;
- STEP builds every placement by `build_axes`, with no re-mint report;
- editor and viewer frames are `RigidMotion<f64>`, and layouts store origin, axis and reference;
- the exact arm;
- products kept at enclosure scalars;
- ASSEMBLY.md A6 re-worded.
- **Which mints square, under the rule.**
- `compose`, `carried_by`, `spun_about`, `spun_onto` and `turned_onto` square about their result's `w`, outside the exact arm.
- `inverse`, `translated`, `with_origin`, `standing_at` and the signed permutations do no rounding and never square.
- **Ratified text:** none of yours changes. The neighbouring answer, that a frame means its polar factor, stands. The `Interval` lift still encloses the polar factor.

**Confidence.**
- One rule, squaring about `w`: likely.
- That a shared stored `w` is not, under the meaning, a fact the kernel holds: sure.
- That no reader compares frame axes by bits: sure, by search.
- That the polar step would refuse coaxiality at the least ε: likely, from arithmetic, not run.

## For the orchestrator

- **What moved me.**
- The other report's shared-`w` measurement (370 of 4,000 under the polar step).
- Its own retraction of "a product has no reason to favour `w`". The kernel's mints already make `w` the kept column, which I had argued for in round 1 and gave up in round 2 on the polar step's invariance over the reals.
- **What did not move me.**
- Splitting into two rules. The one-rule state has every property either split rule has, and uses one kernel.
- The other arm report's measurement and the earlier rounds give no case where the polar step's invariance over the reals is read.
- **An open edge for a later question; not recommended here, unsure.** For a carrier, the meaning could be stated as "the axis `w/|w|`, with the seam squared to it" instead of the polar factor. Then a shared stored `w` would be an exact shared axis in the reals too, and the `Interval` lift would enclose that rotation instead of the polar one. That reopens the neighbouring settled answer, so I raise it as a question rather than a change. It would also bear on the open issue `a-stored-frame-reads-as-two-curves-a-rounding-of-the-size-apart`.
- **Not run this round.** I took the measured figures from the other reports' crate probes; nothing was built, no worktree was made, and `/home/user/cad` is untouched.
- **Unchecked:**
- whether carriers share `w` bit for bit after the sweep and boolean doors (the other report inferred it from the mints' contracts);
- the exact read at `Dual<f64>`.
- **For the build lane.**
- One squaring kernel, shared with the cross-product squaring unit.
- A row that a cylinder and its cap, moved by a general turn, keep one stored `w`.
- A row that `compose(translation(t), f)` keeps `f`'s axes bit for bit.
