## For Ev

**Recommendation (likely): every product is re-squared by the polar step, `carried_by` and `compose` alike.** I ran the kernel's own parallelism reader under both rules. Outside one corner no decision differs. Inside that corner each rule wins one kind of pair, and the origins limit both. Keeping a shared stored `w` is not free, but its costs fall where I can name no deciding reader. So the choice is a real one, and I set it out at the end as three states you can rule on.

Terms:
- **u**: one rounding unit of `f64`, 1.1e-16.
- **Polar step**: `M − ½·M·(MᵀM − I)`, which moves all three axes together to the nearest rotation.
- **Squared about `w`**: keep the third axis and rebuild the other two square to it.
- **Meant axis**: the axis of the rotation nearest a frame's three stored axes, which is what the frame means under this week's neighbouring answer.
- **Least ε**: 1.97e-13 m, the smallest tolerance the kernel admits at K = 10.
- **Whole-box arm**: the reading levered over 1 km.
- **Undecided**: the reading lands between ε and K·ε, and refuses.

### 1. What moved me, and whether my round-4 argument is answered

**What moved me:**
- **Squaring about `w` does best at `spun_onto`.** I had counted the spin mints against it. Spelled with `w` kept verbatim and `u` squared to it, a cylinder and a flat wall both hold the cap's axis from construction, 500 of 500 each. Under the polar step that is 121 and 105 of 500.
- **The readers of an axis read the stored `w`.** `geom_brep::directions_parallel` is handed normals and axes, and both are `w`. So the pair the other report protects is the pair that reader is actually given.
- **"One squaring kernel" is a real gain.** The mints that take an aim square about it whatever is decided here. The polar step is a second kernel.

**"At no cost" is not right.** Measured:
- **Each frame's meant axis is moved.** Squaring about `w` moves it by a median 0.61u (worst 4.25u) per re-squaring. The polar step moves it 0.00u (worst 1.68u).
- **An axis held outside the `w` slot does worse than under the polar step.** A flat wall holds the cap's axis as its `v`. After one general move its stored sine against the cap's `w` is a median 1.12u, against 0.50u under the polar step. After 100 moves it is 11.3u against 4.3u.

**Does a reader at the least ε decide differently?** I ran `geom_brep::directions_parallel` itself on 500 extrude-like sets (cap, cylinder, flat wall). Pairs undecided, of 500, after one general move:

| ε and arm | Cap–cylinder, polar | Cap–cylinder, about `w` | Cap–wall direction, polar | Cap–wall direction, about `w` |
|---|---|---|---|---|
| Least ε, whole-box arm | 2 | 0 | 2 | 108 |
| Least ε, arm 30 m or 1 m | 0 | 0 | 0 | 0 |
| ε = 1e-12 or 1e-9, any arm | 0 | 0 | 0 | 0 |

- **Nothing is decided apart after one move, under either rule.**
- **So the number I stand behind is 2 in 500.** After one move, at the least ε, over the whole box, the polar step leaves 0.4% of coaxial pairs undecided where squaring about `w` leaves none. Squaring about `w` leaves 22% of the wall-direction pairs undecided where the polar step leaves 0.4%. In production the reader is not given a wall's `v`; I ran its arithmetic on that pair to size the effect.
- **The enclosure lane cannot decide in that corner under either rule.** A frame lifted to `Interval` leaves the cap–cylinder pair undecided in 461 of 500 (polar) and 453 of 500 (about `w`). At construction it is 452 and 461.
- **Long chains.** After 100 baked general moves, at the least ε and whole-box arm:
- polar step: 422 cap–cylinder and 432 wall-direction pairs undecided, none apart;
- about `w`: cap–cylinder still all zero; wall direction 407 undecided and 83 decided apart, which is a wrong answer.
- **At ε = 1e-9 every pair reads zero** at every arm, under both rules, out to 10,000 moves.

