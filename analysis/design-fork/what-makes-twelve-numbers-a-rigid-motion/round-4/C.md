## For Ev

**Recommendation (likely): one rule.** A carrier's frame moved by a general motion and a product of two motions are both re-squared by the polar step. I withdraw my round-3 lean toward squaring a carrier's frame about its `w`. The new measurements show that a shared stored `w` is not a fact under the meaning already settled, and that keeping it would protect the smaller of two drifts.

Terms:
- **u**: one rounding unit of `f64`, 1.1e-16.
- **Polar step**: `M − ½·M·(MᵀM − I)`, which brings three nearly orthonormal axes to about 1u of the rotation nearest them.
- **Squared about `w`**: keep the third axis and rebuild the other two square to it (Gram–Schmidt).
- **Meant axis**: the third column of the rotation nearest a frame's three stored axes. This is what the settled meaning says the frame's axis is, and what the enclosure lane reads.
- **Stored sine**: the length of the cross product of two stored axes, which is what the parallelism reading forms.

### 1. One rule, and what "two carriers share an axis" means

**Under the settled meaning, two carriers share an axis when their meant axes are equal.** Identical stored `w` bits are neither needed for that nor enough for it. I took 4,000 pairs of frames with bit-identical stored `w` and different `u`. Before any move:
- their meant axes are a median 0.56u apart (worst 57u, where the second frame's reference was nearly along the axis);
- the enclosure lane's two enclosures of those axes are disjoint in 1,473 pairs (37%).

So in over a third of the pairs the kernel's exact lane already holds, today, that they are two different axes.

**So a shared stored `w` is an accident of bits at `f64`, not a fact the kernel holds.** The fact is held in two other places:
- at the enclosure scalars, where a product is kept as computed, so the two axes are one enclosure or one expression;
- inside a body, as topology: the shared edge and its certificates.

**What each rule does to those pairs under one general move:**

| Rule | Stored `w` still shared | Stored sine | Meant axes apart | Re-squaring moves the meant axis by |
|---|---|---|---|---|
| Bare product | 4,000 | 0 | median 0.69u | (no re-squaring) |
| Polar step | 405 | median 0.67u, worst 57.5u | median 0.71u, worst 57.0u | median 0.00u, worst 1.68u |
| Squared about `w` | 4,000 | 0 | median 0.13u, worst 1.68u | median 0.61u, worst 4.25u |

- **The polar step does not create a disagreement.** It makes the stored axes say what the frames already meant: 0.67u stored after the move, against 0.71u meant after it and 0.56u meant before it.
- **Squaring about `w` makes the two frames agree by changing what each one means,** by up to 4u. That is the reading "the stored `w` is the axis, the rest is reference", which the neighbouring question set aside.
- **The two questions are therefore coupled.**
- If a frame means the rotation nearest its three axes, the polar step is the re-squaring that keeps the meaning, for a carrier and for a motion alike.
- If a frame meant "`w` first", squaring about `w` would be.

Given the meaning as settled, it is one rule.

**Three further reasons against a second rule:**
- **It protects only an axis held in the `w` slot.** I built an extrude-like set:
- the station frame (the cap);
- a cylinder, which is the station spun about its `w`;
- a flat wall, which holds the station's `w` as its `v`.

After one general move, frames still sharing the direction, of 4,000:

| Rule | Cylinder | Flat wall |
|---|---|---|
| Main today | 4,000 | 4,000 |
| Squared about `w` | 4,000 | 44 |
| Polar step | 844 | 871 |
- **Under the agreed state the sharing does not survive construction.** `spun_onto` computes `u` and `v`, so by the round-3 rule it steps. The cylinder's stored `w` is then the cap's in 652 of 4,000 from birth. Keeping a shared `w` would mean exempting the spin mints as well as `carried_by`.
- **Origins drift apart under every rule, and by more.**
- Under the polar step, the two stored `w` of a pair walk apart along a chain of moves: median 0.7u after 1 move, 4.7u after 100, 47u after 10,000 (worst 131u). Squared about `w`, they never part.
- The same body's origins part too, whatever the rule, because each is rounded on its own at every move.

After 10,000 general moves:

| Body | Second origin off the shared axis line (any rule) | Polar step's axis drift over the same span |
|---|---|---|
| 1 m from the origin, carriers 0.3 m apart | 6.2e-15 m | 1.5e-15 m |
| 500 m from the origin, carriers 100 m apart | 3.1e-12 m | 4.9e-13 m |
| 500 m from the origin, carriers 0.3 m apart | 3.8e-12 m | 1.5e-15 m |

A second rule would remove the smaller of two drifts of one kind.

### 2. What reads a shared axis

**Today, the parallelism readings at the run's band read it.** They read a stored sine of exactly 0 for two bit-identical axes.
- **`geom_brep::directions_parallel`** forms the stored sine of two normals or two axes, levers it over the arm its caller passes (the extent the answer is used over), and decides it at ε. Its callers:
- `plane_plane_section`;
- `carrier_pose` (two planes, two cylinders' axes, a cylinder's axis along a plane);
- the boolean's `vtxfac` (two caps being one plane);
- the editor's `eval::measure`.
- **`dihedral::normals_alignment`** decides the same way, at ε over an arm.
- **No reader compares frame axes by their bits** (searched). DESIGN `[one-way.readings]` allows identity of stored bits only where "no topology decision depends" on it.
- **The sharing is already not total on main.** `carried_by` kept the shared `w` in 3,991 of the 4,000 pairs. In 9, one frame of the pair was past its charge and squared while the other was kept.

**After a general move under my state, the same readings read a stored sine of median 0.67u.** Levered, and computed from the measured sines (no reading was run):
- over a 1 m arm that is 7e-17 m;
- over the whole 1 km box it is 7e-14 m;
- at ε = 1e-9 the sine would have to reach 9,000u to leave zero;
- from ε = 1e-12 upward all but the ill-conditioned pairs read zero;
- at the least admitted ε (1.97e-13 m) with the whole box as the arm, a sine past 1.8u is undecided.

The worst pairs (57u) were already 57u apart in meaning before the move.

### 3. What this changes in the state I held after round 3

- **Withdrawn:** squaring `carried_by` about `w`. I had marked it unsure; the meaning and the origin figures answer it.
- **Unchanged:** the exact arm, and the other four points.
- **A correction to my round-2 reasoning.** I argued against the quaternion partly because "an aimed frame's axis is the direction it was given". Under the settled meaning that holds at the mint and until the first general product, no longer. The rejection now rests on the measured enclosure widths alone, which is enough.
- **If you want "these carriers share an axis" held as a fact at `f64`,** it should be held as one frame that both carriers read (a cylinder's seam as an angle on its station's frame). Every deterministic rule keeps that. It should not be held as columns that coincide. I am not proposing that now.

**The defensible alternative is two rules:** square a carrier's frame about `w`, and step a motion's product.
- It keeps the stored sine at exactly 0 for axes held as `w`, at any number of moves.
- It costs a second rule and an exemption for the spin mints, it leaves the flat walls unprotected, and each first re-squaring moves a frame's meaning by a rounding or a few.

**Ratified text:** none changes. This answer leans on the neighbouring one (a stored frame means the rotation nearest its axes). I took that as settled and did not re-check who agreed it.

**Confidence:**
- One rule: likely.
- That a shared stored `w` is not a held fact under the settled meaning: sure, for the samples measured.
- That nothing decides differently at ε ≥ 1e-12: likely. It is computed from measured sines; no pose reading was run.

## For the orchestrator

- **Method.**
- A detached worktree of `origin/main` at `4b3825279a`, with one in-crate test module in `geom-core`, in that worktree only.
- Built through `local-scripts/with-build-slot.sh`. Four probe tests passed.
- The worktree and target directory are removed and `git worktree prune` is run. Nothing of mine is running.
- **`/home/user/cad` shows two changes that are not mine:** a modified and an untracked file under `work/oneround/`, about a sphere loop's cusp and a pole against an arc, written at 21:33 and 21:34. I did not touch them.
- **How the pairs were made.**
- Pairs: `a` is a `RigidMotion::rotation` frame; `b` is `squared_about(a.w, random reference)`. The `w` bits were asserted equal.
- The worst figures (57u) come from references nearly along the axis. The medians are the representative figures.
- The extrude-like set uses the crate's own `spun_onto` and `with_signed_axes((1, false), (2, false))`. "Main today" is the crate's `carried_by`.
- The polar step is my plain spelling on the crate's `Mat3` product. Squaring about `w` is `RigidMotion::squared`.
- **How the meant axes were read.** They are the midpoints of `map_scalar(Interval::from_f64)`'s `w` enclosure. "Disjoint" means some entry's two enclosures do not overlap. After the bare product, 3,991 of the 4,000 pairs could be lifted through `check_rigid`; all 4,000 could after either re-squaring.
- **Chain figures (200 pairs, a fresh general move each step).** Stored sine between the two `w` under the polar step:

| Moves | Median | Worst |
|---|---|---|
| 1 | 0.73u | 17.2u |
| 10 | 1.53u | 19.1u |
| 100 | 4.72u | 26.3u |
| 1,000 | 14.5u | 38.1u |
| 10,000 | 46.8u | 130.9u |

It is 0 throughout for the bare product and for squaring about `w`.
- **Origin figures.**
- Setup: 100 bodies per case; each move is a general turn about the origin; the axis itself was kept shared (squared about `w`), so only the origins' rounding shows.
- The medians at 10,000 moves are in the table above.
- Worst cases, in the table's order: 2.0e-14 m, 1.1e-11 m, 1.2e-11 m for the origins, against 3.9e-15 m, 1.2e-12 m, 4.0e-15 m for the axis drift.
- Both grow roughly as the square root of the number of moves.
- **Not checked.**
- No pose reading was run at any band.
- Whether the real sweep and boolean doors produce pairs like the extrude-like set. I read `sweep` `extrude`'s wall and cylinder frames and `swept::cap_plane`, and built the set from them; I did not trace a body.
- The provenance of the settled meaning.
- Whether the `Sym` and `Interval` lanes of a real body keep the two axes as one expression. I inferred it from "products are kept as computed" there.
- **For the build lane.**
- Under one rule, `spun_onto`'s doc claims go: "`w` and the origin kept", and "`u` is a placed sketch direction bit for bit". The only stored-bit readers in `sweep` and `profile` production code are `skin`'s still step and one `same_bits` in `profile` `path`. Neither reads a frame's axis.
- Rows that assert a cylinder's axis equals its cap's normal by bits, at construction or after a move, will flip.
- `extrude`'s own comment on the top rim already accepts agreement that is "ulp-level, not bitwise" and "certified and deterministic either way". That is the standard this state extends to axes.
- **Correction to my round 3.** The 370-of-4,000 figure stands (405 in this run's sample). My reading of it as a reason for a second rule does not. The same pairs were already apart in meaning before the move, and I had not measured that.
- I read no `analysis/*` or `oneround/reposing-census` branch, and no brief or round directory other than the one given.
