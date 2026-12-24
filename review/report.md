# Review of PR 10355: a profile segment can be an ellipse arc

Head `71c621122ca3cfb927d39a04aa737d9b51717213`, merge base `3ce826a0c5`. No probe is on the PR's branch. They are in `review/probes/`: `probes.patch` applies to the frozen head, and each finding names the letter that its probe prints. Runs are at ε = 1e-9 unless a line says otherwise.

## Verdict: NOT-MERGEABLE-AS-IS

2 MAJOR, 5 MINOR, 7 NOTE.

Both MAJORs break claim 1. The lift, the reach, the sweeps' refusals and the untouched line and arc behaviour all held.

## MAJOR

### M1. An ellipse arc with a tiny sweep validates as a straight side, wherever its vertices are

DEMONSTRATED (probes A, G, H, I). `crates/profile/src/seg.rs:731` (`classify_ellipse`), `:744`.

| Input | Result |
|---|---|
| Ellipse about the origin, 1 by 0.5, sweep 1e-5. Triangle `(1,0)`, `(0,5)`, `(-5,0)`, first side the ellipse arc. It should land 5e-6 from its start, and the stored end is 5 m away | VALID, three lines |
| The same, with the start at `(2,0)`, 1 m off the carrier | VALID, three lines |
| The ellipse's centre moved to `(100,0)`, then `sweep::extrude` | VALID, and a body is built |
| An arc of a circle with the same vertices and sweep | `InconsistentArc` (`Landing`, `OnCarrier`) |

- It happens at `f64`, `Interval` and `Sym<Interval>`.
- **Why.** The straightness margin is `2‖m‖·sin²(ΔE/4)`. It reads the carrier and the sweep, and nothing of the stored end. Where it reads Zero the segment becomes a line and the carrier checks are never asked. An arc's margin is levered by the stored chord, so a large miss makes it definite.
- **Range.** Every sweep past the sweep-length gate and below about `√(8ε/‖m‖)`, whatever the miss: 9e-5 for a 1 m ellipse at ε = 1e-9, and 1e-3 and more was accepted at ε = 1e-6. At ε = 1e-12 the four sweeps tried (1e-5 to 1e-3) all refuse.
- This is the first danger that the brief names, and it goes all the way to a body. It also gets past "any loop with an ellipse and another segment refuses".

### M2. The far vertex is never held to the carrier, and can stand aspect·ε off it

DEMONSTRATED (probe B). `crates/profile/src/seg.rs:862-882` (`check_ellipse_carrier`).

Ellipse 1 by `b`, start at the flat end 0.9 ε outside, sweep −π/2, end at the exact landing:

| Aspect | End off its carrier | As stored | The same arc stored the other way |
|---|---|---|---|
| 10 | 9 ε | passes, `EllipsePairUnbuilt` | escalates |
| 100 | 90 ε | passes | `InconsistentEllipse`, `OnCarrier` |
| 1e3 | 900 ε | passes | `InconsistentEllipse`, `OnCarrier` |
| 1e4 | 9000 ε (9 µm) | passes | `InconsistentEllipse`, `OnCarrier` |

- The ratios are the same at ε = 1e-6 and 1e-12.
- **Why.** The comment argues that a start on the carrier that lands on `b` puts `b` on it too, "since the turn keeps the level a point stands on". It keeps the level `n`, and not the metres: `n − 1 = ε/b` at the flat end is `a·ε/b` at the sharp one.
- One arc gets two verdicts, by the direction it is written in.
- The spec asks for "both vertices on the carrier". The PR checks one and does not list that as a deviation.
- No chord arc validates today, because the pair refusal follows. The next unit that reads pairs would inherit it.

## MINOR

### m1. Past a very sharp tip, a vertex far off the curve reads as on it

DEMONSTRATED (probes B2, `dist.py`). `crates/geom-core/src/arc/ellipse.rs:115-135`.

- A whole ellipse 1 by 1e-6 with its vertex 300 ε past the tip and `b·√(2δ)` to the side reads 0.78 ε, and is VALID. At 1 by 1e-7 the vertex is 30 000 ε off (30 µm), and VALID.
- A random search found accepted starts up to 321 ε off.
- "At most the distance outside" is true, and it is the unsafe side for accepting.
- It needs a tip whose radius of curvature `b²/a` is below ε. For a 1 m semi-axis the excess is up to about `ε/(2b²)` times ε. An aspect of 1e6 is in the brief's range. I rank it MINOR because such an ellipse is a needle about as wide as the band.

