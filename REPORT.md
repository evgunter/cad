# Review of PR 12060, "A flat cut across a joint of two rods can be pushed outward"

Head reviewed: `edd817d41294039c1cd56d5444d63904b67fe453`, merge base `4c336bbfb`.

## Verdict: APPROVE-WITH-FIXES

I found no wrong body. The way round, the start parameter, the turn and the stored curve are right wherever
I could check them, and the rows go red for every such mutant except one. The fix I would ask for before
merge is finding 1: main accepts a move of zero, or of less than ε, on a joint, and this head refuses it.

## Findings

No MAJOR finding.

### MINOR

**1. A move of zero, or of less than ε, on a flat across a loop now refuses. Main accepts it.**
`replace_face.rs` `plan_reanchors` (the `Curve3::Periodic` arm at 4755-4762); `offset_derive.rs` `travel`
finds `Sign::Zero`, so the corner gets no root there.
DEMONSTRATED, sure. Joint of radius 1 and 0.5 at a right angle, flat at y = 0.1, ε = 1e-9:

| d | main | this head |
|---|---|---|
| 0, 1e-12, 1e-10, ±3e-10, 5e-10, -9e-10 | accepted, right volume | `CornerSection`, `Unsupported` |
| the same, flat clear of the loop (r .5, lift .7, y = 1.1) | accepted | accepted |

- Over 12 cuts of two joints, ±0.3ε: main accepts 24 of 24, this head 0 of 24. The same at ε = 1e-6
  (d = 0, 1e-7, ±5e-7).
- The words are false for it: "the corner was not followed along that edge's closed curve, so which way round
  it went is not known. There is no way through yet". The corner did not go anywhere.
- The body does not report it. It says that a corner with a known place and no root refuses by name, and not
  that d = 0 is one. The closed row's own table lists "outward ε/2: accepted" on main.
- Not MAJOR, because it is a typed refusal of a move with no effect, and I found no caller in `editor-core`
  of this door (it takes shell and draft). It is a public door, and it takes d = 0 on other bodies.

**2. The refusal on the order of the ends is reached, by one flat on an ordinary joint.**
The body says "a guard that no pose I ran reaches". DEMONSTRATED, sure, by a trace in the guard and by
removing it.
- `ReanchorCollapse` (the new `is_ahead` guard) is hit in `tilted 1` cases 7 and 11 (one tilted flat, moved
  in by 0.218 and 0.188), and 3 of 231 moves of bodies with two flats change their answer without it.
- By hand: radius 0.5 at a right angle, notch `y > 0.1, z < -0.3`, the `z` flat moved by -0.11, -0.2 or -0.3.
  The corner slides past the vertex where the rod's own seam parts the loop, and the arc's ends change order.
- Its words are true there. The direct cut has 10 faces for 12, so that arc is gone.
- `MovedCornersPass` from the new site: never seen in the traced runs (about 280 moves). Why, by inspection,
  likely: a corner moved outward can pass the arc's other end only where that end stands above the flat. That
  needs a notch, and there the flat's own boundary edge runs out at the same moment and refuses first.
- Without either guard the attach door still refuses (`StatedInterval`, `Forward`). So the guard gives the
  name, and does not prevent a wrong body.
- No row covers it: both guards can be removed and the rows stay green (claim 10).

