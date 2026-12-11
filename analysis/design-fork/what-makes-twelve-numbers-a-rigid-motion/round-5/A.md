## For Ev

**Recommendation (likely): one rule, the polar step, `M − ½·M·(MᵀM − I)`.** It applies to a carrier's frame moved by a motion (`carried_by`) and to a product of two motions (`compose`) alike. The exact arm from round 3 stays: a product with a factor whose entries are each exactly 0 or ±1 is stored as computed. Products at an enclosure scalar are kept as computed. I withdraw my round-4 choice of squaring about `w`, which keeps the third axis and rebuilds the other two square to it. All three reports now hold the same final state.

**1. What moved me, and whether my round-4 argument is answered: it is.**
- **"At no cost" was wrong.** The other report measured on the crate what squaring about `w` does to a frame's meaning. A frame means the rotation nearest its three stored axes, so its *meant axis* is that rotation's third column.
- Squaring about `w` moves each frame's meant axis by a median of 0.61 roundoffs and up to 4.25. The polar step moves it by a median of 0.00 and at most 1.68. (One roundoff, u, is 1.1e-16.)
- So squaring about `w` keeps two frames' stored `w` equal by changing what each frame means. The polar step leaves the meaning where it was and makes the stored axes say it.
- **A shared stored `w` was never a shared axis under the settled meaning.** Before any move, 4,000 pairs with bit-identical `w` and different seams already have meant axes a median 0.56u apart, worst 57u. In 37% of them the `Interval` lane's enclosures of the two axes are disjoint. My round-4 claim that equal bits are the `f64` shadow of a shared construction holds only until the meaning is read.
- **It protects only an axis held in the `w` slot.** In the other report's extrude-like set, a flat wall that holds the station's axis as its `v` kept it after one general move in 44 of 4,000 frames under squaring about `w`, and in 871 under the polar step.
- **The agreed rule steps `spun_onto` anyway.** A cylinder spun off its station already differs from the cap's stored `w` from birth in 3,348 of 4,000 cases. Keeping `w` would need further exemptions.
- **Origins drift apart under every rule, by more.** After 10,000 moves of a body 500 m out, the second origin is 3.1e-12 m off the shared axis line, against an axis drift of 4.9e-13 m under the polar step. Squaring about `w` would remove the smaller of two drifts of one kind.
- **My other round-4 ground was that the kernel's mints keep `w`.** That is true at the mint and stops being true at the first general product, under the meaning as settled. It does not survive.

**A reader at the least admitted ε**, by numbers I can stand behind:
- The readers are the parallelism readings at the run's band: `geom_brep::directions_parallel` (callers `plane_plane_section`, `carrier_pose`, the boolean's `vtxfac`, `eval::measure`) and `dihedral::normals_alignment`. They form the sine between two stored axes, lever it over the caller's arm, and decide it at ε.
- No reader compares frame axes by their bits. The two bit readers on main, `sweep` `skin` and `topo` `injective`'s `stated_parallel`, read line directions.
- After one general move under the polar step, the stored sine of a formerly shared pair is a median 0.67u (measured on the crate).
- The least admitted ε is `EPS_MIN` = 16u · 1000 m / 9 ≈ 1.97e-13 m. Levered over the whole 1 km box, a sine past about 1.8u is no longer within ε.
- So at the least ε, over the whole box, most moved pairs still read parallel. The tail does not: the pairs whose meant axes were already up to 57u apart before the move, and the far end of the chain figures (a median 47u after 10,000 moves).
- Those tail pairs differ in meaning, not just in bits. Squaring about `w` would hide that difference in the `f64` lane while the `Interval` lane still sees it.
- From ε ≈ 1e-12 m upward, or over any arm shorter than the box, nothing decides differently under either rule.

This is arithmetic on measured sines; no pose reading was run. (likely)

