Review: PR 11072, frozen head `53fed01e8d7`, base `aff0a06fae8`

**Verdict: APPROVE-WITH-FIXES.** The closed form is right, and no reading changed its answer. What is owed is one unguarded fallthrough, two stale texts, one wrong figure, and a tracker row for a defect that main has too.

Probes: branch `scalar/review-a-cone-pairs-crossing` @ `6614e4bbe0` (`examples/probe_random.rs`, `examples/probe_arc.rs`, `ruling/review_probe.rs`). They only print and assert nothing. They are not meant to merge.

## Findings

**1. MINOR, DEMONSTRATED, sure. A sphere partner falls through to `partner.d`, and one of two directions I tried answers a wrong point as `Ok`.**
- `crossing_azimuth` (`ruling.rs:1362` on) tests `partner.cos.is_some()` and takes `d` for everything else. Only a comment excludes the sphere.
- `r4_sphere`, a sphere tangent at a known point `x`, size 1: with `d` along `z`, `Ok` with a point 1.02 from `x`. With `d` the cone's axis, `Escalated` with an `Invalid` margin, since `w⊥` is zero there.
- Production passes the cone's axis (`cones.rs`, `against_sphere`), so today it would escalate on a poisoned margin and not answer wrongly. No sphere reaches it (claim 4).
- `Form::sphere`'s doc says that `d` is "any unit vector, which the form does not read". `crossing_azimuth` would now read it. The same file's neighbours match on the three partners and end in `unreachable!`.

**2. MINOR, BY-INSPECTION, sure. Two texts still give the old reason for the march's own node.**
- `ssi.rs:4298`, on `crossing_cube`: "The sweep lists the point at a ruling angle it decided in band, so the zero's own point … is the one the march's arcs end at". The listed point no longer rests on that angle.
- `ssi/crossing.rs:2-5`: the cone pairs' crossing "is no closed form, so its box is claimed by the zero" that the operator proves. It now has one.
- The Krawczyk box is still needed, to prove the node alone and to end the arcs on a certified point. So the text went stale and the code is right. The PR's sweep covered callers of `crossing`, which cannot match either sentence.

**3. MINOR, DEMONSTRATED, sure for my distribution. The figures for the loss near parallel do not hold.** `crossing`'s doc says "about `1e-17/ω²`" and that the double root loses "some twenty times as many".
- 4,000 pairs at each `ω` from 1e-1 to 1e-4, half-angles 0.1 to 1.4, size 1. Error times `ω²`:

| | median | p99 | max |
|---|---|---|---|
| closed form, against the built point | 1.1e-16 | 2.3e-15 | 7e-15 |
| double root at the exact angle | 3.3e-16 | not taken | 4e-15 |

- Against the same closed form in 60 digits on the same `f64` inputs (1,000 pairs at each `ω` of 1, 0.1, 0.01, 1e-3), its own evaluation loses 5e-17 at the median near parallel and up to 4e-15. The rest is the pose's own rounding.
- So the median is 5 to 10 times the stated figure, the double root loses about 3 times as much and not 20, and at worst it is no worse. The rate `ω⁻²` holds, and so does "off neither surface" (1.5e-15 at most).
- The row `near_parallel_axes_slide…` allows `2e-15/ω²`, 200 times the doc's figure, so it cannot hold the doc to it.
- The real gain is elsewhere, and the PR does not claim it: see claim 1.

**4. MINOR, DEMONSTRATED, sure; on main too. A pair tangent only within the band builds its section, and its carry then answers `Desync`.**
- Four cone-and-rod poses, the rod moved ±0.4 ε along the common normal, ε 1e-9, both orders: 16 of 16 build with their node, and `carry(SsiLane::marched())` answers `Desync("a marched arc's end names another ray than its tube's last box's sector")`. At a gap of 0 all 8 carry. At 0.8 ε all escalate in the section.
- **Base answers the same 16 `Desync`s**, so the PR did not cause it.
- It bears on the PR's "Tangent within the band only" paragraph, which describes a node that no arc could reach in these poses. A desync names a broken invariant, and the input is legal.
- I found no row under `work/` that quotes this message. Please file one. I did not run it through a boolean, or with a cone partner.

**5. NOTE, DEMONSTRATED, sure. The point's formula is not pinned against the double root.** Replacing `t = −n·(u×d)/n·(v×d)` by `−p₁/2p₂` on the closed-form ruling leaves all eight `crossing_rows` green, the near-parallel row included. That agrees with finding 3: the gain is in the azimuth. If the plane form is kept for its digits, no row shows it.

**6. NOTE, DEMONSTRATED, sure. A wide ruled cone loses some digits at an exact angle.** Median error at half-angle 1.5 is 1.1e-15 (rod) and 2.0e-15 (cone at 45°), against 6e-16 for the double root. At 1.55 it is 3.7e-15 to 7e-15, at most 3.3e-12 of the size. It slides along both surfaces. The angle that the sweep really finds is far worse, so head still wins end to end.

