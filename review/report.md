# Review of PR 11866: a pair of segments parted by more than the escalation is not read

Frozen head `65e325671687778bf4c35b5cd666598e9f2a2f5d`, base `53f15a0112`. The one
commit after it, `22bf165c82be457448a4b36fcd71624dabb7fa08`, adds one `bvh` line to
each of `benches/Cargo.lock`, `demos/tour/Cargo.lock` and `demos/wild/Cargo.lock`, and
nothing else. It is right.

## Verdict

**APPROVE-WITH-FIXES.** No MAJOR, 3 MINOR, 7 NOTE, and the style list. In every
population that I drew, the screen passed over no pair that it should not. The MINORs are
what the screen leaves on the log, what the ratified page says of it, and two properties
that no row holds.

## MINOR

### M1. Whether a pair is on the record now turns as two walls draw level

`crates/profile/src/validate.rs:2196` and `:2211`; `crates/profile/src/meeting.rs`, doc
of `Regions` ("leaves nothing on the log"). **DEMONSTRATED**, at ε 1e-9.

`judge_pair` asks one question a pair, `Gate::SegmentsMeet`, so that two members of one
sketch hold the same record whichever reading settles the pair.
`crates/profile/README.md:262` gives the reason: which reading settles it "turns as two
walls draw level, with nothing meeting". The screen settles a pair without that row, and
so it brings back the turn that the one question removed.

*Input* (`crates/editor-core/tests/rev_t4_drive.rs`,
`rev_two_members_whose_records_part`): one outline, whose bottom edge holds a half
ellipse about (3, 0) of semi-axes 1 and 0.8, a slant from (6, 2) to a corner at
x = 3.9, and a wall up from there. Two members at `f64`, the corner 1 mm above the
ellipse's top and 1 mm below it. The corner is some decimetres from the ellipse in both,
and both build.

*What happened*: `compare_at` answers `branch: Parted(Step { step: 81 })`. One record
has `Gate::CanonicalOrderX` where the other has `Gate::SegmentsMeet`. With the screen
turned off (`REV_OFF=1`, a toggle that this branch adds to
`Regions::part`), which is the base's reading, it
answers `branch: Agree, first: None`.

*What it costs*: the resolver compares two such records
(`crates/editor-core/src/resolve/vdiff.rs`), and the box driver refuses a leaf whose
record is not its witness's (`crates/editor-core/src/drive.rs`). It is loud, and never a
wrong answer. In the driver I could not make it the first cause of a refusal, because
each such sketch that I tried is refused on the base too (N1). Elsewhere it has been one:
`work/doctail/hand-written-box-filters-steer-the-first-turn-unmarked.md` is about this
class, records seven draws that were refused at an unmarked box test, and closes its
`topo` sites by the convention that a prune names the candidates that stand and leaves
nothing of a clear one (`geom_core::k_stats::read_candidate`). This adds a member to the
class, and neither that row nor the PR's names it. The PR says that `editor-core` was
not run. The row `passing_over_says_nothing_on_the_log` pins the behaviour as wanted.

In the other direction, the screen helps the driver: see N1.

### M2. C10 says that the boxes change only the time taken, and these change some answers

`crates/geom-brep/README.md:1024-1032`. **DEMONSTRATED** for the answers.

C10 reads "Then every result is still decided by an exact predicate, and the tree
changes only the time taken (D9)". The PR adds the screen to the list under that
sentence. For it the sentence is false in two ways: a pair that the reader leaves open is
now clear and the profile validates (claim 4), and the record differs (M1). The PR's body
says the first; the page does not. The first sentence of C10, that the boxes may only
drop pairs that cannot meet, holds.

