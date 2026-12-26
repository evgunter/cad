# Review of PR 10651, lane J4

Head `929b0f5a22`, against the merge base `2fbbdaef7a`. "The body" is the
PR's body as it reads on 26 December. `eps` is the band's zero, and it
escalates at 10 eps. Probes are in `review/probes/`, mutants in
`review/mutants.diff`, and the seg-side probe is
`crates/profile/src/review_j4.rs`.

## Verdict: NOT-MERGEABLE-AS-IS

2 MAJOR, 6 MINOR, 5 NOTE.

The PR does what it says for corners whose vertex stands on both carriers.
There, no crossing deeper than rounding was silent, except by m5's ring, and no
sound corner was named. It fails in two places: vertices that validation admits
a little off their carrier, and the reader in space, which the body says did
not change.

## MAJOR

### M1. A leg that crosses its neighbour away from the vertex is excused, where the vertex stands off its arc by less than eps. DEMONSTRATED

- `crates/geom-brep/src/curve_pair/pose.rs:3907` (`one_with`), `:3912`
  (`touches`), `:3917` (`at`), `:4036` (`rise`), and for a line `:2970`
  (`Owed::Across` returns nothing) and `:2976`-`:2980` (`Owed::Other` offers
  only the mirror).
- The referee that should catch it:
  `crates/profile/tests/common/plane_differential.rs:487` and `:679`.

**Input.** eps 1e-9. An arc about (0, 0), radius 1, from -1 rad to 0, with its
stored end vertex at (1 + 0.9e-9, 0). `check_carrier` (`seg.rs:991`) admits
that. The next leg is a line back from the vertex, turned inside the tangent.

| turn (rad) | the leg crosses the arc, from the vertex | `Profile::validate` today | the plane reader |
|---|---|---|---|
| 1e-2 | 9.0e-8 m (90 eps) | `NonSimple { Crossing }` | one point, `joined` empty |
| 1e-3 | 9.0e-7 m (900 eps) | `NonSimple { Crossing }` | one point, `joined` empty |
| 2e-4 | 4.5e-6 m (4,500 eps) | `NonSimple { Crossing }` | one point, `joined` empty |

- `sharing` was used, and `Interval` answers the same. A circle of radius 3 in
  place of the line gives the same, and so does an ellipse leg, whose crossing
  I did not measure in this construction. At radius 10 it holds down to a turn
  of 1e-4 (9 micrometres).
- **The legs need not stay close afterwards.** With
  `L -0.5251082016200228 -0.9472387103173997 -0.5267237871387915 -0.9587342049319748`
  by
  `A -0.5472549397936636 -0.9770066074491682 -0.5251082016200228 -0.9472387103173997 -0.5634264553078971 -0.9418529920606193 0.038694890992392234 1.0`
  (ends, centre, radius, sweep) at eps 1e-9 they cross 7.45e-6 m from the
  vertex and then stand 1.8e7 eps apart. At eps 1e-6 I drew one that crosses
  1.5e-4 m off.
- **How often.** Of 1,500 drawn corners with the vertex up to 0.95 eps off,
  about 297 were excused and cross again more than 10 eps away. `seg` says
  `Crossing` for 192 of them, escalates 58, calls 43 clear and 3 tangential;
  one does not build.
- **The bound.** The crossing stands within about sqrt(2 r eps), and the lens
  before it is always under eps deep.

**Why it blocks.** This is the body's own first item to attack: a pair whose
`joined` is empty and which crosses away from the corner, "a wrong profile
passing silently". Moving validation onto this reader would accept loops that
today's validation refuses as crossing.

**The differential calls it right.** Given this pair, `judge_pair` answers
`Difference::OneStretchNamedElsewhere`, "neither is wrong".
`a_crossing_apart` applies the reader's own rule (chord²/2r of the flatter),
and with a line in the pair the flatter bend is 0, so it can never be true.

