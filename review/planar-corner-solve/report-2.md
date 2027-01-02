# PR 11883, round 2: the fix pass alone

Read: `be64c5b8e0` and `e9d4b886fc`, on the frozen head
`e9d4b886fcee4caec112929b4bc3dc77c0ff31ed`, against `report.md` beside this
(`481c6d67a6`). "Main" below is `b906214305`, the head's merge base with main,
built and run with the same probes.

## VERDICT: APPROVE-WITH-FIXES

The code is right as far as I could push it, and I ask no change of it. What is
left is text: the PR's account of the drafts it loses (R1 to R3) is wrong in
three places. And the condition set for landing with m5 open **is not met**: a
body written with ordinary verbs reaches it (R1). Whether to land anyway is
the coordinator's; what bears on it is under R1.

## Round 1's findings

| | | |
|---|---|---|
| M1 | **cured** | executed |
| m1 | **cured** | rows executed, docs read; the fourth arm's row was not mutated |
| m2 | **cured** | executed |
| m3 | **not cured, now stated** in the code's doc and the PR | read |
| m4 | **cured** | executed: each row red under its mutant |
| m5 | **not cured, now stated**, and the statement is wrong in part (R1 to R3) | executed |
| m6 | **cured**, all six sentences | read |
| n2, n3, n4, n5 | **cured**: each is stated in the PR | read |

Of the style items, 1, 2, 3, 8 and 11 are cured. I did not go through the rest.

## New findings

**R1 (MINOR). An ordinary part reaches the lost drafts.** DEMONSTRATED, sure.
The premise was that such a body arises only where the input was already stored
more than half an ε off. The union makes one. Three plates 1 m wide stand side by
side, the first with a square hole, and their heights differ by under a few
nanometres. The middle one is joined to the holed one (middle first), then to
the third. Each plate is stored to rounding. The union reads the three tops as
one face, and that face stands 0.55 to 0.9ε off the outer two's corners, on
opposite sides. Drafting the end wall about the floor by 0.05 rad, ε 1e-9:

| tops off the middle's by | stands off | main | head |
|---|---|---|---|
| ±0.4ε | 0.40ε | builds | builds |
| +0.55, −0.5ε | 0.55ε | builds | `PassUnread`, `LoopRead::Plane` |
| +0.6, −0.6ε | 0.60ε | builds | the same |
| +0.3, −0.8ε | 0.80ε | builds | the same |
| +0.9, −0.9ε | 0.90ε | builds | the same |

The steps come from ordinary numbers. Take one height written for each plate as a
sum of terms rounded to nine decimals of a metre: 150 triples for each number of
terms, each glued body drafted on three walls in turn.

| terms | bodies that glue | bodies with a draft lost against main |
|---|---|---|
| 1 | 150 | 0 |
| 2 | 115 | 4 |
| 3 | 111 | 7 |
| 4 | 84 | 11 |

What bears on landing:
- Main refuses **the same 22 bodies** on their other two walls (44 of 66
  drafts), by the same `point_in_loop`. Main builds the one wall because that
  draft puts the floor's far corners back on the plane. So the defect is main's,
  ordinary bodies meet it there already, and the PR widens it from two walls in
  three to three.
- It is a typed refusal. No wrong body came of it.
- The cure named in `a-drafts-hole-test-adds-...` covers it. That row says "Who
  meets it" without this, and "Main builds each" is not so of these bodies.

What does **not** reach it, at ε 1e-9:
- **Chains of verbs on one prism with a hole.** 1,500 chains of 8 asks (draft,
  offset, split, chamfer; 8,483 took effect), from a body stored to rounding,
  square or turned, 0.01 to 10 m. The worst stand-off reached is 8.6e-6ε. So the
  limit that the author added (each operation may add up to ε, a draft scales by
  the cosines) is not reached by these verbs. It takes a union, or whatever else
  reads two planes as one.
- A turned plate exported, its points rounded to nine decimals and read back:
  79 of 120 are refused by import, and the 41 that import stand 0.00ε off.