### m2. A consistent flat arc is called inconsistent, inside the magnitude said to be resolvable

DEMONSTRATED (probes C, T; 60 000 good arcs at each ε). `crates/profile/src/seg.rs:870-876`.

| ε | Refused `InconsistentEllipse` (`Landing`), semi-axis 1 m |
|---|---|
| 1e-9 | aspect 1.5e4 with the centre at 1e4 m (23 of about 1000); 1.5e5 at 1e4 m (most); 1.5e6 at 1e3 m (most) |
| 1e-12 | aspect 1.5e2 at 1e3 m (3); 1.5e3 at 1e2 m (9) and at 1e3 m (most); 1.5e5 with the centre at the origin (20) |

- Many more escalate. At ε = 1e-9 and 1e-12 no whole ellipse, and no arc of aspect below 100, was called inconsistent.
- **Why.** The comment says that the stretch turns the rounding back into metres "at no more than the greater semi-axis". The landing divides a coordinate's rounding by `semi_v` and multiplies it by `semi_u`, so it grows by the aspect. `EllipseCarrierResolution` leaves the aspect out.
- The sentence that the user reads tells them to store data that agrees with its vertices, and theirs does.

### m3. The lever's comment claims more than is true, and a turn read as none can move the leg by aspect·ε

DEMONSTRATED (probes L, J). `crates/profile/src/seg.rs:1910-1924`, `crates/profile/README.md` "Profile tangency".

- "It is how far the leg reaches from `p`" is only a lower bound. Within a quarter turn from the sharp end of a 1 by 1.1e-3 ellipse the leg reaches 890 times its lever.
- So a turn of 0.9 ε/b at the sharp end of a 1 by 0.01 leg is a tangent joint, and moves the leg's flat end by 90 ε.
- The PR rejects the radius of curvature because a turn that swings the leg clear would read as none. The chosen lever does the same, by `a/b` in place of `(a/b)²`.
- `crates/geom-core/README.md:408` says that a lever is no shorter than the region governed, and that a verdict that acts on Zero reads the extent from above. A line beside a short line has the same property, so this may be the accepted convention. Then the comment should say so.

### m4. Ten of twenty mutants survive

DEMONSTRATED (`mut.py`, `mut.log`). I ran them against the ellipse rows of `profile` and `geom-core`.

| Survivor | What is unpinned |
|---|---|
| the sweep range read at the greatest speed only | the straddle rule. `EllipseSweepStraddle` is reachable (probe S) and no row reaches it |
| the resolution scale without the semi-axes | what the gate reads |
| the straightness margin at the lesser semi-axis | the argument in `classify_ellipse`'s comment |
| the full turn metered at the greater semi-axis | the "lesser" in `full_turn_ellipse` |
| a full turn's lever, and `heading_basis` | no row asks `joint_tangency` with an ellipse in it |
| containment's two loop numbers swapped | which loop the refusal blames |
| `value_channel`'s end phase at the antipode | no row takes a validated ellipse's value channel |
| both phases minted at the start; the recorded turn always counterclockwise | equivalent for the one shape that validates today |

### m5. The page and two comments say that only a whole ellipse validates

DEMONSTRATED by the PR's own row `an_ellipse_arc_flat_to_the_band_is_a_line`, and by M1. `crates/profile/README.md:161`, `crates/profile/src/validate.rs:24`, and the header of `tests/ellipse_segment.rs`. A flat arc in a longer loop validates, as a line. The spec's "any loop with an ellipse and another segment refuses" departs the same way, and the PR body does not list it.

## NOTE

