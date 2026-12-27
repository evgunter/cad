# PR 11816 at `10ff9c0ada`: an uncut lofted wall is read once along its strips

**APPROVE-WITH-FIXES.** No wrong bracket and no lost answer. Eleven slow rows of
`sweep` go red and have to be re-based before it lands. Main is `047cc094a5`, the
merge's other side. ε is 1e-9 unless said.

## MAJOR

None.

## MINOR

**m1 (sure). Eleven slow rows are red, green on main.** Each needs a lofted wall
that takes rounds, or that stays open at the wall, and that wall now settles at its
first read. The numbers they print are right. Each was run alone in its process.

| Row (`crates/sweep/tests/`) | Red at |
|---|---|
| `a_lofted_lens_blade_certifies_its_sign.rs:232`, the round tube | 1e-9, 1.37e-12 |
| `sign_walk_plus_v.rs:759`, a claim refines a quadrature face | all three |
| `sign_walk_plus_v.rs:424`, the gate certifies a sign | all three |
| `sign_walk_plus_v.rs:660`, every open solid past the resolution | all three |
| `sign_walk_plus_v.rs:571`, the narrower bracket | all three |
| `sign_walk_plus_v.rs:210`, a relation run out at the wall | 1e-9, 1.37e-12 |
| `sign_walk_plus_v.rs:326`, an undecided sign | 1e-9, 1.37e-12 |
| `a_continuation_spends_its_budget_past_the_gates_rounds.rs:40` | all three |
| `review_volume_tolerance.rs:115`, told under a budget | all three |
| `tcost_k3_certificate.rs:902`, a refusing arm | 1e-9, 1.37e-12 |
| `tcost_k3_certificate.rs:666`, a multi-solid certificate | all three |

Main: all eleven green at 1e-9; the last four and the tube at the other two ε as
well; the `sign_walk_plus_v` rows were not run there. These rows hold the sign
walk's refinement, the continuation and the stop at the budget. They want a wall
that still takes rounds (weights that move along `v`). A pin on the new answer
would leave that machinery with nothing to go red. Not run, and of the same kind
by their text: `step-import`'s `tcost_k3_import_certificate`, `editor-core`'s
`emit_topo.rs:7699`.

**m2 (sure that it is wider; unsure that a user can reach it). Over control points
that are boxes the strip can be wider than main's rounds, and stands at its floor**,
so no round narrows it. Of 24 nets with boxed points, 6 are wider, the greatest
2.7 times (`review_lane 13 1 6`: 8.9e-5 against 3.3e-5). A row's coefficients
bound each product over the whole span, where the midpoints read it point by
point. A loft of arcs does not reach it: at `Interval` and `Sym<Interval>` it
refuses `CarrierWeightNotAPoint`, on main too. A lifted or boxed spline wall may.

## NOTE

- **n1 (sure). Some cut bodies' pads grow**, up to 3.1 times: 30 of the 283
  volumes with a pad. The measure stops where the whole surface meets the resolution.
  An uncut wall now adds no width, so the cut faces stop a round sooner. They still
  meet what was asked. "No pad larger" is not so.
- **n2 (sure). `volume ± volume_pad` is not a bracket of the volume**, and the pad
  no longer hides it: the midpoints are summed at `f64` (`topo/src/props.rs:6067`),
  and the type's docs say that no pad states that. In 224 closed forms it never
  showed: the 6 misses, at most 1.2e-13 of the volume, are millimetre bodies stored
  10 m off, whose control points' own rounding is worth up to 9e-13.
- **n3 (sure). Weights that a strip does not settle cost width at one budget**: the
  deleted arm got further there. Net 1114 (weights 1e5 apart) is 3.5e6 wide against
  5.5e4 at 6e5 units; neither is of use. Its failed try is paid again each round.
