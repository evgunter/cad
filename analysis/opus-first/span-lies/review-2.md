# Review of PR 11300 (second, whole unit), head fe4ff49db0 against main d0bc007e210

Start: Tue Dec 29 21:24:57 UTC 2026. End: Wed Dec 30 03:10 UTC 2026.

## Verdict: APPROVE-WITH-FIXES

No MAJOR. No result that main builds is refused or changed, and no volume is wrong, in 68,076 results
compared with main. The fixes are text and rows, and filing what is not filed (1 to 5 below).

## What I ran

- **Fuzz of my own** (`analysis/splice/review-11300-second/r2fuzz.rs`): a wall (cylinder, cone, bore,
  ball, torus, apex cone, box), a tool with an edge in or near it (prisms and rod segments), and a third
  solid (at the same place, near, across, flush, a rod, a drill). Every pair in both orders, and three
  solids nested. Volumes from chords of the primitives, no kernel code, to 2.5e-3 m3. Orders compared
  with each other, and V(A+B) = V(A-B) + V(A.B) + V(B-A) to 2e-6. Tier 3' read on each body.

  | eps | poses | results in both trees | gained | lost | wrong | panics |
  |---|---|---|---|---|---|---|
  | 1e-9 | 464 | 38,916 | 652 | 0 | 0 | 0 |
  | 1e-6 | 280 | 22,680 | 573 | 0 | 0 | 0 |
  | 1.37e-12 | 80 | 6,480 | 144 | 0 | 0 | 0 |

  One set (`x9`, 24 poses) also split its bodies by four planes each, at 1e-9 alone: none lost, none wrong.
- **Soundness fuzz of `pose`** (`lies.rs`): 40,000 random spans at each eps, line, circle and ellipse
  against cylinder, sphere, cone, torus and plane, and boxes on cylinder and sphere.
- **31 mutants** (`mutate.py`), each against 10 changed or neighbouring sweep suites and a set of
  topo's rows, at 1e-9. The ones that survived ran again on the sweep suites at 1e-6 and 1.37e-12
  (not 1 and 30), and 8, 4, 10, 16, 26, 23, 15, 20, 29, 30 on 2,291 topo rows. 1, 21 and 22 ran on
  463 geom-brep rows.
- With no mutant: those sweep suites at three eps, green but for
  `a_pair_equal_to_within_the_band_escalates_on_the_partner_wall`, which the PR lists as main's.
  The topo rows' two reds are tracked under `work/green/` (one is a random search).

**A caution on my first numbers**: my first builds of the two trees shared a target directory, and cargo took one
tree's crates for the other's. I threw all of that away and built each tree in its own. Every number here
is from the second builds, whose main compiled all 14 workspace crates from main's tree.

**Not run**: the author's batteries and whole suites; the slow (`#[ignore]`) rows; topo's rows on main;
the mesher on slit bodies; four or more solids; the census over boxes by a probe of mine; clippy, the
gates and `work.py lint`; editor-core.

## Findings

**1. MINOR. `A.B` along a short chord builds in one operand order and refuses in the other.**
sure, DEMONSTRATED. `W.B` builds and `B.W` refuses `ResultInvalid { Pcurve { NoGeneralLane { Torus, Line } } }`,
in 5 torus poses (1e-9 and 1e-6). On a cylinder at 1e-6 `B.W` refuses `Pcurve { Escalated { GeneralLane } }`
where `W.B` builds. Main refuses both orders of each, so nothing is lost. The PR body and
`work/pcert/a-line-within-the-band-of-a-sphere-or-torus-has-no-general-image.md` both say that the
intersection builds, and say nothing of the order or of a cylinder.
Replay: `CAD_TOLERANCE_EPS=1e-9 KIND=4 FAM=0 THIRD=0 SEED=1031 N=40 ONLY=10`, and
`CAD_TOLERANCE_EPS=1e-6 KIND=0 FAM=0 THIRD=2 SEED=3001 N=40 ONLY=2`.
In 4,944 pairs of a union or an intersection, 12 answer in one order alone where main answers in neither
(6 of them these; 6 escalate on `VertexOnSection` or `SectorSide`). None does where main builds both.

**2. MINOR. Two short-chord poses end as a kernel fault where main refuses by name.**
sure that it happens, unsure of the cause, DEMONSTRATED. All six operations refuse
`JoinDesync { "a site lies on no component of its section" }`; main refuses `CurvedPierceUnsupported`.
Cylinder at 1e-6: `CAD_TOLERANCE_EPS=1e-6 SEED=12 N=50 ONLY=37`. Sphere at 1e-9:
`CAD_TOLERANCE_EPS=1e-9 KIND=3 FAM=0 THIRD=2 SEED=2047 N=40 ONLY=20`. Main gives the same fault in other
poses, so the fault is older than the unit and the unit reaches it more often. I found no row for it among
those that the PR files.