- **n1. The circular arc has a narrow form of M1, older than this PR.** DEMONSTRATED (A2). Radius 10, sweep 3e-9, end 1 m from the landing: VALID as a line. Its bound is about `miss·|Δθ|/8 ≤ ε`, so it needs a sweep near the sweep-length gate. It deserves a row of its own.
- **n2. A point just inside a sharp tip is refused although the curve passes beside it.** DEMONSTRATED (E). On a 1 by 2e-8 ellipse a vertex 2e-8 inside the tip reads 2e-8 off and stands 4e-12 off. That is the safe side, and stored rounding does not reach it.
- **n3. The pair refusal comes before the profile's own faults.** DEMONSTRATED (F, T). A loop with two crossing lines and an ellipse arc answers `EllipsePairUnbuilt`. The sentence stays true ("a valid profile refuses here too"). The PR body's "says that the profile is valid" is stronger than the code.
- **n4. Two arcs of one ellipse are classed `Tangent`**, whose doc says "distinct carriers" that "share exactly one point" (`seg.rs:1779`, `:2087`). DEMONSTRATED (J). Unreachable through validation today. The coincidence record would name the wrong relation.
- **n5. The unbuilt refusals name no row in the sentence**, only in their docs. BY-INSPECTION. The user is told that the kernel does not build it yet, which meets `[loud-failure]` in substance.
- **n6. `EllipseNearCircle` is decided in one place**, the second half of `check_semi_axes`, and nothing later reads its answer. BY-INSPECTION, and a mutant that skips it turns only its own row red. Taking it out is one decision, plus mechanical removals that the compiler lists: a gate, two enum arms, a recourse, a Python tag, two rosters, README sentences and one row.
- **n7. One red in `profile` is not this PR's.** `raw_door_census::no_production_source_writes_a_vertex_table` fails on the merge base too. DEMONSTRATED.

## The claims

| # | Answer | What I ran |
|---|---|---|
| 1 | **Broken**: M1, M2 and m1 | A table of 24 stored carriers, each between two vertices and alone at one (D), at `f64`; 12 rows at `f64`, `Interval` and `Sym<Interval>` (I). Every other bad row refused or escalated: wrong sense, a turn more or less, a full turn between two vertices, zero, NaN, infinite, negative axes, exchanged axes. A full turn short by up to 1e-10 is accepted, within ε. A direction that is not a unit cannot be written in safe code (read only) |
| 2 | **Broken in one corner**: m1 accepts, n2 refuses. Elsewhere it is close: at 1 by 0.01 the read is within 0.2% of the distance | E, B2, `dist.py` (40-digit distances) |
| 3 | **Broken for flat arcs far out**: m2. Whole ellipses held | C at three ε |
| 4 | **Held, and proved below**. The comment around it is m3 | L, J: sharp and flat end, against a line, an arc and an ellipse arc; 0 and 0.5 ε tangent, 5 ε in band, 30 ε transversal, in all six |
| 5 | **Held** | Read: the sweep is stored and only checked, and phases are minted from the stored carrier. No `atan` in the new code |
| 6 | **Broken for reversal** by M2: a chord arc and its reverse get different verdicts. Whole ellipses reverse correctly, and `value_channel`, `fixture_at` and the lift to `Interval` keep the carrier. An open path and import cannot hold one | B, D, I, the PR's row; import and open path read only |
| 7 | **Held** | My sweep listed every production file that names a kind, every alias and glob, the helpers named for a kind, and every caller of `.segments()`, `.arcs()` and `leaving_arcs`. No reader was missed. `profile` has no area or centroid door beyond orientation, which is right for an ellipse. Names, pick and hover, and export were read only |
| 8 | **Held, but for m2 and M1**: an unbuilt refusal can meet an invalid profile (n3) and stays true | T, F, and the sweep refusal rows |
| 9 | **Held** | K: 96 arcs on a tilted plane, both senses, either axis the longer, down to 1 by 1e-3. Points agree to 1.1e-13, ends to 1.0e-13, and tangents to the difference quotient's own error (1.4e-7). `Interval` boxes meet |
| 10 | **Held** | N: 12 000 random line and arc loops, their full `Debug` results (margins included) hashed on the merge base and on the head at `f64`, `Interval` and `Dual`. The digests are equal. I did not compare `k_stats` streams directly. `value_channel` reads each arc through the same walk as before |
| 11 | **Held** | M: 4 ellipses, 3 directions, 4 starts, 7 sweeps, 4 origins. Reach less the true far distance is −7e-15 at least and 0.61 at most. The viewer's ball of radius `semi_max` holds the ellipse (read), and its extent is the subject of a PR row |
| 12 | **Half**: 10 of 20 red | m4 |
| 13 | **The five are sound. Two others are not listed**: the end vertex is not held to the carrier (M2), and a flat arc in a longer loop validates (m5) | Read, with B |