Two other texts have the same stale premise: `judge_pair`'s doc in
`crates/profile/src/validate.rs:2709` ("One question a pair, and the record holds its
answer alone") and `crates/profile/README.md:262`. A pair may now be asked no question.

### M3. Two things that keep the screen sound have no row that goes red without them

`crates/profile/src/passed_over_rows.rs`; `crates/geom-brep/src/curve_pair/plane.rs:286`;
`crates/profile/src/validate.rs:2211`. **DEMONSTRATED**: `profile`'s whole fast set stays
green at 1e-9 under each mutant. The PR's code is right in both, and my witnesses pass on
it and are red on the mutant.

- **The stored ends in the box.** With the hull of the ends taken out, nothing goes red:
  no `Drawn` has an end off its carrier. *Input*
  (`rev_t4::rev_a_stored_end_keeps_the_pair`): an arc whose end is stored 0.9 ε outside
  its extreme, and a line 9.5 ε from that end. The reader says `Undecided`; without the
  ends the pair is passed over.
- **The partner asked about across two loops.** With `(lj, sj)` replaced by `(lj, 0)` in
  the second `regions.part`, nothing goes red. *Input*
  (`rev_t4_profiles::rev_two_loops_that_cross_do_not_validate`): a loop whose ellipse arc
  runs out through a square's second side. The PR says `NonSimple … Crossing`; the mutant
  misses the crossing, and only the containment check, which does not read ellipses yet,
  refuses the profile.

Both `continue`s can also be deleted with nothing red. That is speed alone, but it means
that no row shows that `Profile::validate` uses the screen at all.

## NOTE

- **N1. Off target, on the base already: no sketch that I tried with an ellipse arc
  certifies over a box.** DEMONSTRATED on the `bridge` outline. The witness logs
  `Gate::EllipseRound` (`crates/profile/src/round_leg.rs`) and the guided leaf does not,
  so the leaf is `Parted` with the screen and without. I found no row for it. With that
  one gate unlogged (`REV_ROUND=1`), a gap of twice the half-width certifies in one leaf,
  with the screen and without; a gap of half of it, either side, is refused both ways for
  the reading that `work/ovoid/a-boxed-line-beside-an-ellipse-arc-leaves-its-own-point-open.md`
  has. So M1 becomes live when these two are mended.
- **N2. At `f64` the box is a cover to rounding, not by proof.** `SketchSpan::region`'s
  doc (`crates/geom-brep/src/curve_pair/plane.rs:260`) says "holds it … at every member
  of a box", and gives no reservation for `f64`. Measured below (claim 2): at a point
  scalar a side is short by some 1e-15 m near the origin. That is far below the
  escalation wherever the band is admitted.
- **N3. `Aabb::padded` steps each side one ulp out** (`crates/bvh/src/aabb.rs:137`), for
  its own subtraction. It is the one thing here that resembles a pad for rounding
  (`[simple.conditioned]`). It was there before, is the shared door's, and only widens.
- **N4. A full turn is covered over its window**, as an arc is, where `CoverSpan::Whole`
  would ask nothing. BY-INSPECTION; harmless.
- **N5. `MeetRead::EndOff` is no longer reached for a pair that is passed over.** A
  segment whose stored end is off its carrier is still caught by its neighbours, which
  are never passed over, and by the consistency check that builds the segment.
  BY-INSPECTION.
- **N6. `Regions::of` boxes every line and circle too once one ellipse arc is present**,
  and asks for boxes of pairs that `read` then discards. It is linear in the segments.
  BY-INSPECTION.
- **N7. The measurement in the work row has no row or bench that would show it going
  back.** My own figures below agree with it.

## The claims

Probes: `crates/profile/src/rev_t4.rs`, `crates/profile/src/rev_t4_profiles.rs`,
`crates/editor-core/tests/rev_t4_drive.rs`. The branch also carries review toggles in
`meeting.rs`, `round_leg.rs` and `drive.rs`, read from the environment and off by default.
The oracle takes a segment's extent from its own closed form, held from its start point,
so a centre 1 km away costs it nothing.

**1. No pair that meets, or comes within the escalation, is passed over: HELD** in what I
drew. Pairs were built to touch, cross or stand at up to 0.995 of the escalation, half of
them with facing extremes; slender and turned ellipse arcs, nearly whole and backwards
ones, arcs of a far centre, stored ends off by up to 0.95 ε, up to 1 km out. Asked, both
orders, none passed over:

| ε | `f64` | `Interval`, no width | thin | wide | `Dual<f64>` | `Dual<Interval>` | `Sym<Interval>` |
|---|---|---|---|---|---|---|---|
| 1e-6 | 44,661 | 5,920 | 1,780 | 787 | 5,979 | 1,502 | 155 |
| 1e-9 | 48,665 | 6,494 | 2,021 | 860 | 6,514 | 1,614 | 157 |
| 1.37e-12 | 34,030 | 4,308 | 1,263 | 571 | 4,551 | 1,085 | 96 |

At 1.37e-12 about three in ten were left out. My first run there reported pairs passed
over in three of the seven populations. That was my oracle: it moves the second segment by
a difference of coordinates up to 1 km, which rounds by more than the 0.5% that it leaves
below the escalation. It now measures the built pair again and leaves out one that is
closer to the escalation than 16 ulps of its coordinates. So 1 km out at 1.37e-12, pairs
within rounding of the escalation itself are *not settled*, and nothing at `f64` can
settle them.

**2. The box is a cover at every member and scalar: HELD.** At `Interval` and
`Sym<Interval>` it is proved: `ArcWindow` is an enclosure of the closed form, and the hull
and the bracket only widen. At `f64` and `Dual<f64>` it rests on rounding (N2). Nothing in
it is a pad but the one ulp of `Aabb::padded` (N3). Measured, how far an arc sticks out of
its box, in escalations:

- 1e-9, up to 1 km out: at most 1.5e-3 (`f64`, 29,173 arcs, 16,794 with an extreme inside).
- 1e-6, up to 1 km out: at most 0.12. This is the oracle's reading of where an arc begins
  whose start is stored off a slender carrier. It is under 1.2 ε, and nine tenths of the
  escalation are left.
- 1.37e-12, up to 2 m out: at most 2.8e-4 (`f64`), 9.1e-6 (`Interval`), none at `Sym`. At
  1 km out, 0.17 at `f64`: coordinates there are stored to 1e-13, and I read this as the
  data's rounding and not the box's. I did not prove that.
- Boxes with width, at `Interval`: 4,724, 4,739 and 4,694 at ε 1e-6, 1e-9 and 1.37e-12,
  each against 12 members. Each held the box that the PR gives the member itself at `f64`,
  with no slack needed.

Against my oracle's extent of those members, the box is short by up to 3.5 ε at 1e-6 (none
at the other two), on arcs with a semi-axis of some tens of ε whose start is stored off the
carrier. My oracle places such a start at its exact foot, and the kernel takes one step
towards it (`Ellipse2::phase_at`), for the reader as for the box. So it is a difference
between the oracle and the kernel, and not between the box and the reader. It first showed
as a red probe, and I replaced that assertion with the comparison above.