**3. MINOR. No row holds `slit::turns_back`** (`crates/topo/src/boolean/slit.rs:3520`).
sure of the rows, likely of the rest, DEMONSTRATED. Turned off (mutant 8), or with its second reading
dropped (10), nothing goes red in 2,291 topo rows or the sweep suites at three eps. The row that names the
case, `a_keel_with_a_wall_near_tangent_to_the_bore_builds_or_refuses_typed`
(`crates/sweep/tests/a_keel_on_a_bores_ruling.rs:419`), takes either answer. In 60 poses of rod segments on
a bore's ruling, 31 of them within 2e-3 rad of tangent, turning it off changes no result. Dropping the
first reading (9) does go red, in two sweep rows.

**4. MINOR. Two re-stated rows no longer hold what they name** (claim 9).
- `crates/sweep/tests/crossing_equal_rods.rs:313`. sure, DEMONSTRATED. The row asks that
  `WithinBandRead::Within` was decided somewhere in the operation. Main decides it 106 times in the same
  union, as the head does, so the row passes on main. What it replaced (`PlaneOffset`, 12 on main, 0 on
  the head) did tell the two apart.
- `crates/sweep/tests/a_ruling_lying_on_a_wall.rs:273`. sure, BY-INSPECTION. For a lean of 3 zeros, and
  for the extent over the rim, any `Err` passes, a kernel fault too. Main pinned the decision there. The
  volume's tolerance is `1e-12 + 100z` (:324), 1e-4 m3 at eps 1e-6.

**5. MINOR. That row's doc is false.** sure, DEMONSTRATED (the row passes).
`a_ruling_lying_on_a_wall.rs:267` says that at 40 zeros "every op builds but `t \ b`, a ring of no area, as
the ruling's does". The assertion under it lets no operation refuse there, and the ruling's ring builds now.

**6. NOTE. The README's list of what is not yet read misses the cone's apex**
(`crates/geom-brep/README.md`, the first of the two new *Not yet* items). sure, DEMONSTRATED, one span in
40,000. An arc 6 eps long beside the apex, at most 0.86 zeros off the cone, refuses in band at `ApexSpread`,
at 1e-9 and at 1e-6. The list gives the least eps, and a torus in the last 3% of the band.

**7. NOTE. Some newly built bodies do not pass tier 3'.** sure, DEMONSTRATED. Most read `CensusUndecidable`,
the parked P0 class. In five poses 11 results read `BoundaryCrossesItselfUndecided`, which the PR body
says of the bore's keel alone. Eight are unions of three solids, two are `(C-W)+B` and one is `(W-C)-B`. Main
builds none of them. Every volume is right.

**8. NOTE. Mutants that no row I ran holds.** sure of the rows. 16 (`long` in
`census/run_on_curved.rs:153`, a stretch with no length), 22 (the chord's `turn_less_sine` term,
`props/curved.rs`), 23 (`props.rs:6616`, `runs_out_and_back`), 20 (the corner sort) and 15 (the steep
skip, which should change no answer). My volumes cannot see 22: a chord's two faces cancel.
30 (refuse past the root too) also went unnoticed, but it covers only part of that branch, so it says
nothing of the filed row.

**9. NOTE. `analysis/splice/span-lies/two_certificates.rs` does not match this head.** likely, BY-INSPECTION.
Line 25 writes `Surface::Cone { frame, slope }`, which is now `Surface::Cone(Cone)`; line 46 reads `d.0` of
`foot`, which returns `Nearest`. The 337 of 5,915 figure and the tracker row's table come from it, so they
cannot be taken again as the README says.

**10. NOTE. Some refusals take longer.** likely, DEMONSTRATED in sum only. One torus pose at 1.37e-12 took
800 s for its 81 programs against main's 120 s, with the same counts of right and refused. The refusal
moved from `CurvedPierceUnsupported` to a later `GermSectionUnbuilt`. Both ran on a loaded machine. Over
the first four sets the totals are 6,918 s against main's 5,782 s.

**11. NOTE. Three of the unit's files are not rustfmt-clean at the frozen head**: `chain.rs`, `near.rs` and
`two_certificates.rs` in `analysis/splice/span-lies/`. sure, DEMONSTRATED: `local-scripts/hooks/pre-push`
refuses a new branch cut from this head because of them. This review's branch is therefore cut from main.

## The claims

| | verdict | by |
|---|---|---|
| 1 | held | 120,000 spans: none certified that is off by more than the zero. My first oracle flagged 46, all on the cone's other nappe, at most 0.993 zeros off it. No box part-lies. A certificate at three bands gives 136 in 20,000 |
| 2 | held | inspection of every `Pose::Lies` arm that grep finds |
| 3 | held | mutants 2, 3, 5, 6, 7 red, 4 red in a topo row; fuzz. Interval: only by the topo rows |
| 4 | held for a cylinder, cone and bore; on a sphere and a torus as disclosed, but for finding 1 | fuzz with chains. Meshing not checked |
| 5 | held by reading, no row holds it | finding 3 |
| 6 | held | mutants 12, 13, 14, 17 red; 15 and 16 not |
| 7 | held | by hand; mutants 18 and 19 red |
| 8 | held, weakly | sort off: 3,240 results, no answer and no refusal text moves |
| 9 | broken for two rows | finding 4. The other three weaken only as the body says |
| 10 | held for 1, 3, 6; for 5 only its first reading | mutants |
| 11 | spot checks only | "`A.B` builds" on a sphere or torus is too strong (finding 1). Batteries not rerun |
| 12 | held | mutant 21 red (`a_wall_under_a_short_chord_is_measured`), 22 not; the gate table by reading |
| 13 | held | mutant 24 red; nothing lost |
| 14 | held by reading and topo's rows | no box probe of mine |