### Claim 4, proved

Let `d` be the conjugate semi-diameter at the end `p`, and `m` the semi-diameter through `p`.

- **A chord arc, however short.** The lever is `min(‖d‖, chord)`, and the leg's far end stands exactly the chord away. So the farthest point is at least the whole lever away.
- **A full turn.** The points a quarter of the anomaly to each side stand at `±d − m`. The farther is at least `√(‖d‖² + ‖m‖²) ≥ ‖d‖`.
- **The one-sided quarter that the comment speaks of.** At anomaly `t` the offset is `d·sin t − m·(1 − cos t)`. Write `m = μ·d + (a part across d)`; its length is at least `‖d‖·|sin t − μ(1 − cos t)|`. For `μ ≤ 0` the value at a quarter turn is at least 1. For `μ > 0` the greatest value over the quarter is at least `max(√(1 + μ²) − μ, μ − 1)`, and those two meet at `μ = 4/3`, where both are 1/3. So the bound is 1/3 at every end, and only a limit reaches it: `m` and `d` are never parallel.

The numerical search over 96 000 arcs found no ratio under 1.0 for the lever that the code uses.

## Spec deviations

- **Reported by the PR.** Phases in place of end tangents: an improvement. One revolve refusal for two rows: sound, both refuse. No ellipse arm on `ConstructedSegment`, and `NearFullArc` left to the pair row: sound, and both have a home. `value_channel` in place of `HoldsNoDirection`: sound.
- **Not reported.** M2 and m5.

## Rubric

- **Idiom and structure: 4.** `SweptKind` makes the missed reader a compile error, and `Ellipse2` is `Arc2`'s true sibling.
- **Test quality: 3.** The rows that exist are sharp, but half of the mutants pass, and no row stores a wrong end beside a short sweep.
- **Honesty of docs and comments: 3.** They are careful and open about gaps. Three of the arguments they lean on are false for an ellipse (M2, m2, m3).

## Style

I exercised Q1 to Q7, and Q8 for `seg.rs` and `validate.rs`. The first two matter most.

- **Q2, sure. Three long comments carry arguments that are true of a circle and were carried over to an ellipse.** `seg.rs:865` (the turn keeps the level), `seg.rs:870` (the rounding returns at the greater semi-axis), `seg.rs:1910` (the lever is the reach). Each stands where a check or a measurement would have caught it. This is a class: look at every "as an arc's is" in the diff. `classify_ellipse`'s comment is the next one, since its bound assumes that the stored end is on the carrier.
- **Q1, likely. `ArcCheck` and `EllipseCheck`, with their refusals, are nearly parallel.** Two enums differ in one arm, and there are two `Inconsistent…`, two `…BelowSceneResolution`, two `resolves`-shaped tails (`seg.rs:903-918` spells out what `resolves` does), and a carrier check for each. A third kind, the spline segment, is already planned. `validate.rs:311-395`, `:600-650`.
- **Q1, likely. "A segment is an ellipse arc" is refused by several types in `sweep`**: `swept::EllipseUnbuilt`, and `EllipseUnbuilt` arms on `ExtrudeError`, `RevolveError` and `SegmentError`. The revolve also tests for it in two reach walks, ahead of the crossing that refuses it. `revolve/axis.rs:365`, `revolve/leg.rs:295`.
- **Q2, likely. "Refused first" is held by order and an `unreachable!`.** `ellipse_pair_reached` (`seg.rs:3250`) panics if a caller asks a pair reading before `pair_contacts`. `sweep` solved the same problem with a type.
- **Q7, likely. `sweep_in_range` takes eight arguments** under an `allow`, and `classify` takes two structs of closures with four generic parameters (`seg.rs:1637`, `:641`). It is hard to see which checks run in which order, and M1 is a mistake in that order.
- **Q3, sure. `honest()` in the sweep suite does not test honesty.** It asserts that the text holds "ellipse arc" and "Recourse:". A sentence that blamed the profile would pass. `sweep/tests/an_ellipse_arc_refuses_every_sweep_as_unbuilt.rs`.
- **Q3, likely. Eight new gates are listed as `NO_FIXTURE`** in `gate_kinds_followed.rs`. At least the straddle has a simple table fixture. The arc gates beside them are listed the same way.
- **Q5, unsure. `test_support::stored_scalars` leaves out an ellipse's principal direction**, and its doc still lists only an arc's numbers. `value_channel`'s doc calls that direction "carrier data and not one of them". So two canonical forms that differ only in how the ellipse is turned compare equal.
- **Q6, sure. The 0.3346 in the PR body is a measurement that nothing takes again.** The proof above can replace it.
- **Q4, unsure. `JointClass::Tangent`'s doc has lost its premise** (n4).
- **Q7, unsure. A dozen test files gained a "no fixture here holds an ellipse arc" panic.** Each is right alone. Together they suggest that the suites want one helper that reads a line or an arc.