**3. No row pins the turn for a corner that goes more than half a turn from the old arc's middle.**
DEMONSTRATED, sure. Mutant `turn_near_mid` brings each found parameter to the turn nearest the old span's
middle. All 7 rows stay green. It is not an equivalent mutant: radius 0.8, tilt 1.0, lift 0.1, flat at
y = -0.69 moved by 1.58 is served rightly here (33.9339131301 for a direct cut's 33.9339131301), and refuses
`ReanchorCollapse` under it. This is the simplification that the doc comment warns against, and the other
closed curves are brought to a turn in just that way. A long, lopsided loop in the rows would close it.

**4. "Both are served now" is wider than what is served.** The survey cuts only flats that are parallel to
the rods' plane. DEMONSTRATED, sure for the counts. With tilted flats (seed 2, 90 joints), of the outward
moves whose direct cut has the same vertices, edges and faces, 60 are served and 47 refuse, all typed:
`MovedEdgeOffRegion` 34, `MovedCornersPass` 5, `CornerSection` "found by a search" 4, `NoRoot` 3,
`VertexDisagreement` 1.
- These come from the flat's own sections (ellipses), not the loops, and main refuses the same family
  inward too. A tracker row covers part of it
  (`work/boxfinish/an-offset-corner-of-a-round-edge-past-the-middle-of-a-round-wall-refuses.md`, P1).
- "What still refuses" does not name them, so a reader takes the joint as done for any flat.

### NOTE

**5. The filed row on the plain rod is narrower than its fault.** DEMONSTRATED, sure for the refusals; the
cause is likely. Radius 0.5, flat at y = 0.4999, moved *in* by 0.1, 0.15, 0.2, 0.25 or 0.45 refuses `Op`,
`StatedInterval`, "runs backwards by 10.07 m ... 42.3 m"; by 0.3 it is served. Main says the same for 0.2.
42 m is far more than one turn of any circle on that body, which looks like a Newton step from near the top
landing many turns away, and not the "wrong turn or other meeting" that
`a-rods-low-flat-pushed-near-its-mirror-height-refuses-as-a-turn-too-many.md` suggests.

**6. `MovedCornersPass` has words that are false in some outward poses, from older sites.** DEMONSTRATED,
sure. Radius 0.5, flats `y < -0.43` and a mild tilted one, the first moved by 0.10 or 0.167: "carries two corners
of a face past each other", while the direct cut keeps all 15 edges. The refusal is `corners_in_order` on a
flat's own edge, whose doc comment has a *Not yet* for this. Main refused earlier with another name.

**7. Refusals for a move past the loop lost a useful sentence.** BY-INSPECTION, sure. Main's
`ReanchorCollapse` gave the distance and "use an offset shorter than that edge". The same inward moves now
mostly say "the moved surface does not meet the edge near the corner". True, but less useful.

**8. A served outward push need not equal a cut of the whole joint, and rightly.** DEMONSTRATED. Where the
first cut took a whole end cap away, the push extends the walls it has. Cut back at the
old plane, the moved body gives the old one: 18 such moves, all 18.

## The claims

| # | | by what |
|---|---|---|
| 1 | **held** | over 800 served moves of flats on loops at any tilt, two tops of unequal height, radii 0.999, 1 and 1.0001, off-axis and skew rods, cones and balls: volumes within 6e-7 of an integral that uses no kernel code, but for note 8 |
| 2 | **held** | spans equal a direct cut's up to whole turns, through chains out, in, past the start |
| 3 | **held** | 177 two-step moves in tilted seeds 1 and 2, 130 chain steps: spans equal the single move's every time |
| 4 | **fell** in part | `ReanchorCollapse` is reached (finding 2), and is true in its words. `MovedCornersPass` not reached from the new site |
| 5 | **held** | sweep below |
| 6 | **held**, by reading | `param_on` gives no parameter for a loop, and `param_beside` gives `along` none |
| 7 | **fell** in part | for \|d\| < ε (finding 1). Held for the rest: 310 moves accepted by both, same volume within 1e-8, no other regression |
| 8 | **held** for what I ran | mesh, two further cuts, a union, a shell, a turn and a mirror and then a move: 21 of 22 bodies alike with the direct cut's; the 22nd is note 8's. Fillets and names not run |
| 9 | **held** | cylinder, cone and ball, below. The row is there, and P2 is a fair rank |
| 10 | **fell** in part | findings 2 and 3 |

**Claim 1, more.** The first root is where the corner goes, because the walk takes its way from the height's
rate at the old corner and refuses if it goes back through the old plane. Poses made to break that all
refuse: a lower top overtaken by the plane, a foot overtaken inward, two arcs that merge into one. I could
not make one that is served wrongly. A corner that starts exactly at a top or foot was not made. The nearest
was 1e-4 under a top, and it was served or refused rightly but for finding 5's refusal.

In the poses that I looked into, `VertexDisagreement` says that two edges carry a corner to points 1.5 to 2 m
apart. By inspection,
likely, the wrong one is the conic's root (`kept_root`), and the loop's root is right.

**Claim 5, the sweep.** Pattern: every non-test `carrier()` that is cloned, and every `StatedCurve::new`,
read for what goes into an `EdgeCurveSpec`. Beside the table's sites:
- `transform`, `mirror`, `graft`, `merge_faces`, `chord_join`, `seqgen` carry `stored_carrier()`.
- `IntersectionDraft::of` (`certify.rs:5619`) clones the view, and a kept draft hands back a description only.
- `blend/surgery.rs:7027` states a new contact curve, not an existing edge's.
- `blend/battery.rs:546` and `node_lens`, `lift`, `mint`, `site`, `reduce` clone the view to read it.
- `draft.rs` makes lines between planes only.
- `step-import/adopt.rs:470` states what the file gives.

The view can still be had in one line (`StatedCurve::new(c.carrier().clone())`), and nothing but a comment
stops it. The body says so and links a row.

**Claim 7, more.** Rows compared move by move with a build of the merge base: tilted seed 2 (241 moves),
two flats seed 1 (540), cone and ball (265). Main's 310 accepted moves there are all accepted here.

**Claim 9, more.** Written to STEP, read back: 21 of 22 alike in volume with the direct cut's file, and moved
in again alike in 19, both refusing in 2. Moved out after reading: 21 of 22 refuse on both bodies, as the row
says. Cone and ball joints: 88 moved bodies moved back give the first body within 7e-9; 3 refuse, typed.
One ball body moved out and one moved in (`others 1`, cases 6 and 52) come back from the door and then fail
`finish`. Main does the same in both.

**Claim 10, the mutants**, on the 7 rows about loops (joint, bore, bulge, read-back):

| mutant | rows red |
|---|---|
| the way round flipped | 5 |
| start from the old arc's middle / from the other end | 7 / 6 |
| parameter brought into the first turn | 3 |
| a turn added to the end / to both ends | 5 / 3 |
| **turn nearest the old middle** | **0** (finding 3) |
| the view stored | 3 |
| an equal curve stored, not shared | 1 |
| **the `is_ahead` guard removed / the `corners_in_order` guard removed** | **0 / 0** (finding 2) |
| the early `NoRoot` on a loop removed | 1 |

## Deviations from the body and the rows

- Silent: finding 1 (d under ε), finding 4 (tilted flats).
- Reported and right: STEP read-back, the plain rod's row, no type for "as read", `f64` only.
- Reported and wrong: "a guard that no pose I ran reaches" may be true of the runs, and it reads as a claim
  about the kernel.
- At ε = 1e-6 and 1.37e-12 my smaller samples (seed 5, 14 joints) give right bodies too.

## Rubric

- Idiom and structure: **4**. One place finds the corner, and the turn is never inferred from a point. The
  second cutter (Style 1) costs the point.
- Test quality: **4**. Volumes, meshes, shared loops and there-and-back spans are pinned against an
  independent integral. The guards and the half-turn case are not pinned.
- Doc and comment honesty: **4**. Measured numbers, named gaps, filed rows. Findings 1 and 2 are the misses.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6. Q7 and Q8 gave nothing that I would report.
**Items 1 and 2 matter most.**

1. **Q1, Q4: a second cutter of a loop's view.** `offset_restate.rs:189` `as_read` does what
   `geom-brep/src/certify.rs:7143` `reading_of` does: match `Periodic`, take the clamped view over the span,
   wrap it in `Nurbs`, borrow every other kind. `reading_of` documents itself as "The one cutter: an edge's
   checks, a search's limbs and a certificate proved again read a carrier over a span through it, so they
   read one net". That is no longer true, and the PR did not touch the sentence. `Curve3::clamped_net` is a
   third spelling of the middle step. The two agree today because both end in `PeriodicNurbs3::clamped_view`.
   The class: a private helper in one crate copied in the next, since it is `pub(crate)`. Sure.
2. **Q3: refusal rows that accept either of two names.**
   `a_flat_across_a_rod_joint_moves_along_its_loops.rs:183-195` and
   `an_offset_corner_travels_along_its_held_edge.rs:417-428` take `ReanchorCollapse` or `NoRoot`. The second
   was exact (`ReanchorCollapse`) before this PR. So neither says which refusal a user gets, and with
   the guard's removal green, `ReanchorCollapse` on a loop is pinned by nothing. Sure.
3. **Q2, Q5: the doc comment states a rule for the user of `plan_reanchors` that has an unstated case.**
   `replace_face.rs:4613` on says that an end no root placed is refused. It does not say that a corner which
   does not move is such an end (finding 1). The comment at the arm, "a point of a loop does not say which way
   round the corner went", argues past the case where it went nowhere. Sure.
4. **Q1: the survey example repeats its rows' helpers.** `rod_joint_flat_probe.rs:27` `arcs`, its slack at 60
   and its comparison at 195 are the test file's `arcs`, `volume_slack` and tolerance under other constants
   (`1e-6 + 100ε` there, `100·max(ε, 1e-9)` in the test at 126). The joint itself has a shared home in
   `test_support/rod_joint.rs`; these do not. Likely worth little.
5. **Q6: the survey's counts have no register.** The body's tables come from an example that no job
   runs. Nothing computes with them, so this is small, but the body does not give that reason. Sure.
6. **Q2: a comment line left unwrapped.** `replace_face.rs:4716` runs past the width of its neighbours, where
   a sentence was put in front of an old one. Sure.

## What I ran, and what I did not

Ran, all at `f64`, release at opt-level 1: my probe (`crates/step-import/examples/probe12060.rs`) on this
head, on the merge base and with 13 mutants switched by an environment variable
(`review-probes/mutants12060.py`); the PR's rows through `crates/step-import/examples/rows12060.rs`: all 17
of three files with no mutant, 7 of them under each mutant.

Runs: tilted flats, seeds 1 and 2 at 90 joints and seed 5 at two more ε;
two flats, seed 1 at 90 and part of seed 3; chains with readers, 25 joints; cones and balls, 60; small moves,
12 cuts by 16 sizes; joints near a top, partly (76 moves, stopped by its time limit).

- One of my checks was at fault, not the code: it called the bodies of note 8 wrong. All single moves
  were settled by cutting them back, but for two near-top moves (`tops 1`, case 18) and one chain (case 17),
  which have lost an end cap and which I take for the same.
- Not run: fillets, a second shell, the document's names, `Interval` and the other scalars, the whole test
  suite, clippy, the PR's own survey, the outward moves of `offset_axial` and `shell` on a loop.
- One wide `git log --all -S` in my own clone printed three commit subjects of unrelated work ("The body of
  the pull request for the cone's one root", "PR A's body at ...", "probe r28: ..."). I did not check which
  branches they are on, and opened none of them. I also saw file names in a shared scratch folder. I
  opened no `shell/review-*` branch, no log named in the brief and no other transcript.

Start 2026-12-29 01:42 UTC, end 03:13 UTC.
Tokens (my own transcript, each message id once): input 174, output 101,713, cache write 536,254, cache read
19,332,030; taken just before this file was committed, so the last few calls are not in it.