## The first review's findings

| | | by |
|---|---|---|
| F1 | mended | its row at three eps; mutants 3 and 5 red it |
| F2 | mended | no operation that main builds lost, in either order; mutant 28 red |
| F3 | mended on a cylinder. On a sphere and a torus the loss is as small as the body says: 160 poses with a forced short chord on those walls lose nothing (80 more there too, though one set of 40 met no short chord and tests nothing) | fuzz |
| F4 | mended where main builds. Two new `CarryRefused` on a box where main refused `EdgeInFace` | set `p9` |
| F5 | the code asks for both readings, as wanted | inspection |
| F6 | not mended for `turns_back` | finding 3. I had no list of the five mutants, so I speak of mine |
| F7 | recorded beside the rule; one more case, finding 6 | `lies.rs` |
| F8 | mended: the body lists its main reds | reading |
| F9 | filed at P1 | reading; mesher not run |
| F10 | mended: such a line refuses now | reading |
| Known loss (slit not drawn at 1e-6) | filed at P1, stated in the body | its row passes |

## Deviations

- C5's refusal past the root is not built: disclosed in the body, marked *Not yet* beside the rule, filed.
- A sphere's or torus's slit is refused: disclosed and filed. **Silent**: the operand order (finding 1).
- **Silent**: the cone's apex (finding 6).
- The two certificates stay two: filed.

## Style

Questions exercised: Q1 to Q8. Q1's and Q2's greps ran over the added lines only.

**S1 (matters most). One rule is written twice: "where the middle is not placed, an end of the piece answers".**
`crates/topo/src/boolean/slit.rs:2215` (`piece_placed`) and `crates/topo/src/line_runs.rs:240`
(`off_the_boundary`). They differ: the first takes an end that is in alone, the second one that is in or
out. Neither names the other. I would look for a third wherever a midpoint stands for a run. likely.

**S2 (matters most). Rows that take "builds or refuses typed".** `a_keel_on_a_bores_ruling.rs:419`,
`a_ruling_lying_on_a_wall.rs:273`, `a_closed_rider_lying_in_a_face.rs:272`. Such a row goes red on a wrong
body alone, so a change that turns every build into a refusal passes it. Findings 3 and 4 are two cases of
the class. They would be found by searching the changed suites for a `continue` or `return` in an `Err`
arm. sure.

**S3 (matters most). `on_the_stretch` is hard to follow.** `crates/topo/src/boolean/face_reading.rs:619`.
"Past the root" is asked in four places by three means (`or_the_ends`, the filter of `left_out`, a guard
on `place?`), and `owed` is assigned twice. Whether one of them was missed cannot be seen by reading. My
mutant of the rule covered only one of them for that reason. likely.

**S4. The walk of a curved face and the plane's are two copies by argument.**
`crates/topo/src/census/run_on_curved.rs:22` says that it "is the rule for a plane" with a difference, and
the PR body says why the walks stay two. Nothing holds the shared part in step. unsure.

**S5. The comments outweigh the code.** `run_on_curved.rs:22-56` is 35 lines over a 16-line function, and
its fourth paragraph (a side that is unread) explains code in another function. `on_the_stretch` has about
35 lines of doc. The arguments are good, and they are where a stale sentence will hide: finding 5 is one. likely.

**S6. The battery README mixes mains.** `analysis/splice/span-lies/README.md`: two rows of the table are
against `d0bc007e21` and one against `e1ade67762`, under a heading that says "against main". The counts have
no register that takes them again (Q6), and one of the files no longer matches the code (finding 9). sure.

**S7. `turns_back` answers a plain `bool`.** `slit.rs:3520`. "Not shown", "a spline" and "no" are one
answer, and only the doc says that the lean then decides. unsure.

I found no text left that relies on `EdgeInFaceGap::CurvedFace` outside closed rows.

## Ratings

- **Idiom and structure: 3.** `ordered_cuts`, `WallParts` and `boundary_cuts` each became one home;
  `on_the_stretch` and the repeated end rule pull the other way.
- **Test quality: 3.** 23 of the 31 mutants go red, most in a row named for the case; `turns_back`
  is not held and two rows lost their teeth.
- **Honesty of docs and comments: 4.** The body states its losses and its unbuilt rule plainly, and my
  numbers agree with it. Findings 1, 5 and 6 are the exceptions.