**3. The arc that the box covers is the arc that the reader reads: HELD**, BY-INSPECTION.
`region` and `meet` take the same `InPlane` (carrier, parameters, ends) from the same
`meeting::span`, on the segments as they stand after `round_legs`.

**4. The pairs that the reader leaves open are clear: HELD.** `rev_open_*` drew pairs that
the screen passes over and asked the reader. In none did it name a meeting. What it left
open, at `f64`: 2 of 24,707 at 1e-9, 6 of 22,630 at 1e-6, none of 24,766 at 1.37e-12, all
of one kind, `Unsettled(Tangency)`: two whole carriers that touch where a segment is not.
So the PR's "none at 1e-9" is a matter of the draw. Over a box there are two more kinds:
`Undecided` at `EdgePairPose::CoplanarSubSide` (20 of 1,392 at a width of one escalation)
and at `MeetRead::PairGap` (27 of 545 at 10⁴ of them), both of a box wider than the reading
can take. Each is parted by a coordinate by more than the escalation, the nearest at 2.27
of it, so each is clear, and the profile rightly validates.

**5. Every pair that should be asked is, and nothing else loses its reading: BROKEN for the
log (M1), HELD for the rest.** Both loops of the pass ask. BY-INSPECTION: hole containment,
the area's sign, the joints and the opposite reading take nothing from a pair's reading,
and `judge_pair` has no other production caller. By running: 3,500 drawn outlines at 1e-9
at five scalars gave the same whole result with the screen and without.

**6. A poisoned, NaN, infinite or undecided box goes to the full reading: HELD.** NaN and
infinite coordinates and centres, an infinite sweep and a marked interval give an all-NaN
box that parts from nothing, either way round. NaN, infinite or zero sizes give no span,
and so no region. No row of the PR's holds this: the mutant that makes a refused cover an
empty box survives. I found no input that reaches that arm through a span, so it is a
defence and not a hole.

**7. Derivatives are the same with and without: HELD.** 1,000 outlines at `Dual<f64>` (650
validate) and 100 at `Dual<Interval>` (65), each vertex and size with a drawn derivative,
printed whole.

**8. `bvh` and the home of `region`: HELD**, BY-INSPECTION. DESIGN's Layering table puts
`bvh` below the geometry crates, and `geom` has it already. The box is the cover's own door
(`Cover::box_in`), and `region` is a reading on the span, as `[one-way.places]` asks. Its
bracket is a second spelling of one: Style 1.

