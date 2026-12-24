# PR 10265, confirmation of the fix pass

Head `6f416b44d23`, fix pass `c018bed8f..6f416b44d23` less main. Bodies in metres, ε 1e-9, unless said. "Row" is
a tracker row.

**Verdict: APPROVE-WITH-FIXES.** M1, M2 and M3's code faults are gone, and nothing I ran imported a wrong body.
Before the merge:

1. The gate is red on this head (F1). The lane pushed the fix as `99825165056` while I worked. I read its diff
   and did not run the sweep on it.
2. Main (`57c4f8391cb`) conflicts in `build.rs`, `entities.rs`, `error.rs` and `lib.rs`. The evidence here does
   not cover that merge.
3. F2 to F4: one false refusal text, and text in the rows and the body.

## The earlier findings

| finding | now | on what evidence |
|---|---|---|
| M1 loops run back | fixed | 44 of 46 generated bodies import with the native census, each within the two pads (worst 1.3e-10 relative). `ruled_07` and `ruled_23` refuse as their row says |
| M2 sphere zone | fixed | nine zones at native volume, and a pocketed one with its axis run back |
| M3 gates | fixed as reported, and the class came back | F1 |
| m1 NaN | fixed, for the right reason | below |
| m2 seam margin | fixed | rings 5.8 to 6.27 rad wide on a cylinder and a frustum, 12 seams each: 144 of 144 |
| m3 `EdgeSection` | fixed | the lever offered works: shaft refuses at ε_in 1e-6, imports at 1e-7 |
| m5 stated bound | half | F2 |
| m4, m6 | fixed | the closures and the new text are true; F4 is about a new row |
| b. gripper text | fixed, lever only mostly true | F3 |
| c. rods | fixed | difference/pads: 2.2e-17/1.1e-13 m³ at 1e-9, 4.8e-14/9.9e-11 at 1e-6 |
| a, d, n1, n2, n3, S1, S5, S7, S9 | fixed or stated | read; claim 7 for a |
| S2, S3, S6, S8 | filed as a row; mostly fixed (St2); replaced by F2's reading; not changed and not mentioned | read |

## New findings

**F1. MAJOR. The lint job, and so `gate ok`, is red.** DEMONSTRATED, sure. `scripts/payload-rung-sweep.py
--check`: "NEW payload rung, on no curated list: BuildRead at crates/step-import/src/error.rs:63". It reproduces
locally. The sweep is run by `scripts/run-gates.sh` and is not in `scripts/gates/`, so the body's "every script
in `scripts/gates/`" is true and missed it. This is the second time (M3) that the local gate run was not the
gate.

**F2. MINOR. `BetweenSamples` speaks where the geometry is decided, and its lever does not work.**
`chart.rs:571` (`beside_a_side`), `:453`, `:481`. DEMONSTRATED, sure. A ring turned the same way as its outer
bound is a contradiction (`OrientationContradicts`). It is reported instead as "two bounds so near each other
that the points the import samples them at do not say which holds which. Recourse: state one bound as the
FACE_OUTER_BOUND" when the ring starts within half a sample step of a rim (on a rod of radius 1: 0.15 and
nearer; at 0.25 the true text is given), and for a pocket in a torus wall. The sides there are rims, straight in
the chart, so the samples miss nothing. Doing what the text says then refuses elsewhere, as it must. It also
takes the refusal out of `decided`, so with a stated bound m5's fix is off in that zone and a later gate has to
catch the file. One always did.

**F3. MINOR. The march's exit is not a coarse-band refusal, and a smaller tolerance does not always answer it.**
DEMONSTRATED, sure. One import at each of 25 run ε:

| file | refuses at the march's exit at | does not at |
|---|---|---|
| custom shaft | 1.2e-9, 2e-9 (and 1e-8, 1e-7) | 1e-9 and ten values below; 1.1, 1.3, 1.5, 1.7, 1.9, 2.1, 2.3, 2.6, 3, 4, 5 and 7e-9 |
| gripper | 1.1e-9 (and 1e-7, 1e-6) | the other 24 |