**My round-4 argument is answered in part.**
- **Wrong:** I said the sharing does not survive construction under any state. It does under squaring about `w`.
- **Too strong:** "the meaning decides the rule" (see 2).
- **Stands: the origins.** After one move a carrier's origin sits a median 4.0e-14 m (worst 1.4e-13 m) off the shared axis line. After 10 moves that is 1.1e-13 m (worst 4.2e-13 m), past the least ε. Coaxiality needs the offset as well as the direction. So in that corner it becomes undecidable after about ten moves under either rule. Squaring about `w` keeps the parallelism exact there, not the coaxiality.

### 2. My final state, and whether it is coupled to the meaning

**Final state: one polar step for every product at a point scalar, with the exact arm.** Enclosure scalars keep their products.

**The coupling is real but it is not an entailment.**
- Both rules leave a frame within a rounding or so of its product's rotation. So the settled meaning admits either one.
- What the meaning settles is what counts as a gain:
- If a frame means the nearest rotation, two identical stored `w` are not one axis. Before any move such pairs mean axes a median 0.56u apart (round 4). Squaring about `w` then keeps an agreement the `f64` lane sees and the meaning does not.
- If a frame meant "the stored `w` is the axis, and the seam is squared to it", identical stored `w` would be one axis in fact. Squaring about `w` would be the rule that keeps the meaning. The `Interval` lift should then enclose that squaring; today it encloses the nearest rotation (`enclose_rotation`).
- So changing the meaning should change the rule. Changing the rule alone is allowed, but it rests on a convenience and not on a fact.
- **The meaning is open for you.** It is today's agreement between two designers (the unit `a-stored-frame-is-read-as-its-rotation-and-nothing-measures-its-defect`, dispatched). I found no ruling of yours on it.

### 3. The split, as a decision

| State | What it makes true | What it costs |
|---|---|---|
| **A. Nearest-rotation meaning, polar step** (mine) | A re-squaring moves what a frame means by the least (median 0.00u). No slot is favoured. Every pair degrades alike. | Two carriers stop storing one `w` after a general move. In the corner, 0.4% of coaxial pairs go undecided after one move and most after a hundred. The crate has two squaring kernels. |
| **B. "`w` is the axis" meaning, squared about `w`** | A carrier's axis is the stored `w`, which is what `f64` readers already read. Identical `w` is a fact, and every move keeps it. One squaring kernel serves import, the aim mints, products and the lift. | It reopens today's neighbouring answer and the lift's formula. The seam is second class: directions held as `u` or `v` drift about 2.5 times faster, and 17% are decided apart after 100 moves in the corner. A product of two poses favours a slot for no reason of its own. |
| **C. Nearest-rotation meaning, squared about `w`** (one other report) | It gives the same `f64` behaviour as B, without touching the neighbouring answer. | Each re-squaring moves the meant axis by a median 0.61u. The exact zero it keeps is one that the meaning, and the enclosure lane, do not hold. It has the same seam cost as B. |

- **Why I stay with A (likely).**
- DESIGN decides a coincidence at `f64` as "a margined verdict", and decides structure at the symbolic tier, where products are kept as computed. Under every state a moved pair is still provably one axis at the symbolic tier.
- What B and C add is an exact zero at `f64`. It matters only within about five times the least ε and near the whole-box arm, where the origins already stop coaxiality from being decided.
- **The best case against me is B.**
- A cylinder as a set of points depends on its axis and not on its seam. Under A, two equal cylinders with different seams become different at the last place when moved. Under B they do not.
- If you want "same axis" to be an exact fact at `f64`, B is the coherent way to have it, and I would take B over C.

**Confidence:**
- That no reader decides differently outside the corner: sure, for the reader run and the samples stated.
- A over B: likely. It is a judgement about what `f64` should hold exactly, more than a finding.
- B over C, if `w` is to be kept: likely.

## For the orchestrator