- **n4 (sure). From `v`-degree 5 up no strip is taken**; those walls read as on main.
- **n5 (sure). Faults of mine that no row of `geom-brep` caught**, by the `quad` rows
  of the crate and `cert5`, `review_6092`, `review_r1` (the first), or the
  `rational`, `patch`, `run` and `series` rows with `cert5` and `review_r1` (the rest):
  - the boundary defect's pad dropped where strips are read. This one is soundness:
    a wall whose images stand off its rectangle would be too narrow;
  - the remainder dropped where a panel is added (`series.rs`). Also soundness, if
    under 2⁻⁴⁶ of the integrand. The panel's own row stays green;
  - the certified filter, `next_cost`'s try, the tries in `cost`, and the trimmed
    lane's `AreaReads::Held`: cost, or a refusal for an answer.

  Caught: the inner rule short, the share dropped, a series settled too soon, an
  answered cell uncharged, weights nearly still taken as still.

## What was asked, and what was found

1. **The pad is true.** 281 random nets against Gauss's rule at 300 bits, halved
   until sure: no miss. They hold `u`-degrees to 31 and `v`-degrees to 9, up to 416 cells, weights
   read by strips to 8e6 apart, sizes 1e-6 to 1e6, offsets to 1e6 sizes, walls 1e-9 thin, knots 1e-15 apart,
   parts of a wall, both orientations. Closed forms: cylinders, cones both ways,
   slabs, needles, 1e-3 to 1e3, 1 to 4 arcs, leaning, at home and 10 m off.
2. **"Still along `v`" is exact**: every weight of a row the same `f64`. One ulp off
   takes the rounds and answers as main does; so do weights along `v` alone, and
   boxed weights. `Interval` and `Sym` read the same nets; a dual has no such lane.
3. **The deleted arm**: only the walls of n3 go to cells, and none refuses.
4. **Paired.** Area is the same in every bit on 217 nets. Random Booleans: 292
   volumes on both sides, none lost, none apart. Time: median 1.0; the pairs that
   looked slow tie within 2% on a quiet machine. The lane alone takes a thirtieth to four fifths
   of main's time where a strip is read, at a budget of 6e5 units.
5. **The new `unreachable!`** in `Quotient::area_over` is not reached: both sides
   ask one `settled` of one value.

**Rows run**: `geom-brep`'s `quad`, `cert5`, `review_6092`, `review_r1`, slow ones
included (red: the two probes that are red on main, and `a_far_quadric_pair`, which
has a row in `work/green`); 514 of `topo`'s volume rows, slow ones included, green;
some 300 of `sweep`'s, red as m1. All at 1e-9.
**Not run**: `sweep`'s other slow rows, those of m1's list apart at 1e-6 and 1.37e-12;
the lane at a symbol on a body; STEP, viewer, Python, `demos/tour`; the numbers in the
new tracker row; the body's own time table.

## Style

Exercised: Q1 to Q8.

- **S1 (sure; the one that matters). Text that names the deleted arm**:
  `props/quad/green.rs:10` (a module doc), `rational.rs:1009`, `patch.rs:825`,
  `tests/review_r1_rational_probes.rs:821`, `tests/review_6092_probes.rs:337`. A
  class: the sweep has to try "exact-v", "exact-in-v" and "uniform-in-v".
- **S2 (likely).** `AreaReads::Held` is chosen in one place from `held.settled` and
  relied on in another by a panic (`trimmed.rs:1376`). The held area could be carried
  in the value.
- **S3 (sure).** `work/vigil/measurements-have-no-mechanical-guard.md:107` names
  `MOEBIUS_FLOOR`, which this PR removes.
- **S4 (unsure).** `cert5_arm_and_cells.rs` still tells its row by "the exact arm" in
  its docs and its message.

## Files

`review-11816/`: `review_lane.rs` (nets and reads), `lane_oracle.py`, `pair.py`,
`review_vol.rs`, `review_boxed.rs`, `faults.py`, `pads.py`; the Booleans are
`review-10996/review_wall.rs`.
