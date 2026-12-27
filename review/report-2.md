# Second round on PR 11796: the fix pass

Head `3dcc0edfa13`; read: the first-parent commits over `166c74468de`, main's merge left out, and the body
as it stands. My first report is `review/report-1.md`. Cases are in `review/cases/`, probes in
`crates/profile/tests/d2.rs` and `d2_rows.rs`, switchable mutants (`D2_MUT`) in `crates/geom-brep`.

## Verdict

**APPROVE-WITH-FIXES. 0 MAJOR, 2 MINOR, 6 NOTE.** Both MINORs are words: one doc comment, one paragraph of
the body. The five MINORs of the other review and my seven are closed.

## 1. `OwnEnds`: sound, on every body that the census is asked about

**The bound.** Two carriers' own ends at one vertex are each within one zero of the stored point, so neither
stands past the other by more than two along any unit. `over` is their gap along `d`, and
`over.max(-2 zeros)` cuts off nothing that a member can have. Each leg must then have run two zeros within
its first ten, so whatever crosses does so within the escalation of the vertex. A clear answer over a wide
box is one that every member with a certificate gives at its own `over`, or one short of it.

**Who asks, and whether the certificate is there.**

| caller | why the end is within the zero |
|---|---|
| `loop_crossing.rs` (check 9) | check 2 certifies each edge again, at the same `band`, scalar and stored points; an edge that it refuses, or leaves open, is left out (`refused`) |
| the same, two parts of one edge | the cut is one parameter of one carrier: the gap is 0 |
| `edges_apart` (the offset doors, `draft`) | it reads a staged body before the finish, so check 2 has not run; but the doors set each moved edge through the certifying door after its points moved, and the other edges and their points are the finished input's |
| the same, a straight edge | read between its stored points |
| `rim_wedge.rs` | names no shared end: `OwnEnds` is not read |

- `Zero` is claimed at an enclosure only where the whole of it is in the zero, so it holds at every member.
- An isometry carries the certificate (`EdgeCurve::carried`). Each member moves whole, so it stays true.
- At a dual no check runs at all, by the kernel's rule: the base pass is the finding.
- The two doors that change a carrier and certify nothing (`restate_carrier`, `restate_on`) are `test-support`'s.

**Run.** I logged every census reading of a shared end by a line (`D2_CERT`), with the certificate's own
question decided again at the same scalar and band, over `topo`'s lib rows `loop_crossing`, `replace_face`,
`offset`, `draft`, `shell`, `boolean::ops`, `validate::` and `loops_meet_arc_rows::a_box`. The filters overlap.

| | ends hold | ends do not | the two zeros act |
|---|---|---|---|
| `f64` | 615 | 0 | 0 |
| `Interval` | 179 | 0 | 0 |
| symbolic | 207 | 0 | 109 |

The `replace_face`, `offset`, `draft` and `shell` rows logged none, so of the ways into `edges_apart` only `a_box…`'s direct call was run. A curved face's edges, booleans across
bodies in `sweep` and imports I traced and did not run.

**It acts only where the scalar is symbolic.** At `Interval` a certificate needs the box itself to be within
the zero, and then the carriers' own gap is as good: in my boxed census cases, every one whose ends hold gives the same
answer with `OwnEnds` and without. That is no fault. It says what `two_wide_boxed_legs_are_parted_at_their_corner`
is: a row on premises that no `Interval` body meets (NOTE 1).

**No pair found that is called clear and meets away from the vertex.** 14,500 drawn corners a tolerance through
the census's door, `f64`, certified or not. It answers 668 that main did not: 664 judged, all part for good, 4 too large to judge.

**One place for one rule: yes.** The two zeros stand once, and which of the two is meant is told by the
two doors.

## 2. Smooth joints

**Sound, and what the shared halving refused is read.** `d2_short` (1 cm to 10 m, ten aspects, five bends, from
an end radius of 40 ε), which found refusals up to 4,000 ε before, now finds none at 1e-6 and 1e-9.

`d2_unlike`: a first leg with an end radius from 40 ε to 1e7 ε, a second bent from not at all (a line) to a
million times as much, from 11 ε long, the tangent exact or off by up to 30 ε over the leg.

| | 1e-6 | 1e-9 | 1.37e-12 |
|---|---|---|---|
| pairs drawn: clear, not | 14,602, 507 | 16,154, 423 | 16,637, 624 |
| 2,500 of the clear: cross or come back | 0 | 0 | 0 |
| 150 loops that validate: not simple | 0 | 0 | 0 |
| the rest that part for good | 11 | 7 | 9 |