- **Method.**
- A detached worktree of `origin/main` at `4b3825279a`, with one in-crate test module in `geom-brep`, in that worktree only.
- Built through `local-scripts/with-build-slot.sh`. The test passed.
- The worktree and target are removed and `git worktree prune` is run. `/home/user/cad` has a clean `git status`. Nothing of mine is running.
- `git worktree list` shows one worktree of yours whose branch name contains "rigid". I did not read it.
- **What was run.**
- `geom_brep::directions_parallel(Directions::Axes, a, b, Lever::unsourced(arm), Band::new(ε, 10ε))` at `f64`.
- The same call on frames lifted by `map_scalar(Interval::from_f64)`.
- Zero is `Ok(true)`, undecided is `Err`, apart is `Ok(false)`.
- **The sets.**
- The station is `RigidMotion::squared` of a random axis and a reference at least 37° off it.
- The cylinder is the station's `spun_onto`. The wall is a second `spun_onto` with axes cycled so its `v` is the station's `w`.
- Polar state: the spin is stepped, and each move is a step of the `Mat3` product.
- About-`w` state: the spin is `squared_about(station.w, spun.u)`, and each move is `RigidMotion::squared` of the product.
- Moves are fresh `RigidMotion::rotation` turns.
- **Stored sines (median, worst), in u:**

| Moves | Polar, cap–cylinder | Polar, cap–wall | About `w`, cap–cylinder | About `w`, cap–wall |
|---|---|---|---|---|
| 0 | 0.28, 1.81 | 0.28, 1.91 | 0, 0 | 0, 0 |
| 1 | 0.52, 2.12 | 0.50, 1.87 | 0, 0 | 1.12, 7.92 |
| 100 | 4.19, 11.9 | 4.28, 13.8 | 0, 0 | 11.3, 33.9 |
| 10,000 | 44.6, 123 | 43.4, 136 | 0, 0 | 113, 341 |

- **Reads at the least ε, whole-box arm (zero / undecided / apart, of 500), `f64`:**

| Moves | Polar, cap–cylinder | Polar, cap–wall | About `w`, cap–cylinder | About `w`, cap–wall |
|---|---|---|---|---|
| 0 | 498/2/0 | 498/2/0 | 500/0/0 | 500/0/0 |
| 1 | 498/2/0 | 498/2/0 | 500/0/0 | 392/108/0 |
| 100 | 78/422/0 | 68/432/0 | 500/0/0 | 10/407/83 |
| 10,000 | 3/55/442 | 0/42/458 | 500/0/0 | 0/7/493 |

- **Other reads.**
- At arm 30 m and the least ε, the first undecided pairs appear at 10,000 moves: polar 159 and 135, about-`w` wall 410.
- At ε = 1e-12 and whole-box arm after 100 moves: polar 19 and 14 undecided, about-`w` wall 327.
- At ε = 1e-9 everything is zero.
- **Off the question, and I think worth a row: long chains of baked general moves decide true parallels apart.**
- This happens at the least ε over the whole box, under both rules: polar from about 1,500 moves, the about-`w` seam from about 250.
- The origins drift the same way (round 4).
- The admission floor budgets a short chain (16u). Nothing bounds how many times a body is moved.
- **Corrections to my round 4.**
- "The sharing does not survive construction" was true only of the polar state.
- "Coupled" was stated as an entailment; it is a matter of what counts as a gain.
- The `spun_onto` exemption I said squaring about `w` would need is simply its natural spelling.
- **Not checked.**
- Whether any production reader decides on a direction held as `u` or `v` against another frame's `w`. I named none; the wall column sizes an effect, not a known failure.
- Whether, under state B, a lift that encloses the squaring would decide the corner. Interval arithmetic may widen two identical boxes' cross product past the least ε.
- How often production bakes a general move into a body, as against holding it as a placement.
- The other report's claim that DESIGN holds coaxiality as "one `Axis` read twice". I read that passage; it is about the symbolic tier's structural rung.
- I read no `analysis/*` or `oneround/reposing-census` branch, and no brief or round directory other than the one given.
