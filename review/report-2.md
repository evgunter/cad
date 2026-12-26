# Second review of PR 10743 (the fixes)

Head read: `ddb9e55254f4c30ae2bbc09fd60ab3ebfb9adfbe`, main merged at
`fde4f9c0ee5`. I read the commits after `5f78ec4403` that are not merges, and
how the merge `0e20af8201a` was resolved. ε is 1e-9 unless said otherwise.

## Verdict: NOT-MERGEABLE-AS-IS

1 MAJOR, 2 MINOR, 3 NOTE, 3 style. Of the first report's four MAJOR findings, M2, M3 and
M4 are closed. M1 is closed for extrudes, and for revolves whose axis is well
away from the joint. It is open for a revolve whose axis passes near a smooth
joint (F1). F1 is a limit that no choice made in the profile alone can remove,
since the profile does not know the axis. If you accept it as a limit, what is
left of it is text that says otherwise.

## New findings

### F1 (MAJOR). Revolved about an axis near the joint, a round leg still refuses where the round drawing builds. DEMONSTRATED

`crates/profile/src/round_leg.rs:204-215`, `crates/profile/README.md:303` and
`:328`.

2,716 smooth joints with no turn drawn, on legs of radius 1, the part 0.001 to 1
from the axis. 716 kept the ellipse. Of the 2,000 that took a circle's arc,
**54 refuse** (`SliverJoin`, `ContactRead::Touch`) and the same drawing with its
ellipses exactly round builds each time. None goes the other way. At ε = 1e-6 one
seed gives 16 of 509. In the 16 I printed, the joint is 0.006 to 0.12 from the
axis and |g| is 0.2 to 0.49.

One of them, with everything fixed but the axis. The turn as built is 0.248 ε
and the vertex's miss 0.211 ε, so the choice reads 0.49 ε:

| joint to axis | 0.0956 | 0.0976 | 0.1046 | 0.1246 | 0.1946 and more |
|---|---|---|---|---|---|
| `ContactRead::Touch` reads, in ε | 1.398 | 1.364 | 1.256 | 1.013 | builds |

These four fit `A/d + B` to three digits, with `A` = 0.158 ε, of the size of the
miss, and `B` = −0.255 ε, of the size of the turn. The miss is divided by the
distance to the axis, so the reading has no bound as the axis nears. Two plain
arcs with no miss do not show it: their least refused turn is the same 0.976 ε
at every distance from 0.001 to 100, for legs that bend apart.

So "the sum bounds what it makes of the two" is false, and "everything read off
the leg afterwards stays within ε" is false for a revolve. The README names an
offset and a shell as readers whose distance no profile knows, and not this one.
Its other exception, a reader's rounding, does not cover it: here ε is about ten
million units of rounding.

`probe_smooth_joints_near_the_axis`, `probe_what_the_near_axis_reads`,
`probe_the_axis_near_the_joint`.

### F2 (MINOR). A path's section is swept up to 1.75 ε off, not within ε. DEMONSTRATED

`crates/profile/src/path/open.rs:349`, against its doc at `:265` and
`crates/profile/README.md:343-344`. `strays` takes the greater of how far a
vertex is off and the frame's turn over the section's reach. A point of the
section meets both, and they add when a bend follows the run.

A round leg, a run of 2.5, a quarter bend and a section reaching 3.5 outward,
g = ±0.45: the far corner of the end section is **1.747 ε** from where it was
drawn, and the near one 0.886 ε. With a run of 2 and a reach of 3 it is 1.528 ε.
The bound that the code does hold is 2 ε. In 145 random paths of two or three
bends with a section reaching 0.7, the worst corner was 1.020 ε off and the
worst path end 0.976 ε.

`probe_the_wide_sections_corner`, `probe_paths_of_several_bends`.

### F3 (MINOR). Three parts of the new choice can be changed with every row green. DEMONSTRATED

| Changed | Where |
|---|---|
| the share is a thirty-second, not a sixteenth | `round_leg.rs:244` |
| the miss is not added to the turn on the second lever, `1/|κ₁ − κ₂|` | `round_leg.rs:252` |
| a second round leg's turn replaces the first's, where they should compose | `path/open.rs:348` |

Each was run alone on `profile` (1,007 rows), and the three at once against the
18 `sweep` and `editor-core` rows about round ellipses and path sweeps, slow
ones included. Three other mutants went red: no share at all, no section reach,
and no mark on the slope. So no row holds the size of the sixteenth, which is
the one number that was measured. The body counts 34 mutants and 32 red, and
does not name these.

## Your questions

**1. The first findings.**

| | Now | What I ran |
|---|---|---|
| M1 | **Open near an axis (F1), closed otherwise** | the ρ × g grid extrudes with no refusal but `EllipsePairUnbuilt`; `probe_bodies`, 489 bodies each extruded, revolved and part revolved at 1e-9 and 44 at 1e-6: none refuses where the round drawing builds, and the faces agree |
| M2 | Closed, but for F2 | `probe_path_sweep_far_end`: worst 0.503 ε, was 225 ε |
| M3 | Closed | the lint is loud for `ellipse(ra, rb)` and quiet for one disc; `probe_the_circle_names_its_zero` |
| M4 | Closed | the sensitivity to one semi-axis is `TangentDegraded`, and −1 as it should be where one variable sets both; the circle's radius and length have slope `NaN` |
| m1 | Closed | `probe_refusal_scan`: 79,600 joints, 36,178 keep the ellipse, no other refusal. The body's numbers |
| m2 | The eight have rows, by inspection. I did not run the old mutants again. New gaps in F3 | six new mutants on `profile` |
| n1 | I was wrong: the branch is reachable | question 4 |
| n2, n3 | As they were, and the body now says so | reading |
| n4 | Closed: the escalation is passed on (`validate.rs`, `round_legs`) | reading |
| n5 | Closed with M2: the sweep reads the turn off the arc it lays (`Leg::swung`) | reading, and the path probes |
| n6 | Closed: `test_paths.py` builds a circle from `ellipse(1, 1)` | reading |