- The 81 (1e-6) and 2 (1e-9) clear pairs that never leave the band have a first leg under 10 ε long. The carriers
  answer those, as before, and their loop is refused for the leg.
- **Still refused though it parts**: only where the second leg is 11 to 29 ε long, but for one pair at 10.0 ε, at the band's edge (NOTE 3).
- `d2_smooth`, 30,000 loops a tolerance: 599 of 600 validating loops judged hold. In the one other a tip of an arc 13 µm thin
  turns within 9 ε of the vertex; the carriers answered it, and this PR does not touch it.

**The refusal's words are true.** Of the smooth refusals that I judged (73, 122, 138), 330 of 333 do come near
each other or cross again farther along, or end there. The other three are second legs of a few escalations.
My 12 loops that cross again now get words that say so.

## 3. The old findings

| | state |
|---|---|
| mine 1, M1: no row for `roots_from` | **closed**: it is gone, and `a_slender_arc_far_out…` asserts that the loop validates |
| mine 2: a short second leg refused | **closed**; red with one share for both legs (mutant 28) |
| mine 3: "no closed profile can hold" | **closed**: the body and the switch's row count them. My 300,000 loops: 9, 14, 29 refused pairs (11, 15, 29 before), all of the kinds counted |
| mine 4, M2: the smooth refusal's words | **closed**, see 2; the row reads the words for a loop whose arcs come near again |
| mine 5: the census refuses shallow corners that it cleared | **closed** as told: see 4 |
| mine 6, M3: links to the closed row | **closed**: `git grep` finds the closed row in `work/` alone |
| mine 7: guards with no red row | **closed**: mutants 20, 21, 22, 27 and `near` twice (17) are red |
| M4: cap, `near` ten times, `own_ends_clear` | **closed** (24, 8 red; the cap by its constant, NOTE 5) |
| M5: `plane.rs:74` names the wrong reading | **closed**; the README tells the two apart |

Mutants, by the rows of `in_one_plane_rows`, `apart_rows`, `plane_differential` (without the `every_…` ones) and
the smooth, slender and bends rows of `tests/all`, at 1e-9:

| mutant | red |
|---|---|
| 2 no `Joined`; 16 its sign turned | 9; 7 |
| 17, 24 `near` twice, ten times | 2; 3 |
| 28 one share for both legs | `a_smooth_joint_of_any_two_bends…` |
| 8 stored far ends not read | `a_far_end_is_read_where_it_is_stored` |
| 20, 21, 22, 27 one far reading dropped | `a_far_part_is_read_against_the_near_part…` (20 and 21: 2 more; 1 more) |
| 29 census takes the carriers' gap; 30 the plane reader takes the certificate's | 1; 2 |
| 31, 32, 33 one, no, four zeros for the two | `two_wide_boxed_legs…` each |
| 13 the census's walk in the plane reader (cut short by me after 7 red); 18 nets always apart | 11; 8 |
| 10 a found meeting not looked at | 1 |
| 14, 25, 26 the call passes 64, 16 or half the cap | none (NOTE 5) |
| 9 `in_reach`; 11 a meeting `beside` not looked at; 12 a reader's fault answered | none, as in round 1: the first is cost alone |

## 4. The census's counts

