# Review of PR 10743: a nearly round ellipse leg is stored as a circle's arc

Head `5f78ec4403`, against main at `5038de1a29`. FULL, one reviewer.

## Verdict: NOT-MERGEABLE-AS-IS

4 MAJOR, 2 MINOR, 6 NOTE.

The choice itself is careful. The arc stays within ε of the ellipse in a
closed profile, the forms do not depend on the loop's start or direction,
and no profile without an ellipse reads differently. What breaks is what the
circle does afterwards. It has another tangent at its ends, another slope in
the semi-axes, and a reason for being a circle, and each of the three is lost
by something downstream. Two of the four MAJORs are silent wrong answers.

Every rate in this file is of my own draws, which lean toward hard cases. No
rate says how often a user would meet one.

## MAJOR

### M1. A leg that took a circle's arc beside another arc validates, and then refuses to extrude or revolve (claims 2 and 4). DEMONSTRATED

`crates/profile/src/round_leg.rs:123-130`, reasoned at `:94-101`.

Input: the unit ellipse with `semi_u = 1 + g·ε`, from E = −0.6 to E = π/4, met
exactly smooth, bending the same way, by an ordinary arc of radius ρ. The
drawing has no turn at that joint.

| g | refuses at ρ |
|---|---|
| ±0.45 | 0.8, 0.9, 0.95, 1.05, 1.2, 1.5 |
| 0.2 | 0.9, 0.95, 1.05, 1.2 |
| ±0.1 | 0.95, 1.05 |
| 0 and 0.02 | none |

ρ = 0.3, 0.6 and 3 build throughout. ε = 1e-6, 1e-9 and 1.37e-12 give the same
pattern. The text at 1e-9:

> an Euler operation refused: edge 6v1's description does not certify: the
> normal-parallelism defect at sample 1 escalated: margin 1.7999999e-9 lies
> inside the ambiguity band (1e-9, 1e-8). There is no way through: this is a
> kernel defect; report it

The change of form turns the tangent at the end by `(g/r)·sin 2E`. The
`2g + t` test reads that turn over the leg's own radius. The certificate that
refuses (`CertifyRead::TangentNormalParallel`) reads it over a lever that grows
like `r₁r₂/|r₁ − r₂|`, so an arc of nearly the same radius has no bound that
`2g + t ≤ ε` gives it. The sweep's own first-order wedge is satisfied.

Main refuses in the same places when an ordinary arc is *drawn* turned by that
much. Here nobody drew a turn: the change of form makes it. The body's "this
refusal happens on main today with ordinary arcs" is about a drawn turn and
does not cover this.

Over random bodies (`probe_bodies`, three seeds, about 50 bodies each), extrude
refused in 5, 5 and 7 cases where the same drawing at g = 0 builds. Revolve and
part revolve gave 4 to 7. Where both built, the face counts agreed and tier 3
passed. A loft of the same section builds and passes tier 3 (`probe_lofts_and_faces`).

Seen: the PR's row for this (`a_round_leg_between_walls_builds_smooth`) puts
lines beside a quarter arc that runs between axis ends. There `sin 2E = 0`, so
the change of form turns nothing.

### M2. A path sweep places everything after a round leg wrongly, without a word (claim 1, and so the unit's "within ε, its ends and its joints included"). DEMONSTRATED

`crates/editor-core/src/eval/wire.rs:6947` and `:6968-6981`;
`crates/profile/src/path/open.rs:240`.

Input: a line of 1 m, an ellipse leg from E = −90° to E = −45° at size r and
factor `1 + g·ε/r`, then `.tangent().line(run)`. How far the end cap's middle
stands from the end of the path as drawn, at g = ±0.45:

| r | run | off by |
|---|---|---|
| 1 m | 1 m | 0.503 ε |
| 1 m | 10 m | 2.485 ε |
| 1 m | 100 m | 22.7 ε |
| 1 m | 1 km | 225 ε |
| 3 m | 1 km | 75 ε |

