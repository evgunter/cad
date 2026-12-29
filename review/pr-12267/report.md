# Review of PR 12267, FULL, at `036bbd70dd7`

**Verdict: changes requested, for finding 1.** The closed form refuses a foot that builds on main, at every size. The repair is one condition, and I tried it. The 16 pieces are sound, and the lengths told are right.

Read on one build with a switch for each of the three cures (`switch.patch`). "Before" is all three off.

## Findings

**1. MAJOR, demonstrated. Two bulging sides of one rib are read as two round ends that face each other.**

`facing_gap` asks whether each arc holds the point of its circle that faces the other's centre. The two sides of a rib that bulges do. Their strips run apart, the discs overlap, and "centres less both radii" is *minus* the rib's thickness. So the screen refuses at any size.

A scene: a boss of two posts with a rib between, on a block. The posts' walls run along the arcs' radii where the rib meets them, so that a band can end on them. Outline (x, y; bulge), for `t` = 0.2, `b` = 0.1, half length 1: `radial(0.8, 2.0, 0.2, 0.1)` in the probe. Request the foot of the two arcs only, sides 2 and 8.

| | before | here |
|---|---|---|
| fillet and chamfer at 0.02 and 0.1 | builds, with the right volume | refuses `FaceClearanceUncertified` |
| over 3 ribs, foot and mouth, turned or not | 56 of 72 build | **0 of 72** |

The words are wrong too: "the material the blend removes reaches a boundary of the face".

- *It also hides true refusals.* Where the rib or a barrel-shaped boss has flat ends that are not radial, the request refused with its real reason, `ObliqueEndFace`. Now it says that there is no room. That is what cure 3 sets out to stop. It came up in 10 answers of 100 random "side left out" scenes and in 18 of the first 35 random ribs.
- *The whole foot is not hit* in the ribs I built by hand: the two sides are then one chain, and `run_apart` lets them past first.
- *The repair:* no facing gap where the gap is not certainly positive (`certified_lo(gap) <= 0`, then `None`). With it all 56 build again, and every answer of the hair-width cases below is the same. Two arcs with face between them never have a gap below nought. Please add the rib as a row.

**2. MINOR, demonstrated. A side left out is still told as room in some requests.** Of 80 random outlines with one or two sides left out, 54 answers were still "no room". In 20 of those the same request at 0.01 says `FootInsideAFace`, so no size helps. It is as before, not worse. By reading, `foot_off_the_face` is asked only for a pair of one chain and only at a straight side's end.

**3. NOTE. The body's counts are not in yet** (the slow rows, 1e-6, 2e-12, the review's draws, two planted faults).

## The bar

| asked | result |
|---|---|
| nothing that builds on main is lost | **no**: 1 |
| no blend over a feature or itself | holds: nothing that my reading says meets was built |
| every new refusal true, its two lengths right | the lengths are right wherever I read them (2 s, and twice the room); not true for a rib |
| what newly builds | 351 answers, all with the right volume, valid at rest, and with a closed mesh that holds the volume |

**The closed form, otherwise.** Two rounds of radius 0.05 to 1, each a boss or a hole, and slots of 290 to 350 degrees, at the limit ± 3e-8, 1e-7, 1e-6 and 1e-4:

- ε 1e-9: nothing builds past the limit. The slots build at 3e-8 below it. The rounds beside each other run out of the reach's work there, before and here alike (`the-reach-refuses-two-bands-a-little-apart-on-a-plane`).
- ε 1e-6: nothing builds past it, and all that built before builds.
- ends that are not half turns, arcs against lines, features at any angle: no other difference than a truer refusal.

**The 16 pieces are bounds, not samples.** Each piece's reach along a direction is the arc's own closed form (`piece_along`), so nothing between two cuts is missed. 200 polygons with a slot of 5 to 355 degrees bent round a corner, radius 0.1 to 2:

| before → here | answers |
|---|---|
| `RingClearance` → builds | 351 |
| `RingClearance` → `FaceClearance`, though it fits | 231 |
| still `RingClearance`, though it fits | 24; those that I looked at stand at 97% or more of the size that fits |

The 231 are the reach's box, as the author's rows say. But 61 of the first 181 have a slot of *less* than half round, all of them turned in space. The row's title covers that, its text for a bent slot does not.

## Not run

`sweep`'s suite, but for the five rows of `band_slots.rs`, which pass. Hosted has run only the gate, since this is a draft. The hair-width cases at ε 2e-12 did not finish. Interval scalars. A round end against one on *another* boss was run as rounds and as random pairs, not as two slots. The random runs of ribs, slots and pairs were stopped part way.

## Style

Nothing here blocks.

- **Q4, a premise that is not so (sure).** `strips.rs`' module doc says that two arcs whose strips bulge toward each other "do meet at some size", and `round_ends_gap`'s that the closed form is for strips that "bulge toward each other". The code asks only that each arc is convex on the face and holds the facing point. Finding 1 is that gap.
- **Q3, can the test fail (sure).** `two_arcs_have_a_gap_only_where_they_face_each_other` has no pair whose circles overlap.
- **Q1, near-parallel roles (likely).** `facing_gap` takes each arc's centre beside the arc, which has its own. One could disagree with the other.
- **Q7, how I would have done it (unsure).** `run_apart` is asked only of two links of one chain. Asked of any two links, it would have let the rib's sides past before any gap is read. `ends_past` reads one chain today, so that is more than a line.
- **Q8 (unsure).** The search for both links now runs for every pair of edges, and not only for a pair of one chain. On a face with hundreds of requested edges that is a third loop.
- **Q2, Q5, Q6.** The body is open about what was tried and left out.

Probe: `review_12267.rs` beside this page (`RW`, `RW_RIB`, `RW_HAIR`, `RW_LEFT`). It goes into `crates/sweep/tests` with `switch.patch` applied, so it is on no test list here.