**2. The leftover at ε 1.37e-12: not rounding alone. DEMONSTRATED.**
726 loops, three bodies each, 196 of the loops 40 m in size. 36 bodies refuse
where the round drawing builds, all at 40 m. **None goes the other way.**
Rounding alone would go both ways. At `TangentGapHullSup` both
refuse 75, and the change 34 more.

So rounding takes most of ε at that size, and the turn and miss that the change
adds take what was left. Turning the same loops in place says the same: over 24
places the change refuses in 8 to 17, the round drawing in 0 to 16, and the
change in more in every case.

Two corrections to the body. 34 of my 36 are at `TangentGapHullSup` and two at
`WedgeRead::Wedge`, so it is not the one reader. And "just as the same loop typed
with ordinary arcs does" is true of all 36 and clears nothing: those arcs are
the ones that the change stores. The README's sentence about it is fair in what
it warns of, but gives the cause as the reader's rounding alone.

**3. The sixteenth.**
- *What the turn alone needs.* Bisecting two plain arcs' turn on 61 drawn joints
  and eight builds, the least refused turn is 0.9745 ε, at `ContactRead::Touch`,
  revolved. That needs 2.6 %, so a sixteenth covers it with room. The body's
  "about 3 %" agrees.
- *Is there an input that needs more?* Yes. With a miss at the vertex and an axis
  near the joint, no share is enough (F1). Loops turned to the last turn that
  still takes a circle: 8 of 1,653 builds refuse, all revolved or part revolved.
  In one the turn as built is 0.735 ε and the miss 0.206 ε.
- *Can it be derived?* Not in the profile, for a revolve, since the bound has to
  hold the distance to the axis. For the turn alone I have no derivation.
- *Is it said?* It is said to be measured, in the doc comment and the body. The
  README does not say measured. All three give it as enough but for rounding,
  and it is not.

**4. The near-full branch is reachable, and its row reaches it.** A panic in the
`Err(_)` arm of `circle_for`, and one in its `Escalated` arm, each turn exactly
`a_leg_that_all_but_closes_keeps_the_ellipse` red. n1 and S10 are withdrawn.

**5. The far-end probe, on the merged head.** Worst 0.503 ε over radii 1 and 3 and
runs of 1 to 1,000, or `EllipseLeg`. It holds for the end of the path. For the
section see F2. The PR's path rows pass, 9 of 9 with my copies.

**6. Style**: below.

**The merge.** The hand resolutions in `wire.rs`, `validate.rs` and the test files
keep both sides. I found nothing lost. The 60,000 profiles without an ellipse
answer byte for byte as `fde4f9c0ee5` does (1e-9 only).

## NOTE

- **N1.** `turn_in_metres` reads a neighbour as changed when it is nearly round,
  though it may keep its ellipse for its own reasons (`round_leg.rs:231-234`).
  Harmless while such a pair is unbuilt. It is the safe way to be wrong.
  BY-INSPECTION.
- **N2.** `strays` works out in `profile` how a sweep lays its legs. `swung` is
  shared with the sweep's caller, and the composing of frames is not.
  BY-INSPECTION.
- **N3.** On the grid a leg beside an arc of nearly its own radius builds at
  factor 1 and refuses as unbuilt at 1 ± 0.1 ε. The body says so. It is your
  test's one intended exception, until PR 10614. DEMONSTRATED.

## Style

Changed lines only. Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. The first two matter
most.

- **T1. A bound is stated for readers that were not all looked at (Q5).**
  `round_leg.rs:204-208` says that the sum bounds what each reader makes of the
  turn and the miss. No reader is worked through, and F1 is the one that breaks
  it. `open.rs:265` says ε for a point that meets two terms and reads the greater
  (F2). It is the class of S2 in the first report: prose that proves a tolerance
  against the readers in hand. `sure`
- **T2. The gate table is behind the code (Q4).** `validate.rs:138` gives
  `EllipseRoundEnds` as the greatest of three readings, the turn alone among
  them. The code adds the miss to the turn, and a sixteenth. Whoever checks the
  gate from the table gets another number. `sure`
- **T3. One argument is told in full twice (Q1, Q2).** The two levers, the sum,
  the sixteenth and the one-circle exception stand at length in the README
  (`:318-335`) and again on `turn_in_metres`, in other words. They already
  differ: only one says that the share is measured. `likely`

S1 to S6 and S8 are answered. S7 (one `None` for several reasons) and S9 (a
measurement argued in a comment) stand as they were, both `unsure` then and now.
S10 is withdrawn.

## What I ran, and did not

`CARGO_INCREMENTAL=0`, my own target directories. Probes: `crates/sweep/tests/review_10743.rs`
(built at opt-level 2), `crates/editor-core/tests/review_10743.rs` and
`review_10743_path.rs`, `crates/profile/tests/review_10743_diff.rs`. Earlier
probes that hold again: `probe_locus` (worst 0.507 ε), `probe_joint_census`,
`probe_start_and_way` (1,956 loops, none differs), `probe_boxes`,
`probe_lofts_and_faces`. `profile` under nextest `--profile ci`: 1,007 of 1,007.

Not run: `sweep` and `editor-core` in full, the Python suite, clippy, the doc
gate, `profile` at a second ε, and the lane's 34 mutants. The golden keys I did
not check.