## What I executed

- `profile`, `--test all`: 794 passed, 2 failed. One is n7. The other is the suite-listing guard, which my own unlisted probe file set off.
- The ellipse rows of `geom-core` and of `profile`'s unit tests: green. The five ellipse rows of `sweep`: green. `editor-core`'s `mate::reach` rows: green. The viewer's flattening row: green. The viewer's extent row, which needs its `app` feature: green.
- All the probes above, A to D at ε 1e-6 and 1e-12 as well, and 20 mutants.

## What I did not execute

- The full suites of `sweep`, `topo`, `geom-brep`, `editor-core`, `viewer`, `pncad` and `pncad-py`, the slow tests, the demos, clippy and the gate scripts. The PR reports most of them as green.
- The mutants saw only the rows whose names hold "ellipse". I started the wider `profile` suite, and stopped it after one mutant because it was slow.
- `Sym` was tried on 12 rows only, with the principal direction along x.
- Nothing was cut short by a limit or an outage.


---

# Second read, at `3851567ec53f80cbdef67f9f2050cea3d001723c`

I read the fix by commit (`ab2f8a505`, `a6362db88`, `57bcc781f`, `e1247e100`, `3851567ec`) and the two merges of main by their conflict resolutions, which touch one tracker file. Probes are in `review/probes/probes2.patch`, which applies to this head. It holds the first read's probes and the new ones, P1 to P12. `mut2.py` and `mut2.log` are the mutants.

## Verdict: APPROVE-WITH-FIXES

0 MAJOR, 3 MINOR, 3 NOTE, all new. Both MAJORs are fixed, and I could not break either fix. R1 is the one to settle in this PR: it is a false refusal that the fix itself brought in.

## The two fixes

| | Result | Evidence |
|---|---|---|
| **M1** | **Fixed** | Every table of A that validated now refuses, for ε 1e-9, 1e-6 and 1e-12 at `f64`, and at 1e-9 at `Interval` and `Sym` too (G, I). At ε 1e-6 the shortest sweep (1e-5) is undecided instead, by its length, as a circle's is. The table that extruded to a body (H) is refused at validate |
| **M2** | **Fixed** | B: at every aspect the far end now lands on the carrier. P5: 150 000 tables with both ends jittered to 1.5 ε, aspects to 1e4, at each of the three ε. A table and its reverse never got different verdicts. Over the 110 478 accepted at 1e-9, each vertex stood within 1.0 ε of the ellipse by an independent distance, and each landing within 1.0 ε, both ways |

The claims that you named:

- **Never under the true distance: held.** P1 compared 1.5 million points with the exact distance, for aspects to 8e7 and offsets from 1e-12 to 100 m. The least ratio is 0.998, at a distance of 1e-13, which is rounding. No accepted vertex is more than 1.0 ε off. By construction the foot is on the carrier, so this holds for every point.
- **A vertex on a principal axis stays on it: held.** P3: five ellipses, eight offsets each, inside, outside and far. The other component is exactly 0 at `f64` and `[0, 0]` at `Interval`. At `Sym` a vertex on either axis validates, over boxes of semi-axes too (P7, P8).
- **It holds over boxes: sound, but less decisive than before (R2).** P4: 300 000 boxes of vertices, three points drawn from each. No reading or phase fell outside its enclosure, and none was unbounded.
- **Every reader of the phase agrees: held.** An accepted table's start phase, turned through the sweep, meets its end phase within 1.9 ε as a length (P5). The lift agrees with the arc to 5.6e-14 (K). All six joint pairings read right at both ends (J). The reach bound holds (M). The area takes the stored sweep and semi-axes and the vertices, and no phase. Containment still refuses, and reads none. `profile` has no centroid door.