It is 0 at g = 0. At g = 0.6 the leg is an ellipse and refuses. `path_legs`
turns the frame by the arc's sweep, which is the ellipse's sweep in the
*anomaly*. The drawn tangent turns by another angle, up to `g/r` away, and each
later leg is laid out in the turned frame. In a closed profile every vertex is
stored, so the same difference stays under ε/2. A path has no stored vertices
to hold it. Joints stay as written, so nothing reads the disagreement.

`a_round_ellipse_arc_sweeps_as_a_circles` uses a quarter turn between axis ends,
where the difference is zero, and compares volume only.

### M3. The zero that chose the circle is dropped, so a coincidence that rests on it reads as proven (`crates/geom-core/README.md:263`, EX3; DESIGN `[coincidence.structural]`). DEMONSTRATED

`crates/profile/src/round_leg.rs:130` asks `decide(..)? != Sign::Zero` and
keeps only the sign. `mean_circle` (`:51-57`) goes on with the leg unmarked.

- At the profile (`probe_the_circle_names_its_zero`), with the semi-axes two
  variables that are both 1, every zero of the arc reads as discharged.
- In a document (`probe_lint_on_two_sizes_that_agree`), `ellipse(ra, rb)` under
  `ellipse(rb, ra)`, extruded and united. The `CarrierLadder` row that calls the
  two walls one cylinder, and the `CensusAtRest` row, are both **quiet**: the
  lint takes them as established. They hold only while `ra = rb`, which nothing
  in the document says. One vertex row is loud.
- Control: `disc(ra)` under `disc(rb)` is loud on every `CarrierLadder` row, and
  `disc(ra)` under `disc(ra)` is quiet.

Other forms taken on a zero are marked and have rows for it:
`crates/profile/tests/a_segment_names_the_zero_its_verb_chose_it_on.rs` and
`crates/sweep/tests/a_form_names_the_zero_it_was_chosen_on.rs`.

### M4. At the circle, a sensitivity to a semi-axis is wrong, and the answer is given as a derivative (claim 5). DEMONSTRATED

`crates/profile/src/round_leg.rs:54`; `crates/profile/src/validate.rs:2873-2905`.

Input (`probe_the_sensitivity_at_the_circle`): `ellipse(a, 1)` with `a` a
toleranced variable at 1, extruded, and the gap from its wall to an edge that
stands 0.5 beyond the end of `a`. The gap is `1.5 − a`, so its slope is −1.

    ellipse:  Derivative { value: -0.5, chamber: LocalOnly }
    disc(a):  Derivative { value: -1.0, chamber: LocalOnly }

The mean radius moves at ½ in every direction, while the ellipse moves at 1
along `a` and 0 across it. At the profile (`probe_the_derivative_at_the_circle`)
the stored radius has slope 0.5 and its own first vertex slope 1, so the vertex
leaves its carrier to first order. A leg over E = 0 to π/4 has a length slope of
0.393 where the ellipse's is 0.143.

DESIGN (`docs/DESIGN.md:441-447`) asks that a choice be "checked at the lane
scalar to stay the same over the box", and "at a `Dual` the box is the
neighbourhood its tangent speaks for". A neighbourhood that moves `a` alone
holds ellipses. Over an `Interval` the recorded circle refuses there, as it
should; at a `Dual` it holds. The PR's own row asserts that it holds
(`crates/profile/tests/round_leg.rs`, `a_replay_keeps_the_recorded_form`,
`Dual::new(1.0, 1.0)`). A stack-up over `a` would take half of its spread. I ran
`sensitivities`, not `stackup`. Neither PR 10422 nor this PR's
body names the cost.

## MINOR

### m1. A round leg can make validation itself refuse (claim 4). DEMONSTRATED