**Replayed, main against the head** (main's reading put back by a switch: one share, no condition):

| | no plane: refused now | in the plane: refused now |
|---|---|---|
| `census-no-plane-1e-6.txt`, 60 | 51 | 0 |
| `census-boxed-1e-9.txt`, 25 | 11 | 2 |

The body says 59, 20 and 11: MINOR 2.

**Drawn, `f64`, about 14,500 corners a tolerance**, certificates held:

| | 1e-6 | 1e-9 | 1.37e-12 |
|---|---|---|---|
| no plane: lost | 29 | 87 | 149 |
| no plane: won | 270 | 211 | 183 |
| in the plane: lost | 0 | 0 | 1 |
| in the plane: won | 2 | 1 | 1 |

Of the lost with no plane at 1e-6 and 1e-9 (uncertified ones too), 86 of 136 judged cross away from the vertex, so main's answer was false, and 50 part.
All of the won part. Boxed, 1e-9, certified: no plane 13 lost and 3 won, in the plane none.
I did not take the 4,500 calls on bodies again, so "0 lost" is the author's count.
The mend is real: `a_box_answers_a_loop_against_itself…` at one seed (77) reads 55 loops of 100 apart at the head, and 40 with the
carriers' own gap (mutant 29), 16 going to "unread".

## 5. `roots_from`

Nothing leans on it. `geom`'s `ConicPoly::roots_from` is another function, and "A root at a found meeting" is
a section that `pose.rs` still has. The plane reader loses nothing by it: of 300,000 pairs at 1e-6 and 1e-9, none that
the first head cleared is refused now.

## The plane reader again

Three times 150,000 `f64` pairs, seed 21: 12,876 newly cleared and judged, and no false clear but the four folds of NOTE 2, which
are right by the band. No answer of the
carriers' moved.
Boxed, 4,000 pairs at each of three widths and three tolerances: some 2,900 newly cleared. I judged 60 of each at the first and the third
width, at one drawn member: no false clear.

## MINOR

**1. `apart_past_ends` does not say what it now rests on.** BY-INSPECTION, and DEMONSTRATED by the PR's own row.
`crates/geom-brep/src/curve_pair/beside.rs:103-115`. It is `pub`, and since `OwnEnds` a wrong "apart" follows
wherever a shared end is not within the zero of its carrier's own. Before, a caller's gap was read; now it is
assumed. The premise is on the private enum (`:203-207`) and on `Span::joined`, whose assertion (`span.rs:873`) allows ten zeros, not one, and
asks nothing of a box. `two_wide_boxed_legs…` shows the size of it: its legs start up to 100 zeros off the vertex at
some members, which cross 100 zeros from it, and the answer is "apart". Fix: a sentence in the doc ("each end in
`ends` is certified within the zero of the vertex, C5's premise"), and the assertion at the zero if the rows allow it.

**2. The body's replay of the case files is of the tree before `OwnEnds`.** DEMONSTRATED (4). "59 of its 60" is
51, and "20 go so with no plane and 11 with one" is 11 and 2. With the carriers' own gap (mutant 29) I get the body's numbers to the one.
The same section counts only what the *condition* takes away. The halving by each leg moves the census as well,
mostly to more answers (4), and once to fewer: `round-2-census-lost-by-the-halving-1.37e-12.txt`, two arcs of 7.55 m that run
on into each other, certified, in their plane, 480 ε apart at the least beyond the corner: apart on main and with one share (mutant 28), not shown at the head. One of some
43,000 drawn, and none on a body. The body should say that the census gains by it and can lose by it.

## NOTE

1. No row on a body holds the mend. `two_wide_boxed_legs…` holds the arithmetic, and is no body: at `Interval`, boxes 100 zeros
   wide have no certificate. The case that needed the mend is symbolic, `a_box_answers_a_loop_against_itself…`, and that row
   stays green without it (mutants 29 and 32, run), since it asks only that what is answered be true. A wide-boxed
   outline that must read apart would hold it.
2. Four folds of the 3,772 judged at 1.37e-12 are cleared and do cross, 25 to 4,400 ε on, some 1,000 m from the
   origin, with 0.006 to 0.026 ε between the curves until then (50 digits; `cr50.py`, `round-2-lobes-far-out-1.37e-12.txt`). The
   stored numbers round to more than that. Right by the band; the condition does not see it, since `over`
   is itself rounded there.
3. A smooth joint into a leg of 11 to 29 ε can still refuse though it parts. The body's "What is left" could name it.
4. The closed row says "60 went so" of the census with no plane; it is 51 now.
5. No row holds that `InOnePlane::meet` passes `PARTED_VISITS`: with 16 passed at the call every row is green. The
   constant itself is held.
6. Mutants 11 and 12 (a meeting `beside` ignored, a reader's fault answered by the spans) turn no row red, as before.

## Style

- **Q2, a premise away from the door that needs it.** MINOR 1. *sure*
- **Q1, `parted_by_lines`'s six parameters**, `visits` and `own_ends` set together by each of its two doors
  and passed through four recursive calls. One small value for "who asks" would carry both. *unsure*
- **Q6**: `PARTED_VISITS`'s doc still gives measured numbers that nothing takes again ("one pair in some 250,000", "about 30 ms"). *likely*
- `run_beside` and `runs_on` read well, and each doc gives the reason with the rule.

## What ran, and what not

Ran: `d2_unlike` (new), `d2_smooth`, `d2_short`, `d2_closed`, `d2_replay`, `d2_dump` at `f64` and boxed, `d2_census` and
`d2_census_back`, the judges, 24 mutants, and the `topo` rows named in 1.

Not run: whole suites; `sweep`, `step-import` and the tour, so no curved face's pair, no boolean of `sweep`'s and no import was logged by me;
the slow differential rows under the mutants; `Sym` and duals through my own draws; optimised timings; gates, clippy, rustdoc.
Cut short: mutant 13, stopped at 8 minutes.