**9. The rows can go red: BROKEN in part (M3).** `review/mutants.py`, `profile`'s fast set
at 1e-9; the output is `review/mutants.log`.

| mutant | |
|---|---|
| threshold 0; 1 ε; 2 escalations | red |
| cover replaced by the hull of the ends | red |
| low end read as the high one; `min_y` from x; y never parts | red |
| parted on both axes needed, for either | red |
| `read` of both for either; every pair screened | red |
| wrong partner in one loop | red, by one row of `ellipse_pairs` and none of the PR's |
| **stored ends left out** | **survives** |
| **wrong partner across loops** | **survives** |
| screen never asked in one loop; across loops | survives (speed alone) |
| a refused cover gives an empty box | survives (claim 6) |

**10. The timing: HELD**, as ratios. Base over PR, my own scalloped bar in the test
profile: 6 segments, 6.5 at `f64`, 7.1 at `Interval`, 7.7 at `Sym<Interval>`; 40 segments,
27 at `f64`, 38 at `Interval`. The PR's table gives 7.8, 6.7, 6.4, 57 and 40. The one that
differs, `f64` at 40, is 313.6 ms to 11.5 ms here, on another profile and a shared box.

## Style

`docs/prompts/reviewer-style-lane.md`. Exercised: Q1 to Q8. The ones that matter most are
1, 2 and 3.

1. **(Q1, sure)** `crates/geom-brep/src/curve_pair/plane.rs:271-284`: the closure `boxed`
   spells the bracket of a box's ends again. `geom::cover::padded_box` is the same body,
   and `cover.rs` says that `Cover::aabb` is the one place where the bracket is taken. The
   cause is that `T: Decide` has `structure_ends` and not `Bounds::ends`, and nothing says
   so at the site. The class: a box read at a scalar without `Bounds` has no door.
2. **(Q4, sure)** Three texts still say that every pair is asked one question: M2 lists
   them. The new comment at `validate.rs:2194` says that two that stand apart are not read,
   ten lines above the call whose doc says the opposite.
3. **(Q2, likely)** `crates/profile/src/meeting.rs:110-116`, the doc of `Regions`: "Where
   the segments lie leaves what an ellipse arc's frame rests on, once an arc" takes several
   readings to parse. It is the one sentence that says what the screen logs.
4. **(Q1, likely)** `crates/profile/src/passed_over_rows.rs:33-152`: `Drawn`, with its
   drawing, extremes and building of segments, is one more geometry kit in `profile`'s
   tests, beside those that the row `profiles-tests-have-four-geometry-kits` counts.
5. **(Q1, sure)** `passed_over_rows.rs:91`: `.map(|(p, q)| (p, q))` does nothing.
6. **(Q3, likely)** `passed_over_rows.rs:224`: `clear` is true for any `Err`, and the count
   `open` beside it bounds how many. The name says less than the test does: an error of any
   kind, a span that would not build among them, reads as clear.
7. **(Q3, likely)** `passed_over_rows.rs:234`: the bound `1 + passed / 200` allows some ten
   open pairs where the comment above it says one in some thousands.
8. **(Q2, likely)** `meeting.rs:121-124`: `Place::read` is a bool whose name reads as a
   past participle, a verb or the function `read` in the same file. In `part`, `a.read ||
   b.read` needs its doc.
9. **(Q7, unsure)** `meeting.rs:149`: an index that is out of range answers "not passed
   over", in silence. It is how the profile with no ellipse arc is told, so a wrong index
   cannot be told from that case.
10. **(Q5, sure)** `plane.rs:260`: "at every member of a box" is proved at an enclosure and
    holds to rounding at a point (N2).
11. **(Q6, likely)** The timing table in the work row has no bench or row that would show
    it going back (N7).

## What ran and what did not

Ran, in this worktree: the probes above at ε 1e-6, 1e-9 and 1.37e-12 (the whole-profile,
poison and boxed-open probes at 1e-9 alone); `profile`'s fast set on the PR at 1e-9, green;
16 mutants; two witnesses for M3; the two-member and box-driver probes in `editor-core` at
1e-9. Three of the box driver's nine cases with the screen off and `Gate::EllipseRound`
unlogged did run and I stopped the rest.

Did not run: `profile`'s slow rows as a set, `geom-brep`, `sweep`, `topo`, `step-import`
and the demos (the first three are the PR's own figures, which I only read), and
`editor-core`'s own rows, whose test binary did not fit in the memory that I allowed it.