`crates/profile/src/validate.rs:2873`, then the pairs. A thin window of smooth
joints with another arc gives `Escalated ContactAtSharedVertex`, at margins from
1.0010 to 1.0098 ε. Example: g = ±0.45, E from −0.6 to π/4, ρ = 0.69, same side,
no turn. 43 of 79,600 scanned joints; 4, 3 and 4 of 20,000 drawn ones at ε =
1e-9, 1.37e-12 and 1e-6. At 1e-6 another 11 escalated on `CarrierCirclesIdentity`
where the same drawing at g = 0 validates. "Nothing refuses for being nearly
round" is false as worded, in the body and on `crates/profile/README.md:287`.

### m2. Eight parts of the choice can be changed with every row green (claim 11). DEMONSTRATED

23 mutants of `round_leg.rs`, `validate.rs` and `path/open.rs`, each on `profile`
(950 rows). 9 went red, 14 stayed green. One of the 14 is two of the others
together. Of the other 13, two change nothing (`t` over the lesser semi-axis; a
corner that reads zero) and three are a panic in a branch, which says only that no row reaches it: an undecided `as_circle`, one
near a full turn, and an answer that is no arc. These eight are real gaps:

| Changed | Where |
|---|---|
| the vertices' distance off the circle is not read | `round_leg.rs:126-127` |
| the landing's miss is not read | `round_leg.rs:128` |
| **`t` is taken over the joint's shorter arm, not the leg's radius** | `round_leg.rs:124` |
| a corner loses `2g`, not `3g` | `round_leg.rs:135` |
| a recorded ellipse is asked again, and may become a circle | `validate.rs:2876-2882` |
| the refusal names the wrong turn on a reversed loop | `validate.rs:2891-2895` |
| a path's leg is chosen without its joints | `open.rs:271` |
| a path's corners are read as smooth | `open.rs:247-249` |