So it turns on where one march step lands, and going from 2e-9 to 1.2e-9 refuses again. The body ("refuses at
1e-8, 1e-7 and 1e-6, where its 0.1 mm hole is at most ten thousand bands across") and the row
`an-edges-section-is-cut-at-the-edges-own-end-and-refuses-at-a-coarse-band` say otherwise; at 1.2e-9 the hole is
over 80,000 ε across. The wild pins at 1e-9 have refusals 10 to 20% of ε
away.

**F4. MINOR. The statement the lane left out is legal, and the class is wider than its new row.** DEMONSTRATED,
sure. On a sphere every loop has a disc on each side, so nothing in the geometry makes one bound the outer one.
Which bound winds is a fact of the axis the file places the sphere on. The lane's own rule in `decided` says the
same for bounds that do not nest. One cap with a pocket, the pocket stated outer: refused as a contradiction on
its own axis, and right on 11 of 20 tilted axes. The row filed in `99825165056` covers the door in `face`.
`outer_bound_index` (`entities.rs:1726`) has the same fault: a small cap whose sphere is placed on an axis
square to it nests its two bounds, and says "not the bound its own geometry makes outer - the file contradicts
itself". It never gives a wrong body. The refusal is right on a cylinder and a cone, and I would keep it for a
ring beside a torus's rims.

**F5. MINOR. The torus half of the `decided` exception lets nothing import.** `chart.rs:101`. DEMONSTRATED,
sure. A one-face torus with two pockets, its seams left out and one ring stated outer, is a legal face. All 6
legal statements pass the reader and refuse at rest: "a hole in a face is wound the same way as the face", a
defect text for a sound file. Nothing mints a seam on a torus with no rim. The row on faces that leave no seam
does not list it.

**F6. NOTE. Unstated bounds on a sphere refuse though any choice is right.** `outer_bound_index`. DEMONSTRATED,
sure. A bored ball with no flag, or both, refuses with "no unique answer" on most axes. By the lane's rule any
of its bounds may be taken. No row says so.

**F7. NOTE. `project` can miss a foot on a very flat loop.** `periodic_nurbs.rs:869`. DEMONSTRATED, sure. 9600
points against a dense scan, both senses: 15 were not the nearest, all on loops flattened to 2%, up to 0.06 off
on a unit loop, some for a point on the loop itself. The parameter was right for the foot returned in all 9600,
and always on the turn. It is the clamped projection's one seed, older than this PR, and only the `Edge` case is
asked again. It would cost a refusal, not a wrong body.

**F8. NOTE. "Every fold of distances keeps a NaN" is not so.** BY-INSPECTION, sure of the code, unsure it is
reachable. `chart.rs:435` puts `metric_floor`'s kept NaN through `f64::min`, which drops it; `:470` and `:595`
drop one too, and so do the nearest-of folds at `build.rs:1052` and `singularity.rs:1073`.

**F9. NOTE. The NaN is no longer chosen, and is still made.** `generators_through` still returns a circle whose
frame is NaN. The row was narrowed to the overflow half, which leaves that producer with no row. DEMONSTRATED,
sure.

## The claims

1. **Holds**, with F7. No stored-sense foot is left: `whole_loop` and `whole_net` have no reader in
   `step-import/src`, and those in `geom-brep` that I looked at read hulls or speeds. The turn past the start
   matters: without it 665 of the 9600 points miss. No import I ran needs it; the unit test in `geom` holds it.
2. **Holds.** A cone band on the mirror nappe, not run before, also imports.
3. **Holds.** See m2. I found no edge wrongly called clear.
4. **No wrong body.** With two bounds on a sphere the region between them is the only one that touches both, so
   the flag picks a representation and cannot pick the complement; two rims on a torus are settled by winding
   and sense, not by the flag. I tried every flag subset with reversed loops and every sense flip on cylinder,
   cone, torus (one face and two), torus band, cap, zone, two and three rings in a ball, and a round void with
   two ducts, on up to 68 axes. None gave another volume. On a plane, where samples cannot tell a washer's hole
   from its rim, stating the hole outer reaches the at-rest gate, which refuses it. So the guarantee is that
   gate's in part, and not the reader's alone (F2).
5. **Right, for the right reason.** At the pole the candidate meridians read NaN and 4.5e-3 m. The one taken
   comes from the printed middle at 6e-19 m, its rival there standing 2.3e-3 m off. With the old fold put back
   in `held_gap` alone the NaN candidate reads 0 and the row goes red. I checked the closed form by hand.
6. **`BoundRole`: holds. `SectionInBand`: true, and its lever works. `BetweenSamples`: F2.**
7. **Not luck at this length, and not a contract.** 79 trips repeat the same 12 exactly, so 13 cover the cycle.
   At 2e-10, 5e-10, 7e-10, 1.5e-9 and 4e-9 (39 or 59 trips each) neither the step nor the drift passed ε; the
   worst was 0.996 ε, at 1e-9. That fits samples let go anywhere inside the zero band and then snapped, which I
   infer. `[tolerance.boundary]` promises the body within ε, not the n-th printed sample, and nothing promises
   the drift. The test is a fair pin; its comment should not be read as the principle.
8. **Holds**, at 1e-9 and 1e-6.
9. **Rows:** closures true. F3, F4, F5 and F9 are what is missing or false.

## Style

Exercised: Q1, Q2, Q3, Q5, Q7. The first two matter most.

- **St1 (Q7), sure.** `error.rs:779`: an undecided reading is rendered as `RefusedArm::SignCertain(None)` to
  keep a value out of the ending. The type is told something false to get a string, and `[tolerance.recourse]`
  never offers a tolerance where the sign is certain.
- **St2 (Q1), sure.** The role is a type and position still carries it: `outer_edges`, `spoke_azimuth` and
  `splice` in `singularity.rs`, and `wall_inversion` in `normalize.rs:744`, read `loops[0]` as the outer bound.
- **St3 (Q1), likely.** `FACE_OUTER_BOUND` is judged at two doors, `face` and `outer_bound_index`, with their
  own texts. F4 is in both, and the row found one.
- **St4 (Q2), likely.** `beside_a_side` rests on "a boundary arc no longer than √2 times its side", which
  nothing checks, and `near` is a flag threaded through `infer_outer` that rewrites two answers after the fact.
- **St5 (Q5), unsure.** The test file's header says every statement imports. On a sphere a stated ring does not,
  and no row there says so.

## What was run

- The first review's probes and mine, in an optimised build of this head.
- Three mutants: the fold in `held_gap`, the fold in `description_gap` (the witness stays green), and no turn
  past the start.
- Read on the hosted runs for this head: kernel, slow set and mesh budget green; lint red (F1); the closure's
  15873 tests pass and the job is red on the cost of one `editor-core` row, which this PR does not touch.
- Not run: the lane's suites, the third-party files (not in the tree), interval, and anything on `99825165056`.

`confirm-probes.patch` applies to this head. It holds both sets of probes and the mutants, which are switched by
`MUT_HELD`, `MUT_DESC` and `MUT_PAST` and are off by default. `SHOW` prints the candidates of claim 5.