**The base does this too**, so the PR does not introduce it. It is a MAJOR
because the PR claims to have closed it ("excused, and they cross away from the
corner: 0"), and PR 10614 waits on that claim. The zero rests on draws whose
vertex is on both carriers, and on a judge with the same blindness: for a
pair with a line `flatter` is infinite (`src/plane_differential.rs:295`), so
only a lens deeper than eps counts. The pose's docs do state the rule ("one
with a touch"). Neither the body's Limits nor the sliver's row says that it
excuses crossings; the row says that none crosses.

### M2. The reader in space answers differently, and the body says that it does not. DEMONSTRATED

- `pose.rs:3912`-`:3915`: `touches` in `coplanar_circles` gained
  `&& (rootless || one_with(at, ahead))` with no test of `planes`, so
  `Coplanarity::Read`, which is `curve_pair::meet`, takes it too.
- `pose.rs:2683`: `line_line` offers no crossing beside a found end, in space
  too.
- The body: "The readers in space ignore `joined`, and take each meeting as a
  point, as before." `work/profile/log.md:69`: "No production reading changes."

**Measured**, base against head, two arcs that share a vertex on near circles,
12,000 draws a seed, by `curve_pair::meet`:

| | answer at the base, refusal now | of those, with no other crossing |
|---|---|---|
| `f64`, two seeds | 56 and 74 | 0 |
| `Interval`, two seeds | 124 and 162 | 7 and 18 |

- **f64 example**, eps 1e-6: the base answers one point, the head refuses with
  `MeetRead::Stretch`.
  `A -0.15338079159765372 0.13388637608468823 -0.2321459570070806 0.2109030051919189 -0.7369659508821919 -0.38416311327266894 0.7803505055810359 0.14128648675166455`
  by
  `A -0.15338079159765372 0.13388637608468823 -0.381292043351005 0.3106037490897449 -0.7390123401256257 -0.3860723208445628 0.7831483621534524 0.3703659455844166`
- **A sound corner that is now refused**, `Interval`, eps 1.37e-12:
  `A 0.04355851880683104 0.5634015109741726 -0.3064579681083172 0.31028127096228664 0.3138349371446192 -0.17890143936210656 0.7899765897717776 0.5538406682101081`
  by
  `A 0.04355851880683104 0.5634015109741726 0.08769346244358323 0.5780153630497236 0.31383493315377664 -0.17890142847748325 0.7899765781786258 -0.05886021877907054`
- **In the other direction**, of 20,000 line pairs that share an end, 507 that
  refused over a box now answer (1 at `f64`). That is a gain, and is not in the
  body as a change to the reader in space.

The space reader feeds the census, the planar loops of `topo::loop_crossing`,
`topo/src/face_boundary.rs:67` and `topo/src/splitting/section_loops.rs:451`.
The `f64` refusals are loud and arguably better than the old answer, so the
change may be wanted. What blocks is that production answers move with nobody
told, and that some sound boxed corners now refuse. I did not build a body that
changes because of it. On ordinary pairs (6,000 draws, two seeds) `f64` is
identical and `Interval` moved on 1 or 2.

## MINOR

**m1. The differential's slow fuzz still fails at eps 1.37e-12. DEMONSTRATED.**
About 57 seeds of each source:

| test | failed | `CAD_FUZZ_SEED` |
|---|---|---|
| `every_draw_of_the_reach_fuzz_agrees` | 2 | `0x3c42aeaa`, `0x3c51f0ed` |
| `every_rival_of_the_reach_fuzz_agrees` | 4 | `0x002dc6da`, `0x3c242a24`, `0x00e4e1fe`, `0x3d279097` |
| `every_joint_of_the_reach_fuzz_agrees` | 0 | |

- All panic at `crates/profile/src/plane_differential.rs:81`.
- `draw`, for example the line (-0.9389449362217341, 0.09489443200958975) to
  (-1.9734774444784542, -0.3022834513556009) by the arc about
  (0.14350853421451037, -2.7247127433682117), radius 3.020246701695319: "seg
  reads [Crossing], a AtEnd". The ruling wants the end within `slack` of the
  meeting's point.
- `rivals`: "seg reads [Touch], a Open", on arcs of 5.9 to 9.1 km. `judge_kind`
  (`tests/common/plane_differential.rs:511`) has no ruling for a touch against
  a kind left open.
- Both are holes in the referee's rulings, not wrong answers by the reader. CI
  runs a least-eps lane, so this will turn a run red now and then. At 1e-9 and
  1e-6, 4 seeds of each source all passed.

**m2. The far end of a span between 1 and 10 eps long is not said. DEMONSTRATED
at `f64` and `Interval`.** `curve_pair.rs:1166` drops a candidate within the
ring of a found one, and `finish` (`:1803`) lists only what survives. In 5,000
draws, 51 legs of 1 to 10 eps and 72 under 1 eps lay back on their neighbour
and were excused. `crates/geom-brep/README.md:497` says "a span's far end" with
no exception. Latent, since validation refuses segments this short.

**m3. `sharing` accepts ends that are not one vertex, and then hides a crossing.
DEMONSTRATED.** `plane.rs:289`: two lines whose named ends stand 5 eps apart
(9 eps) and which cross 5 mm (9 mm) from the vertex answer one point with
`joined` empty. Without `sharing` they refuse. The check is `band.escalate()`,
10 eps, while the doc says "proved past `band`"; and it is a `debug_assert`, so
a release build reads no distance at all.

**m4. Five mutants survive, so the rows do not pin what the prose claims.
DEMONSTRATED.** Each ran against all 609 `curve_pair` rows and
profile's `plane_differential` module.

| mutant | site |
|---|---|
| 5: a found meeting takes away the nearest root whether or not it is at it | `pose.rs:4099` |
| 9: `joined`'s index is always 0 | `curve_pair.rs:1806` |
| 12: `rise` takes the farther tangent, not the nearer | `pose.rs:4046` |
| 17: the rounding charge at a tenth | `pose.rs:4464` |
| 18: `joined` meetings not mapped to the holder's frame | `plane.rs:342` |

Mutant 5 is the ellipse arm dropping a real crossing, which is claim 5's own
case. 9 and 18 mean that no row reads which meeting took the place in, or where
it stands on a tilted plane. 9 matters, since a caller excuses a vertex by "holds
nothing *for it*".

**m5. A crossing up to about 20 eps from an exact vertex is swallowed.
DEMONSTRATED.** For an ellipse with a circle, a touch offered inside the 10 eps
ring is dropped, with the crossing behind it at 10 to 20 eps (lens up to
0.25 eps). Same site as m2.

**m6. The row for this unit cannot close on what is here. BY-INSPECTION.**
`work/ovoid/the-seg-differential-agrees-with-the-plane-instance.md` asks for
the change in `profile`'s CI test time from the new dependency. The body gives
the reader's cost and not that. The row is still `status: open`, and the body
does not say what is left of it.

## NOTE

- **n1.** `Range::rootless` is sized by the radii and not by the coordinates.
  Cusps drawn tangent 100 to 700 m from the origin are named (146 at 700 m,
  eps 1e-9). `seg` refuses all but one of them, so nothing regresses.
  DEMONSTRATED.
- **n2.** For radii above roughly 500 to 760 m at eps 1.37e-12 the charge
  exceeds eps, so it covers every lens within the band. BY-INSPECTION.
- **n3.** At eps 1.37e-12 a joint 0.43 eps off its carrier hides a nearest
  approach 3.8 mm away at `f64`; `Interval` refuses it. DEMONSTRATED.
- **n4.** Over a box, 60 of 6,156 members read out of excused boxes have a
  second crossing, all about 2e-15 m deep. DEMONSTRATED.
- **n5.** Some sound cusps refuse: 1 of 5,000 draws at `f64`, 12 at `Interval`.
  Loud. DEMONSTRATED.

## Each claim

| # | claim | result | what was run |
|---|---|---|---|
| 1 | no second crossing is silent | **Broken** (M1; m5 to 20 eps). With exact vertices it held to rounding depth: of 983 folds 755 named, 174 refused, 4 a run, 50 excused, each a lens of at most about 1.5e-14 of the radius | `f1.py` at `f64` and `Interval`, `shares.py`, `review_j4.rs` |
| 2 | a sound joint has nothing joined | **Held**. None named in 5,000 draws; some cusps refuse (n5). Far from the origin some are named (n1) | `f2.py`, `f7.py` |
| 3 | a far end is said | **Broken for spans up to 10 eps** (m2), held for longer ones | `f2.py` |
| 4 | `sharing` is needed and enough, and a caller who forgets is told | **Partly.** Needed over a box, where forgetting refuses. At `f64` the ends are found by distance and the answer is the same. Not safe with a wrong pair (m3). Nothing but a doc tells a caller who ignores `joined` | `fd.py` |
| 5 | two ellipses: no fold gets through | **Broken only as in M1 and m5.** No fold with a lens of eps or more was excused. Many refuse, as disclosed | `f3.py`, 700 draws a lane, and 700 with the vertex off |
| 6 | an answer over a box holds for its members, and nothing is weaker at `Dual64` or `Sym` | **Held but for n4.** `Dual64` equals `f64` on 6,000 of 6,000. **`Sym` not settled**: no probe of mine | `f6.py`, `fd.py` |
| 7 | the rounding charge is needed and no wider than rounding | **Needed**: at zero, stored cusps are named. Not wider at ordinary sizes; n1 and n2 say where it is the wrong size. I found no better conditioned form: the noise is in the stored centres. A decision at the band needs the touch stated, as the body says | mutants 1, 2, 16, 17, `f7.py` |
| 8 | the sliver left out: numbers, reason, and no crossing hidden | **Not settled on the numbers**: I did not rerun the 80,000 draws. "None of them crosses" is **broken** by M1 for vertices off the carrier, and held for exact ones | `f1.py`, `seg_says` |
| 9 | every other answer is unchanged | **Broken** (M2). In the plane few change; all became refusals or are explained in the body | `f9.py`, `f9b.py`, `f9c.py` |
| 10 | the differential proves what its docs say, and goes red | **Broken**: M1's referee, and the fuzz failures of m1 | seeds above |
| 11 | the rows can go red | **Partly**: 13 of 18 mutants killed | `mutants.diff`, `mutants.out` |
| 12 | departures from the rows' specs are sound and disclosed | **Partly**: see below | reading |

The 13 killed are 1, 2, 3, 4, 6, 7, 8, 10, 11, 13, 14, 15 and 16. Number 14
(`flatter` as the rounder circle) falls only to `found_meeting_rows`. Number 11
(a line's touch not offered) is not caught by
`a_joint_that_the_instance_excuses_has_no_crossing_but_its_own`, which confirms
that its judge is blind to lines.

## Spec deviations

**Reported in the body**: slivers still pass; the rounding charge at a new
site; ellipse pairs that refuse; a shallow crossing that refuses over a box; the
reader's cost.

**Not reported**:

- the reader in space changed (M2);
- vertices off their carrier (M1), for which the sliver's row says that none
  crosses;
- the 10 eps ring, for a far end (m2) and for a crossing (m5);
- the change in CI test time, which the unit's row asks for (m6);
- `sharing`'s tolerance is 10 eps, and debug-only (m3).

The row's "First check" told the lane to stop and report if shared vertices
escalate. The answer is `InOnePlane::sharing`, and the body mentions it as an
API and not as that fork's answer.

## Rubric

- **Idiom and structure: 3.** `joined` and `sharing` are small and fit the
  reader, but the "at a found meeting" rule is written once per arm in
  different forms, and one copy leaked into the reader in space.
- **Test quality: 3.** Named differences with rulings, and lists that must
  shrink, are strong; the referee shares the reader's rule, and five mutants
  survive.
- **Honesty of docs and comments: 3.** Limits are unusually frank, but "as
  before", "No production reading changes" and "0" are each false as written.

## Style

Exercised: Q1 to Q7. Q8 only in part: I read `pose.rs`'s circle and line arms
and their module docs whole, and not the rest of that file.

**The three that matter most are S1, S2 and S3.**

- **S1 (Q1, Q3), `sure`.** `tests/common/plane_differential.rs:487`,
  `src/plane_differential.rs:295`, `pose.rs:3907`, `pose.rs:4036`. The rule "a
  chord within the zero of the flatter's tangent is one place" is written four
  times: twice in the reader, once in the referee, once in the judge. A
  referee that applies the reader's rule can only find slips in applying it,
  never a wrong rule. The doc says that the judge "is neither reader", which is
  true of its measurement and not of its threshold.
- **S2 (Q7, Q2), `likely`.** `curve_pair.rs:322`. `joined` is a side list of
  (index, meeting) pairs beside `points`. That a caller must read it before
  excusing a vertex is held by three doc comments and nothing else, and a reader
  that takes `points` alone compiles and is wrong. The index can go stale the
  moment anyone filters `points`. I would have expected the places on the
  meeting that took them in.
- **S3 (Q1), `likely`.** Class: the segment geometry oracle, copied.
  `seg_reach_fuzz.rs`'s `Shape`, `tests/common/plane_differential.rs:259` with
  `stations` and `apart_by`, and `passes_through` at
  `src/plane_differential.rs:187` each evaluate a line or an arc and measure a
  distance. Two of them are called `Shape` in modules that work together, and
  two functions are called `judge_pair` (here and in `validate`).
- **S4 (Q1, Q2), `sure`.** Class: hand-kept lists of test names. `every_row()`
  in `seg.rs:3752`, and the lists behind `rejections.rs:2067`,
  `recorded_directions.rs:2363` and `a_boxed_rectangle_validates.rs:224`. A new
  row left out of its list gets only the few pairs compared as it runs, and not
  the slow comparison of them all. I saw nothing that notices.
- **S5 (Q1), `likely`.** `src/plane_differential.rs:80`-`:92`. `fuzzed` spells a
  phrase for each `Difference` in a match of its own, beside the names that the
  `KNOWN` lists use. One difference has two names, and the body uses a third.
- **S6 (Q7), `likely`.** `pose.rs:2971` and `:3923`. The `Owed::Touch` arms of
  the line and the circle are the same two arms with a different size. The
  `planes == Coplanarity::Read` test sits in that arm and not in `touches`
  above it, which is how M2 happened.
- **S7 (Q5), `sure`.** `crates/geom-brep/README.md:498`: "sees where it would
  excuse a fold or a crossing". It does not see it for M1, m2, m5 or the
  sliver, and no *Not yet* stands beside the sentence, which is where the
  repo's convention wants one.
- **S8 (Q4), `sure`.** `pose.rs:958`: "A pair read as in one plane is offered no
  touch. Its readers take a meeting as a point, and excuse none." It reads as
  though that arm were untouched. The section opens by limiting its rule to
  `Coplanarity::Given`, and the code does not keep to that.
- **S9 (Q6), `likely`.** The 80,000-draw table and the cost of 12 to 80 times
  are numbers in tracker rows with nothing that takes them again. The table's
  "none crosses" is what makes it safe to excuse a vertex by `joined`.
- **S10 (Q2), `unsure`.** `pose.rs:906`-`:960`. The section takes more lines
  than any arm that it explains, and one line (`:929`) runs to 114 columns from
  a re-edit that was not re-wrapped. `curve_pair.rs`'s "excuses these too, and
  reads them first" took me several readings.
- **S11 (Q7), `unsure`.** `plane.rs:289`. `sharing` replaces any vertices named
  before and does not add to them, which a builder-style name does not suggest.

## What was executed, and what was not

**Executed**

- The reader at head and base, from a stand-alone binary, on the draws above.
- `review_j4.rs` against today's `Profile::validate` and `judge_pair`.
- 18 mutants on `in_one_plane_rows` and profile's `plane_differential`, one
  seed. The five survivors and number 14 also on all 609 `curve_pair` rows.
- The differential's slow fuzz: about 57 seeds of each source at 1.37e-12, and
  4 seeds of each at 1e-9 and at 1e-6.

**Not executed**

- The full suites of `geom-brep`, `profile`, `topo`, `sweep` and `step-import`.
- Clippy, rustfmt, rustdoc, `scripts/gates/`, `work.py lint`.
- The 80,000-draw table, the 86,135-pair table and the cost measurement.
- Probes at `Sym`; `on_record` pairs on tilted planes; a body in `topo` that
  shows M2 end to end.

I read no other review or analysis branch and no comment on the PR. No limit or
outage cut the work short.