**2. The final state, and its coupling to the meaning.**
- **The rule.** At a point scalar every product re-squares by the polar step: `compose`, `carried_by`, `spun_about`, `spun_onto`, `turned_onto`, and `reflected_by` (which takes a typed reflection).
- The exception is the exact arm, a factor whose entries are exactly 0 or ±1, read off those entries.
- `inverse`, `translated`, `with_origin`, `standing_at` and the signed permutations round nothing and never step.
- At an enclosure scalar every product is kept as computed.
- Nothing is measured, charged or poisoned.
- **It is coupled to the meaning** (sure).
- The polar step leaves a matrix's nearest rotation unchanged over the reals, so it is the re-squaring that keeps a frame meaning the rotation nearest its three axes.
- If a frame instead meant "the stored `w` is the axis and the seam is squared to it", squaring about `w` would be the matching rule, applied everywhere under one rule. The `Interval` lift (`enclose_rotation`) would then have to enclose that rotation instead.
- Change one and the other changes with it. A state that squares about `w` while keeping the polar meaning moves every re-squared frame's meaning by up to a few roundoffs and gains nothing the meaning holds.
- **A shared axis as a fact.** It is held where the kernel already holds it:
- by construction ("one `Axis` read twice", `[one-way.readings]`), kept as one expression at the symbolic and enclosure scalars, where products are not re-squared;
- by the body's topology and coincidence records.

It is decided at the band, never by equal stored bits.
- **The rest of the state is unchanged.**
- Columns are stored, meaning their polar factor.
- No production door takes twelve numbers: `check_rigid`, its margin helpers and `FrameFault::NotRigid` go.
- STEP builds every placement by `build_axes`, with no re-mint report.
- Editor and viewer frames are `RigidMotion<f64>`, and a layout stores origin, axis and reference.
- `ASSEMBLY.md` A6 is re-worded.
- No ratified text of yours changes. The texts replaced are agent text (PRs 5607, 6717, 7349).

**3. The split.** None remains: all three reports hold this state. Should you prefer a shared stored axis kept exact at `f64`, the coherent alternative is the one above:
- **What it makes true:** frames mean "`w` first", and every product squares about `w`. Axes held in the `w` slot stay bit-shared through any number of moves.
- **What it costs:**
- it reverses this week's neighbouring answer and the `Interval` polar lift;
- each re-squaring moves a frame's meaning by a few roundoffs relative to today's meaning;
- an axis held in another slot (a flat wall's `v`) is not protected;
- it privileges `w` in products of motions that have no axis.

I do not recommend it.

**Confidence.**
- One rule, the polar step: likely.
- The coupling to the meaning: sure.
- That no reader decides differently from ε ≈ 1e-12 m upward: likely, from measured sines and arithmetic.
- That the least-ε differences are confined to pairs already apart in meaning or at long chain lengths: likely.

## For the orchestrator

- **What moved me:** all of the other report's round-4 crate figures (meant axes before any move, meaning moved by each rule, the flat wall, `spun_onto` under the agreed rule, origin against axis drift). The other polar-step report's one-rule argument, that `carried_by` and `compose` are one product, is consistent with them.
- **What I did not adopt:** the other polar-step report's proposed sentence, "no reader treats equal stored bits of frame axes as a geometric fact". `[one-way.readings]`' exemption already says it, so no new text is needed.
- **Not run by me this round:** every figure is the other reports' measurement on the crate, plus arithmetic from `EPS_MIN`, `SHORT_CHAIN_ULPS` and `SESSION_BOX_EXTENT`. I made no worktree and no build. `/home/user/cad` is untouched by me. The other report notes two `work/oneround/` files there that are not its own, and they are not mine either.
- **For the build lane:**
- One function serves the polar step and the exact arm.
- A row that moves a cylinder and its cap by a general turn and still decides their circle edge and parallelism at the band, at the least admitted ε over the part's own extent.
- Rows that assert a cap's normal equals its axis by bits will flip.
- `spun_onto`'s doc claims ("`w` kept", "`u` a placed sketch direction bit for bit") go.
- **A follow-on question, if anyone wants a shared axis held at `f64`:** hold it as one frame both carriers read (a cylinder's seam as an angle on its station frame), not as coincident columns. That is not part of this answer.