- The same three plates with the hole in the middle one: none lost in 360 drawn
  the same way, one wall drafted. With the holed plate joined first, the union
  itself refuses each of the steps above past 0.4ε.

**R2 (MINOR). "Under 0.5ε there can be none" is false.** DEMONSTRATED, sure. It
holds for a face that holds, and not where the drafted wall itself has the hole:
its corners' stand-off grows by cos(new)/cos(old) first. A wall leaned 0.7 rad
with a hole through it, stored 0.40ε off on opposite corners and drafted upright
(or to 0.05 rad), is refused as `PassUnread`; main builds it. At a lean of
0.5 rad 0.49ε does it, and 0.45ε builds. (The body was made by a re-chart, not
by verbs.)

**R3 (MINOR). "All 97 lost are one class" is not so of another family.**
DEMONSTRATED, sure. My random prisms, the same drafts asked of both, stored up
to 0.95ε off:

| ε | drafts | gained | lost | of them by the hole |
|---|---|---|---|---|
| 1e-9 | 11,085 | 1,373 | 37 | 35 |
| 1e-6 | 10,386 | 562 | 37 | 32 |
| 1.37e-12 | 11,073 | 2,643 | 41 | 32 |

The other 16: ten are `MovedWallSide` read 9.46 to 9.99ε, in its band,
and some of those have no hole; six, all at the least ε on bodies 650 to 920 m
across, are `Restate` / `DescriptionUncertified` by an enclosure that straddles ε. All
are stored 0.84ε off or more, all refuse in a band, and the cure to
`containment.rs` will not reach them. I ask only that the PR say so.

**R4 (NOTE). "I measured 0.81ε at most" is the family's number.** The bound that
the PR states beside it is right; the number depends on the body's shape. See
claim 2.

## The seven claims

1. **M1. Holds.** Executed. In 23,170 random drafts that built, over the three ε,
   with the neutral plane through a cap, the corners on it move by at most
   2.8e-15 of the body's size or its distance from the origin, whichever is
   greater. Read against the body's size alone, 43 pass 1e-14 at 1e-9 (worst
   1.1e-10): millimetre bodies hundreds of metres out, which is the
   coordinates' own rounding. Two mutants that keep the stand-off (put back on the
   plane; kept along the new normal) each turn the pivot row red at each ε. On the
   correction: `report.md` does not say `MeetsNeutral`, or say what holds `up.w`
   off zero. That it is `WallRise` I read, and agree.