Lines and arcs are unchanged. The 12 000-loop digests are equal on this head and on the main that it merged (`458085c7a`), at `f64`, `Interval` and `Dual`.

## MINOR, new

### R1. Beside a needle's tip the reading is far over the true distance, and a sound arc is called inconsistent

DEMONSTRATED (P2, P9, P10). `crates/geom-core/src/arc/ellipse.rs`, `step` and `off_carrier`; the comment is on `check_ellipse_ends` in `crates/profile/src/seg.rs`.

One step does not reach the foot where the tip's radius of curvature, `b²/a`, is small beside the offset. A vertex beside the tip by `r` reads about `a·(r/b)²/8`.

| ε | Ellipse | Vertex | True | Read | Now | First read's head |
|---|---|---|---|---|---|---|
| 1e-9 | 1 by 1e-6 | (1, 0.5 ε) | 0.49 ε | 31 ε | `InconsistentEllipse` | VALID |
| 1e-9 | 1 by 1e-5 | (1, 0.9 ε) | 0.72 ε | 1.13 ε | undecided | VALID |
| 1e-6 | 1 by 1e-4 | (1, 0.9 ε) | 0.86 ε | 10.1 ε | `InconsistentEllipse` | not run |
| 1e-6 | 1 by 1e-5 | (1, 0.1 ε) | 0.10 ε | 12.5 ε | `InconsistentEllipse` | not run |

It can refuse outright a vertex that is within ε once `b` is under about `√(ε·a/80)`: 3.5e-6 at ε 1e-9, and 1.1e-4 at 1e-6. Such a semi-axis is well clear of its own gate.

Rounding alone reaches it. In P9, 851 of 200 000 sound arcs refuse `InconsistentEllipse`, check `OnCarrier`. All have `b` under 1e-5 and a centre of 1e5 m or more, most of them 1e6 m or more. One example has its centre at (−470324, 583774), semi-axes 1 by 3.3e-7. None did at ε 1e-6 or 1e-12.

So three sentences are not true as they stand:

- the comment that "the foot is read in metres, so the first check carries it as it is";
- "**A sound arc is never called inconsistent**, however slender and however far out", the row's header, whose sweep stops at centres of 1e4 m;
- the README's list of what the resolution gate counts, which has the landing's growth only.

It errs on the safe side, and it takes a needle, so it is not a MAJOR.

### R2. Over a box of semi-axes, a vertex a metre off is now undecided

DEMONSTRATED (P8, P12). At `Sym`, `semi_u` in [1.75, 2.25], `semi_v` in [0.75, 1.25], a whole ellipse, and a vertex at `(semi_u + 1, 0)`. Every ellipse in the box misses it by exactly 1 m. The first read's head refused `InconsistentEllipse`. This head escalates, on an enclosure of [0, 10.2]. With `semi_u` in [1.5, 6] the upper end is 6e8, though that box was undecided before as well. A circle over the same box refuses.

`off_carrier` adds the step and what the step leaves, which nearly cancel, and the box cannot see that. No wrong answer comes of it. What is lost is the definite refusal, and `a_whole_ellipse_validates_at_every_lane` covers sound boxes only.

### R3. The refusal's sentence is false where only the way back misses

DEMONSTRATED (P11). `crates/profile/src/validate.rs`, `Display` for `EllipseCheck::Landing`. A 1 by 1e-3 quarter from the flat end `(0, 1e-3)` to `(1, 0.5 ε)`. The start lands 0.5 ε from the end vertex, and the reversed arc lands 500 ε from the start. The refusal says "its sweep does not carry its start vertex onto its end vertex". It does. The gate's own text and the variant's doc were changed to "one vertex onto the other", and this sentence was not.

The verdict is right: that vertex is 500 ε out in anomaly at the fast end.