**7. NOTE, sure. "The angle was right to 3e-14 rad"** (the row's dated section) is two poses. Over random tangent poses main's node stood up to 9e-7 of the size off the built point at ε 1e-6, 4.5e-7 at 1e-9, 1.6e-10 at 1.37e-12.

## Claims

1. **Held.** I derived it afresh: `n·w = 0` with `n = cos α·e − sin α·a` gives `e·ŵ⊥ = k`. Then 216,000 random pairs: ruled half-angles 0.02, 0.3, 0.785, 1.2, 1.5, 1.55; a rod and cones of 0.02, 0.785, 1.5; sizes 1e-3, 1, 1e3; either nappe, either side, `ω` 0.1 to 3.04. None refused. Error at most 3.3e-12 of the size, and at most 1.3e-15 off either surface. End to end, on poses whose gap prints as 0.00 ε, head's median offset is 5e-16 or less and main's reaches 4e-9.
2. **Held where the sweep answers.** With `ω` 1 the angle can be off by 1.5 rad either way. Near parallel the room shrinks as `ω`: at `ω` 1e-3 and 45° the pick is still right 1e-3 off and **wrong, without a refusal, 1e-2 off** towards the other ruling. The sweep's own refusals are what keep that away. A narrow cone does not lose the decision: at 0.02 and `ω` of 0.01 or more it decided at ε 1e-6 even at size 1e-3. It refused at `ω` 1e-3 there, and so did 45° and 1.5.
3. **Held on everything tried.** 43,726 readings at `f64` and 6,000 at `Interval`, base against head, at ε 1e-6, 1e-9 and 1.37e-12: no outcome differs (kind of refusal, predicate, counts of nodes and arcs, `above`), and none refuses by the pick. Half-angles 0.02 to 1.53, sizes 1e-3 to 1e3, `ω` down to 1e-6, an apex down to 1e-4 of the size from the crossing, gaps to 0.9 ε, both orders. 4,583 of them listed nodes. `Band::new` took 1.37e-12 directly, so your correction does not touch these.
4. **Held by reading.** `ceiling` is `None` for a sphere, so `touch` returns before it finds a crossing. The apex stances use `Found::Apex`. What it would answer: finding 1.
5. **Held, by the PR's row and by reading.** The row seeds one direction that moves every parameter and keeps the tangency, so a seed that breaks it is not in it. Within the band the point is on the **ruled cone** (own miss 7.8e-16 at most) and misses the partner by the gap (ratio 1.0000 to 1.0001), so the tangent is the ruled cone's too. With two cones the operand order picks which one that is. The march ends its arcs on another surface, `F`, "the first operand where both are" (`ssi/crossing.rs`), and `mint_node` says of each face that the node "lies on" it. Both hold only to the band, and main had the same split.
6. **Held at the section's level.** Four rods, both orders, 2,001 samples an arc: 1.70e-9 sideways at 0.005 from the node, residuals 9.4e-10 at most on both trees, arc ends moved 7e-16 at most. I did not check pcurves, trims or stored residuals in a body.
7. **Falsified as to the figures**, held as to the rate: finding 3.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. The first two matter most.

- **S1 (Q7, Q5), sure.** `Form` tells its three kinds apart by which `Option` is `Some` (`radius`, `cos`, `sphere`), and each reader rebuilds the kind its own way. Finding 1 is one instance. I would look at every `partner.cos` and `partner.radius` test in `ruling.rs` and `cones.rs`.
- **S2 (Q4), sure.** Finding 2 is a class: prose that explains a mechanism by "the crossing is only found". I searched `crates/*/src`, the crate READMEs and `docs`, by a few phrases, and found those two.
- **S3 (Q2), sure.** "Digits" is used for error. A loss "some twenty times as many" digits, in the doc, and "36 times fewer digits", in the PR body, mean an error 20 or 36 times the size, which is one or two digits.
- **S4 (Q2), likely.** `crossing_azimuth` and `crossing` carry some 60 lines of doc for some 70 of code. The near-parallel story is told in both, and again in the row and in the PR body. The measured paragraph is the one that went wrong. One telling, on `crossing_azimuth`, would do.
- **S5 (Q6), likely.** The two figures in `crossing`'s doc are measurements that nothing takes again, and no reason is given beside them.
- **S6 (Q3), likely.** `a_pair_closing_on_one_ruling_is_refused_before_its_pick` asserts only that no refusal names the pick. Its name and its doc say that an older reading refuses. A pose that began to build near `ω` = 0 would pass if its node stood right.
- **S7 (Q1), unsure.** `crossing` now writes out `p2`, `dp2` and `dp1`, which it used to take from `quadratic`. The formulas stand twice in one file, with nothing holding them together.
- **S8 (Q5), unsure.** `SectionError::Unordered` tells the user that a crossing cannot be placed "on either side of the line" and to move a surface "so the crossing stands clear of that line". For the pick, what is unclear is which of two rulings was found.

## Executed

- `geom-brep`'s lib rows matching `crossing` (245 passed), the eight `crossing_rows`, and `a_pair_closing_on_one_ruling_is_refused_before_its_pick`, at head.
- The random comparison, the arc comparison and the closed-form probes above; the 60-digit check ran outside the tree.
- Two mutants: the pick read without its lever turned `a_found_angle_between_the_two_rulings_refuses` red; the double root for `t` stayed green (finding 5).

**Not executed.** No slow row of `a_rod_crossing_a_cones_side_at_a_tangency`: I stopped my `sweep` build unfinished, so nothing here is evidence about whole bodies. No fast set, clippy, gate or hosted CI. No `Dual64` probe of my own. The random comparison at ε 1e-9 and 1.37e-12 with `ω` down to 1e-6 was cut by its time limit at 4,844 and 2,682 of 5,000.

## Deviations

- *The shared direction `w` in place of the row's two normal conditions* (disclosed): better than the brief. It divides by nothing that vanishes.
- *The walk over one cone only* (disclosed in the PR body): claim 3 above covers the other half-angles, and nothing more is owed.
- *The fall-through for a sphere* (in a code comment, not in the PR body): owes the guard of finding 1.
- *The order-dependent refusals near a partner's apex* (disclosed): filed as a P2 row, which is enough.