2. **M1's edge. Holds.** The cosine rule follows by hand and is seen: drafted
   upright, 0.45ε at 0.5 rad comes out at 0.51ε, and 0.20ε at 0.7 rad at 0.26ε. I did not run the 0.9ε case at `SurfaceResidual`. The lone wall's slide:
   the argument is right (the corner is H above the neutral plane, moves
   H·tan(a)/sine, and `SweptPast` bounds tan(a)/sine by the neighbour's length
   over the wall's height). Run with the neutral plane 0.9ε beside the corners and
   one wall or some drafted, no corner passed 0.46 of H·L/h (L the body's length). But with bodies a
   hundredth as tall that is **90ε**, not 0.81. It is where the draft that was
   asked puts the corner, so I call it no defect.
3. **m2. Holds.** All three planes are asked, and the needles that round 1 found
   are refused at `Concurrence` or in its band, not later. Shells and offsets run
   here on the head, 3,169 to 3,462 bodies at each ε:

   | refused of asked | 1e-9 | 1e-6 | 1.37e-12 |
   |---|---|---|---|
   | shell | 664 of 3,169 | 1,019 of 3,462 | 696 of 3,460 |
   | offset, all alike | 66 of 3,169 | 550 of 3,462 | 68 of 3,460 |
   | offset, all unlike | 124 of 3,168 | 969 of 3,462 | 91 of 3,460 |
   | offset, the caps | 41 of 3,168 | 536 of 3,462 | 38 of 3,460 |

   Each is within half a percentage point of round 1's rate on the old head. At
   1e-9, where main ran too, no shell and no offset that main builds is lost, and
   1,696 shells and 6,645 offsets are gained. No body built stands past ε, none is
   inverted, all pass tier 3.
4. **m1's fourth arm. Holds.** Read, with the row run. My replica in exact
   fractions agrees with the rule: with sides as a point gives them, the residual
   over u·size goes as one over the sine, whether the pairs are wide apart or
   within 1e-6.
5. **m4. Holds.** The line through a shared corner is gone, and claim 3's shells
   are the family that was not rerun. Reading shared corners against the line
   turns the new `shell.rs` row red at each ε.
6. **m5. The premise fails**: R1.
7. **The rows go red. Holds**, at each of the three ε, each mutant planted alone:

   | mutant | red |
   |---|---|
   | stand-off kept (two ways) | `a_draft_does_not_slide_a_corner_on_its_pivot_by_its_stand_off` |
   | three planes not asked | `a_needles_tip_that_misses_its_own_planes_is_refused` |
   | no plane asked | that, and `a_fourth_plane_is_asked_of_the_corner_that_three_place` |
   | shared corner read against the line | `two_walls_do_not_cross_at_an_edge_whose_corners_stand_off_them`; also `a_bent_prism_shells_square_or_turned` at 1e-9 |

## Slow rows

Run here, in a release build, and green: both `draft_fuzz` rows (random drafts
against an oracle that shares nothing with the door), all of `draft_plane_walls`,
`faces_have_a_least_draft`, `shell_drafted_cup` and `shell_flat_parts` at the
three ε; `an_offset_corner_travels_along_its_held_edge` at 1e-9 and 1e-6.

**Before it lands I would run one more group**: `shell_pipe_tee`,
`shell_general_door`, `shell_cavity_embedded`, `shell_rounded_box`,
`shell_part_rounded_prism`, `torax_interval`, and the slow rows of topo's
`replace_face` and `shell`, at 1e-9 and the least ε. They reach
`walls_cross` and the corner solve, which this pass changed, by curved bodies
that my flat ones do not stand for.
The rest can wait for the night.

## A body for the `containment.rs` row

As run in the probe; `slab` extrudes its loops over a span of z, `finished` takes
it to rest, and `side` picks the faces whose outward normal is the one given.

```rust
let eps = tol().eps();
let mut hole = rect((0.3, 0.7), (0.3, 0.7));
hole.reverse();
let holed = finished("h", slab(&[&rect((0.0, 1.0), (0.0, 1.0)), &hole], (0.0, 1.0 + 0.6 * eps)), tol());
let middle = finished("r", slab(&[&rect((1.0, 2.0), (0.0, 1.0))], (0.0, 1.0)), tol());
let third = finished("c", slab(&[&rect((2.0, 3.0), (0.0, 1.0))], (0.0, 1.0 - 0.6 * eps)), tol());
// The middle plate first: its top is the record that both others join.
let two = topo::union(&middle, &holed, tol()).unwrap().body().unwrap().body.clone();
let all = topo::union(&two, &third, tol()).unwrap().body().unwrap().body.clone();
let up = UnitVec3::exact_z();
let about_the_floor = Draft {
    neutral: NeutralPlane { origin: Point3::origin(), normal: up },
    pull: up,
    angle: Angle::radians(0.05),
};
// Main builds the +x wall and refuses -x and ±y; the head refuses all three.
for wall in [Vec3::unit_x(), -Vec3::unit_x(), Vec3::unit_y()] {
    topo::draft_faces(&all, &side(&all, wall), about_the_floor, tol()).unwrap();
}
```

## Executed, and only read

Executed: what is marked so above. Topo's unit rows were run with the rows of
its other files compiled out, for memory; 44 rows of `offset_together.rs` and
`shell.rs` pass at each ε, and 48 of the bent and drafted walls' in `sweep`.

Only read: the docs, m3, n2 to n5, and the author's fast-row counts. Not run: the
gates, clippy, the nine slowest rows of
`an_offset_corner_travels_along_its_held_edge` at the least ε (stopped
unfinished), the slow rows named above, ε at an enclosure, chains at any ε but
1e-9, and R1 at any ε but 1e-9. R1's bodies were not drafted after the unions by
any verb but the draft.