## NOTE, new

- **R4. A wide box can still split an arc from its reverse.** DEMONSTRATED (P8). `Sym`, `semi_u` in [1, 100], `semi_v` in [0.01, 0.02], a quarter. One direction is undecided at `SegmentStraightness`, and the other passes, since `classify_ellipse` takes its phase from the start alone. The first read's head passed both. The README's "one verdict" is said of the facts, and holds for them.
- **R5. An end placed by `landing` from a start with slack can refuse.** DEMONSTRATED (B). A start 0.9 ε above the flat end and its own `landing` refuse from aspect 1e2 up, because the end is then 0.9 ε beside the sharp tip. That follows from reading both ways and I think it is right. It binds the next unit: a verb that builds an ellipse arc has to place its end from the exact phase, not from a slack vertex.
- **R6. The PR body is behind the code.** BY-INSPECTION. As fetched during this read, it still gives the start-only margin `(n − 1)/‖∇n‖`, the lever as "how far the leg reaches", and its checks on `71c621122c`.

## The first read's findings

| Finding | State |
|---|---|
| M1, M2 | **Settled** |
| m1, past the tip | **Settled.** The 300 ε vertex reads 375 ε and the 30 000 ε one 37 499 ε. Both refuse |
| m2, sound flat arcs called inconsistent | **Settled for the landing**: none in C at any ε, nor in P9. A narrow part is left at the other check, which is R1 |
| m3, the lever's comment | **Settled.** The new comment states the lower bound and the aspect·ε, and its argument is right |
| m4, mutants | **Settled.** 21 mutants written for the new code: 19 red. The two that pass change nothing observable today (a chord arc's phases, and the recorded turn), as before |
| m5, "only a whole ellipse" | **Settled** in all three places |
| n1, the arc's own hole | **Settled as a row**, `a-flat-circular-arc-is-a-line-before-its-end-is-held-to-its-landing`. Its numbers match mine |
| n2, a point inside a sharp tip | **Unchanged**, and now part of R1, which is wider |
| n3, the pair refusal comes first | **Open in the PR body** only, which still says the refusal "says that the profile is valid" |
| n4, two arcs of one ellipse | **Settled**, as a *Not yet* on `JointClass::Tangent` |
| n5, unbuilt sentences name no row | **Unchanged.** I ask for nothing |
| n6, `EllipseNearCircle` | Not mine: PR 10422 |
| n7, `raw_door_census` | **Gone.** The row passes on this head |

Style:

- **Settled**: the circle's arguments carried to an ellipse in comments (but R1's sentence is a new one of the kind), `honest()`, `stored_scalars`, `JointClass::Tangent`'s doc, and the repeated panics, now one helper.
- **Partly**: the closures of `classify` (the ellipse's struct of them is gone, the arc's stays), the second `resolves` tail (now shared through `unresolved`), and the `NO_FIXTURE` gates (the straddle is driven, seven are left).
- **Unchanged**: `ArcCheck` beside `EllipseCheck`, the several `EllipseUnbuilt` types in `sweep`, `ellipse_pair_reached`'s `unreachable!`, `sweep_in_range`'s eight arguments, and the 0.3346 in the PR body. None blocks.

## What I ran, and did not

- `profile`: unit tests 99 passed, 1 ignored; `--test all` 805 passed, 1 failed, 1 ignored. The failure is the suite-listing guard, and it names only my two probe files. `geom-core` `arc::` 21 passed. `geom-brep` rows named "ellipse" 33 passed. `editor-core` `mate::reach` 3 passed. `sweep` `an_ellipse_arc_refuses` 6 passed. `work.py lint` ok.
- P1 and P5 at all three ε, P9 too, the first read's `profile` probes too. The other new probes at 1e-9, and P10 at 1e-6 as well.
- `sweep` rows named "ellipse": 64 passed, 3 ignored, 1 failed. The failure is my probe H, which unwraps the validation that now refuses.
- Not run: the rest of `sweep`, `geom-brep` and `editor-core`, all of `topo`, `viewer`, `pncad` and `pncad-py`, the slow tests, the demos, clippy and the gate scripts. The mutants saw only rows whose names hold "ellipse" or "followed", with `geom-core`'s ellipse rows.