I also ran the first four and the seventh, all applied at once, against the PR's
sweep rows and path rows: 5 of 5 and 7 of 7 still pass. The other three were run on
`profile` alone. The third is the point that the body argues longest for ("`t` is
needed ... at the arc's radius"). It was found by a run by hand, and no row holds
it. The body names one untested branch, and these are others.

## NOTE

- **n1. "Too near a full turn" does not look reachable at `f64`**
  (`round_leg.rs:106`, `:144-148`). The mean lies between the semi-axes that
  the ellipse's own check already held against the turn. The body says that no
  test reaches it. The doc comment and the README present it as a real case.
  BY-INSPECTION, and a panic put in the branch is hit by no `profile` row.
- **n2. A true circle keeps its ellipse beside a slightly turned joint.** At
  g = 0, `t` alone can pass ε over a large radius, where the joint read smooth
  over a short arm. In `probe_lift`'s draw at g = 0, 270 of 4,000 loops refused
  `EllipsePairUnbuilt`. The body explains why `t` is there. "At and near 1 it now
  validates" is still too strong. DEMONSTRATED.
- **n3. The choice is sensitive to rounding for a large leg beside a tiny
  one.** 5 of 4,000 lifted loops replay to the same table within 1e-12 and then
  take the other form (size 40, neighbour radius 0.017). `t` is levered from the
  small leg's rounding to the big one's radius. DEMONSTRATED.
- **n4. `round_legs` drops an escalation of `one_circle`**
  (`validate.rs:2920`), so the joint keeps "two carriers" where the kernel could
  not tell. The sweep's `wall_runs` rests on validation having settled that. I
  found no input that reaches it wrongly. BY-INSPECTION.
- **n5. At a corner beside a round leg, `path_legs` mixes forms.** The corner's
  turn is read from the tangents as drawn (the ellipse's) and the leg is the
  circle's (`wire.rs:6954`). It is the same cause as M2. BY-INSPECTION.
- **n6. A Python row was lost.** `test_paths.py` drops the refusal of
  `ellipse(1, 1)` and puts nothing in its place, though the stub now promises
  "The two may be equal, and then it is a circle". BY-INSPECTION.

## The claims

| # | | What I ran |
|---|---|---|
| 1 | **Broken** for a path sweep (M2). Held for closed profiles: worst 0.507 ε over about 9,900 converted legs at each of three ε | `probe_locus`, carrier to carrier both ways; `probe_path_sweep_far_end` |
| 2 | **Broken** (M1) for extrude and revolve. Loft held on the 15 cases tried | `probe_joint_census`, `probe_smooth_arc_extrudes`, `probe_bodies`, `probe_lofts_and_faces` |
| 3 | Held | `probe_start_and_way`: 1,956 loops with two round legs in a row, from every start and both ways, none differs. A joint that two changed legs share turns by at most ε by the derivation |
| 4 | **Broken** as worded (m1, and M1 later in the build). In band the ellipse stays | `probe_one_leg_and_an_arc`, `probe_refusal_scan` |
| 5 | Held over an `Interval`: of 3,000 boxes, all 1,562 with a round record and only round members gave the circle, and all 1,028 that leave the circle refused `SegmentShape`. **Broken** at a `Dual` (M4) | `probe_boxes`, `probe_the_derivative_at_the_circle` |
| 6 | Held. 60,000 drawn profiles without an ellipse, at each of three ε: answers, texts and guided replays are byte for byte the same on base and head. That the golden key moved in order alone I did not check | `review_10743_diff.rs`, built apart on each commit |
| 7 | Held by inspection for readers that compare or name. A search for the removed names and for `.legs()` finds no reader that the body leaves out | search and reading |
| 8 | Held. Of 4,000 tables, those that lift replay to the same vertices and answer, but for n3. About 625 mismatch at g = 1000 and g = 10⁶ at the same rate, so that is no part of this change | `probe_lift` |
| 9 | Held for who asks: `wire.rs:6947` is the one caller that builds. **Broken** within that build (n5, M2) | reading |
| 10 | Broken where M1 bites. Otherwise held: the face count is the same at g from −0.49 to 0.49 for a half and its chord, a half and an arc, and two halves, and equals the round control's in every random body that built. Names at the solid not run | `probe_lofts_and_faces`, `probe_bodies` |
| 11 | Held in the main; gaps in m2 | `review/mut.py` |

## Departures from the unit

Reported in the body: the verbs do not call the function; an open path makes the
same choice; `t` is over the leg's radius. Each is sound as a place to choose.

Not reported:

- the unit asks that a leg be an arc only where one stands in "its ends and its
  joints included". On a path, the end of everything after the leg is off (M2);
- "A slider that takes the factor through 1 rebuilds at each value" fails for
  M1's profiles, which build at 1 and refuse at 1 ± 0.1 ε. Outside the circle
  they refuse as unbuilt, which the body does say.

The README changes under `crates/profile/` follow Ev's answer on PR 10422, and I
found no new decision in them. Two of its sentences are not true as written
(M1, m1: "no arc refuses for being nearly round", "rebuilds at each value").

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only for `round_leg.rs`,
`validate.rs`'s step list and the profile README's arc section.

**The ones that matter most: S1, S2, S3.**

- **S1. The rows for the change of tangent stand where it is zero (Q3).**
  `crates/sweep/tests/a_round_ellipse_sweeps_as_a_circle.rs` (the leg between
  walls), `crates/editor-core/tests/a_document_sweeps_along_its_path.rs` (the
  round leg), `crates/profile/tests/round_leg.rs` (`half_and_slot`, and the path
  row). Each runs its ellipse between axis ends, where the ellipse's tangent and
  the circle's agree exactly. The class is a test about a small difference, posed
  where the difference vanishes. M1 and M2 both sat behind it. `sure`
- **S2. A bound argued for one reader is stated for all (Q5).**
  `round_leg.rs:94-101` and `crates/profile/README.md:301-307` say why `2g + t`
  is enough, over "the leg's radius ... because a swept wall's wedge is read
  there". That is one of the things that reads the joint. The class is prose
  that proves a tolerance against the reader in hand and names no other. `sure`
- **S3. A decision's sign is taken and the decision thrown away (Q7).**
  `round_leg.rs:130` and `:140`, and `validate.rs:2920`. Nothing in the type of
  `decide` tells an author who picks a form on a Zero that the numbers owe a
  mark, and M3 is what follows. Other sites that choose a form through a bare
  `!= Sign::Zero` would be worth one search. `likely`
- **S4. A leg's joints are put together twice (Q1).**
  `validate.rs:2862-2871` and `path/open.rs:247-270` each build `LegJoint`s, with
  their own idea of which ends exist, what smooth means and what an unreadable
  neighbour does. One keys on the `tangent` list, the other on `JointKind`. They
  agree now, and nothing holds them to it. `likely`
- **S5. The circle is worked out twice for one leg (Q1, Q7).** `circle_for`
  builds the arc, `round_legs` stores it, and `canonicalize_loop`
  (`validate.rs:3149-3162`) then throws it away and builds it again from the
  ellipse, through a `Vec<bool>` indexed by an `if reversed` in a subscript.
  `round_legs` works the same reversal out for itself at `:2876`. `likely`
- **S6. "The radius" is four different lengths (Q5).** The README and doc
  comments say the leg's or the arc's radius. `circle_for` levers `t` by
  `semi_max()`, stores the mean, and says elsewhere `g/r` with `r` the mean. The
  gate table in `validate.rs` does say "the greater semi-axis". Harmless in size,
  and a reader who checks the bound has to notice it. `sure`
- **S7. `circle_for` has three ways to say no (Q7).** `Ok(None)` for "not an
  ellipse", "not round", "a corner is too near", "too near a full turn" and an
  arm that no input reaches; `Err` for undecided, which the free build turns
  straight into `None` by `unwrap_or(None)`. A caller that wanted to say why a
  leg stayed an ellipse could not. `unsure`
- **S8. A sentence outlived its reason (Q4).** The module comment says "so no arc
  refuses for being nearly round" (`round_leg.rs:4-5`), as do the README (`:287`)
  and the heading of `tests/round_leg.rs`. Each infers it from the ellipse being
  exact, which covers the leg that *stays*. `sure`
- **S9. A measurement is argued in a comment (Q2, Q6).** The `golden` note in
  `crates/editor-core/tests/m10_6_ci_rows_interval.rs` argues in a comment that
  no row or verdict differs, from a run made once by hand. Nothing goes red when
  that stops being so. It is the same shape as the notes above it there, so the
  class is that file's. `unsure`
- **S10. A disclosed cost has no row (Q6).** The body discloses the untested
  "too near a full turn" branch and schedules nothing for it. By n1 it may be
  unreachable, which is another answer than untested. `likely`

## What I ran

Locally, with `CARGO_INCREMENTAL=0`, base and head in target directories of
their own.

- My probes, on this branch: `crates/sweep/tests/review_10743.rs`,
  `crates/editor-core/tests/review_10743.rs`,
  `crates/profile/tests/review_10743_diff.rs`. They print and mostly do not
  assert. `DRAWS`, `SEED`, `G` and `ANSWERS` set them.
- ε = 1e-6, 1e-9 and 1.37e-12 for the locus, joint census, M1 and claim 6. The
  rest at the default alone.
- The PR's own rows at head: `profile`, `--lib --test all`, `ci` profile, 950 passed; the
  five of `a_round_ellipse_sweeps_as_a_circle`, passed; the seven of
  `a_document_sweeps_along_its_path`, passed.
- `review/mut.py`: the mutants on `profile`. `review/mut_rows.py`: the combined one
  on the sweep and path rows, which this branch builds as binaries of their own.

**Not run:** the rest of `sweep` and `editor-core`; `pncad`, `viewer`, the
Python suite, clippy, the gate scripts; the whole-range check in the editor;
`stackup`, `drive` and `monte_carlo` on a round leg; `Sym` beyond the zeros of
M3; names at the solid through 1; a loft beside lines or at an angle.
