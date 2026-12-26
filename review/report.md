# Review of PR 11541: the revolve mints a spheroid from an ellipse arc centred on its axis

Frozen head `1e91edbfdfdfcc05b0132fe79c97b41636a9ed7d`, read as
`git diff 6c04d5376..1e91edbfd`.

## Verdict: APPROVE-WITH-FIXES

0 MAJOR, 5 MINOR, 7 NOTE.

The geometry is right wherever I could ask it. No wall came out swapped, turned
or inside out, no arc off the axis past the band was taken, and no line or
circle moved. What needs fixing is what the refusals say, two places in the
tests that hold nothing, and three stale sentences.

## MINOR

**M1. A spheroid that needs a wedge is refused as a possible kernel bug, with
advice to check the inputs.** DEMONSTRATED. `crates/sweep/src/swept.rs:319-367`
(`sliver_text`, the `WedgeRung::Kind` arm at 336).
Every wedge, band, bowl and waist that I revolved through the public door says:

> how the faces at the cap rim at loop 0 segment 0 meet, one of them on a
> spheroid, whose curvature the kernel does not yet read is undecided: margin is
> invalid (NaN or a refused enclosure) against the ambiguity band (1e-9, 1e-8).
> Recourse: check the operation's inputs upstream, then move the geometry; an
> unreadable margin may indicate a kernel bug worth reporting

The profile is sound, the inputs are fine and moving the geometry does nothing.
DESIGN `[loud-failure]` wants valid input that is not built yet to be plainly
that. The arm is older than this PR, but no revolve could reach it: before, the
same profile got the honest `EllipseUnbuilt`, with a way out that works. The
blend has the right sentence for the same rung already (`blend/mod.rs:3199`,
"is not read yet … `NOT_YET_ENDING`"). The PR's own row,
`a_spheroids_revolve_is_refused_for_its_kind_alone`, says that "a refusal that
blamed it would be wrong" and then asserts the rung and not the words, so it
passes. That a spheroid refuses is agreed. What it says is claim 10.
Only the full half ellipse (`CertifyError::KindUnbuilt`) reads true: "the
geometry is valid".

**M2. `EllipseUnbuilt { off: Centre }` promises a wall that no kernel will build,
and its first way out can lead to a second refusal that sends the user back.**
DEMONSTRATED. `crates/sweep/src/revolve/mod.rs:1007-1021`.
- *An arc off centre that also crosses the axis* (radii 1 and 0.5, anomalies
  0.64 to 5.64, axis at x = −0.3) is told that its wall is one "the kernel does
  not build yet", and to use circular arcs. The circular arc of the same shape
  gets `ArcCrossesAxis`, "move the profile clear of the axis". So "yet" is false
  and the second way out fails too. The doc comment and the PR body disclose that
  the crossing is not asked. The user's sentence does not.
- *A whole ellipse clear of its axis*, the plain way to ask for an oval ring, is
  told first to "centre the ellipse on the revolve axis". Done, it gets
  `ArcCrossesAxis`: "move the profile clear of the axis". Followed in turn, the
  two sentences are a loop. A whole ellipse centred on the axis always crosses it
  (`a_whole_ellipse_about_its_axis_crosses_it`), so for it the first way out never
  works. The second does.

**M3. No row holds that two different ellipses stay two walls.** DEMONSTRATED.
`swept.rs:1585-1598`. With the cosurface margin replaced by zero (mutant
`gap_zero`) every adjacent pair of ellipse arcs that turn the same way joins into
one wall, and nothing goes red: neither the lib rows nor the 250 revolve, sweep,
path and ellipse rows of the `ci` profile. `two_arcs_of_one_ellipse_are_one_wall`
only has the joining side. The code is right today (`k3_runs_apart`: carriers 1e4
escalate thresholds apart in one semi-axis stay two walls; nearer ones the
profile refuses first).

**M4. `TurnLeg`'s ellipse arm cannot be reached, which claim 8 says no refusing
verb gains.** DEMONSTRATED. `revolve/leg.rs:283-303` and `axis::ellipse_reach`
(`axis.rs:286`), which has no other caller outside tests. `path_sweep` is
`TurnLeg`'s only user, and it reads the section's runs as an extrude's first
(`path_sweep.rs:662`), so an ellipse section on a turn leg refuses as
`Section { EllipseUnbuilt }` before any `TurnLeg` exists (`k3_path_turn`, axis
clear of the section and through its centre, either way round). `TurnLeg` takes
the revolve's own arm type, so the compiler does not see this. Mutant
`axial_reach` (the reach read as zero) survives. The arm wakes when the extrude
turns its own on, with nothing holding it. It wants a row on `axial_reach`
itself, or a type that refuses.

**M5. Three sentences that this change made false.** BY-INSPECTION.
- `crates/sweep/tests/a_spheroid_face_refuses_by_its_kind_at_rest.rs:5`: "No door
  mints a spheroid".
- `docs/predicate-dimension-audit.md:435`: `SpheroidRadii::of` has "no caller
  outside tests". `classify_segment` is one now.
- `crates/geom-brep/README.md:324-325`: its *Not yet* for a curve on a spheroid
  links this row. Since the split that debt belongs to
  `a-spheroid-face-is-read-by-every-reader-at-rest`, and the link will point at a
  finished row. Still so on main when I fetched it.

## NOTE

- **N1. "Asks nothing of `a − c`" is not pinned.** DEMONSTRATED. A lever of
  `|a − c|` (mutant `lever_diff`) survives every row: both rows' ellipses are
  10:1, where the two levers are a tenth apart and the row's steps are coarser.
  The disclosed price, a nearly round arc refused at a tilt that moves nothing, has
  no row either. `axis.rs:1005-1013`.
- **N2. The run's re-read end phase has no reader.** DEMONSTRATED by mutant and by
  search. `swept.rs:660` computes `phases[1]` after the collapse, and everything
  downstream reads `phases[0]` and the sweep. Its row holds the field, not a wall.
  Kept as `next` names it, no meridian moves.
- **N3. Three `resting_on`s of the spheroid are held by nothing**: the centre, the
  radii and the run's ellipse (mutants `no_rest_centre`, `no_rest_radii`,
  `no_rest_run` survive the lib rows). `axis.rs:1058-1059`, `swept.rs:685`.
- **N4. `section_centre`'s two ellipse arms are unreachable until a body builds,
  and unheld** (`partial.rs:752,762`; mutants `section_one`, `section_apex`
  survive). They are not on the PR's list of rows owed by the readers' lane.
- **N5. `revolve_admits` answers yes to every spheroid that `revolve` then
  refuses.** DEMONSTRATED. Its doc says that an `Ok` is no promise, so it breaks
  no contract. But the viewer offers its lines by it (`viewer/src/axispick.rs:272`),
  so until the readers land a pick that was marked refused, with a reason, becomes
  a revolve that fails with M1's sentence.
- **N6. The mate prompt names a face nobody can make yet.** BY-INSPECTION. The
  removed comment's reason, "no feature makes a face on one", stays true until the
  readers land. The spec asks for the words, so this is only the order of landing.
- **N7. `offer_rows::every_sphere_offer_passes_just_below_it` fails here, and
  fails the same on the base `6c04d5376`.** DEMONSTRATED on both, under plain
  `cargo test`. The `ci` profile skips it. Not this PR's, and I did not look for
  the cause.

## The claims

| # | Result | What I ran |
|---|---|---|
| 1 | **Held** | `k3_oracle`, sharing no code with the wall: 18,432 walls, six radii pairs (10:1 both ways among them), half, band, bowl and waist, all four quarter turns of the principal direction, both windings, both sides of the axis, both headings, three poses, two planes (one tilted and moved), one full turn and three wedges. Points of the arc turned by hand lie on the surface (worst 3.8e-13 m, poses up to 40 m off), and chart points lie on the drawn ellipse. At ε 1e-9, 1e-6 and 1.37e-12 |
| 2 | **Held** | The same run: the axis is the authored heading, the seam points at the profile, `v = +π/2` is the pole on the heading's side, and a step along the outward normal leaves the profile while a step against it enters. The oracle goes red with the radii swapped, the sense turned and the frame reflected |
| 3 | **Held** | `k3_band_edges`: 0.9 and 1.1 of each threshold, at the three ε. Zero, in band or off as asked wherever the ellipse is the first to answer; elsewhere a straight side's own sliver comes first. **The lever is an upper bound.** Proof: the Hausdorff distance of two convex bodies is the greatest difference of their support functions. The ellipse's is `h = √(a²cos² + c²sin²)`, and `max|h′| = |a − c|` (at `tan² = a/c`, where `h² = ac`). So a tilt φ moves the locus by at most `φ·|a − c|`. That is under `max(a, c)·sin φ` unless `min/max < φ²/6`, which no semi-axis past the band allows at a φ of the band's size. Numerically the ratio never passes 1 (0.9999 at 1:1e-4). Wrongly refused: a nearly round arc, for example semi-axes 2 escalate thresholds apart at a tilt of 1e-3. It is said at the lever, in the decision's doc and in the row. The user's sentence is true of the drawing |
| 4 | **Held** | `k3_near_circle`: semi-axes 1.01, 3 and 1000 escalate thresholds apart, either longer, four namings: the right two radii each time. By reading, nothing divides by or takes the sign of `a − c` |
| 5 | **Held, half of it untested in the PR** (M3) | `k3_runs`: 5,760 runs, all 16 pairs of namings, joints near a pole and across phase 0, up to the whole half, both windings and sides. One wall, sweep, start and end phases agreeing to 1e-13 and the meridian ending on its vertex |
| 6 | **Held for what is found; the refusal off centre is not true** (M2) | `k3_fuzz_sides`: 6,000 random arcs against the arc sampled: 1,548 spheroids, 4,451 crossings, one too near to judge, none misjudged. `k3_far_side_between_poles`: an arc round the far side with both ends on the axis is `ArcCrossesAxis` |
| 7 | **Held as far as asked** | Both ends meet their vertices at `f64` (near and turned), `Interval` (the gap's enclosure reaches zero to the rounding of π, widest 3.1e-14), `Dual64` (values only; derivatives not compared), and `Sym<f64>` (the end gap reads Zero, half and band, both namings). `Sym<Interval>` not asked. It asks no band. By reading, its only failure is the panic in `validated_semi_axis`, behind the profile's gate |
| 8 | **Broken for the path sweep's turn leg** (M4), held for extrude, loft, strut and wrap | By compile and reading for the four. A verb turns the arm on with one associated type. I found no simpler shape that keeps two-arm matches exhaustive; see S1 for what is heavier than it needs to be |
| 9 | **Held** | `k3_dump` built on the base and on the head: 14 line and circle shapes, 3 planes, 4 axes (two within and near the band), 4 turns. All 672 answers, 468 of them built bodies, printed whole with their verdict logs, classifications and refusal texts: 42.6 MB, **byte for byte the same**. The dropped parameters had one caller, which passed the defaults (read) |
| 10 | **Broken in two places** (M1, M2) | `EllipsePrincipal`'s and `ArcCenter`'s slivers read true, and so does `EllipseUnbuilt { Principal }` |
| 11 | **Held for code; three prose sites missed** (M5) | Searched for every `SweptKind::`, `WallKind`, `SegmentKind::Ellipse`, `RevolveError` and `ClearanceDecision` use, `if let`/`matches!`/`let … else` included, and by prose for "no door", "nothing mints", "ellipse arc" and the row's id |
| 12 | **Mostly held** | 29 mutants, below |

### Mutants

Switched by `K3_MUTANT` in one build. "Red" is a lib row other than N7's.

- **Red (19):** the radii swapped, in either form (2), the lever at the lesser
  semi-axis, the lever doubled, the interior's point taken as the far one, that
  point not scaled, the interior skipped, the centre's verdict skipped, the sense,
  the wall's frame left as the reflected azimuth, the reach along one semi-axis
  only, the reach over the whole ellipse, the reach's low side skipped, the phases
  kept in a reversal, the sweep kept in a reversal, the run's phase, the run's
  sweep, the sine, the meridian's frame turned a quarter.
- **Alive and mattering (8):** `gap_zero` (M3), `axial_reach` (M4), `lever_diff`
  (N1), `no_rest_centre`, `no_rest_radii`, `no_rest_run` (N3), `section_one`,
  `section_apex` (N4).
- **Alive and near equivalent (2):** the interior metered at the greater semi-axis
  (it can matter only on an ellipse about as small as the band), and the turn left
  out of the cosurface test.
- `gap_zero`, `axial_reach`, `lever_diff` and `section_apex` also survive the 250
  `ci` rows named below. The other six I ran against the lib rows alone.
- My oracle, tried on three of them (the radii, the sense, the frame), goes red on
  each.

## Spec deviations

Reported by the PR, and fair: the readers split off; the lever at the greater
semi-axis and not "the semi-axis it turns" (an improvement: at 10:1 the letter
lets a tilt of 9ε pass); 990 m for 1e3; the crossing off centre not asked (see
M2); no body at rest.

Not reported: N4's two arms are owed rows and are not on the PR's list for the
readers' lane; and, the spec's "naming SPLINEWALL's row" is met in the variant's
doc and not in what the user reads, which I think is right.

## Rubric

- **Idiom and structure: 4.** One classification arm, one membership predicate
  shared with the circle, and the refusing verbs untouched. `EllipseArm` is a lot
  of trait for its job, and one arm is dead.
- **Test quality: 4.** The rows hold the kind, the frame, the sense and both
  verdicts, and 19 of 29 mutants die. The run's other side is missing, and the build's
  row never reads the sentence that it is about.
- **Honesty of docs and comments: 4.** The lever's price and the unasked crossing
  are said plainly. Three stale sentences, and "yet" in M2.

## Style

Asked: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8. The ones that matter most are S1, S2 and S3.

- **S1. `EllipseArm` holds four things for one question** (Q7, likely).
  `swept.rs:371-415`. An associated refusal, `admit`, `get` and `map`, an
  associated type on `SweptChord`, and a type parameter with a default on three
  types. The refusal is always `EllipseUnbuilt` or `Infallible`. `get` and `map`
  exist because the shared bodies are written once for both. It works, and I would
  still have tried a plain conversion for the crossing.
- **S2. A silent `None` where two ellipses cannot be compared** (Q2, unsure).
  `swept.rs:1585-1598`. `SketchSpan::ellipse(…).ok()` throws its typed refusal
  away, and "not compared" then means two walls. The comment says "as there", of
  the profile. In this repo a dropped refusal deserves a reason at the site for why
  it cannot happen here, or a panic. I could not make it happen.
- **S3. The sphere's arm and the spheroid's are written side by side and not
  together** (Q1, likely). `axis.rs:870-930` and `988-1064`. Each decides
  `ArcCenter`, reads the interior through `turn_past`, builds `ArcCrossesAxis`,
  mints a witness into `WallInvariant` and asks `centre_on_material_side` with the
  same `if reverse`. Only the tilt and the metering differ. A third conic would be
  a third copy.
- **S4. `validated_semi_axis` is `validated_arc_radius` with another constant**
  (Q1, sure). `swept.rs:2331-2358`. The GERM row on the arc's radius being decided
  again at each mint was touched here only for a rename. The semi-axes now have the
  same three mints (the gate, `SpheroidRadii::new`, this one) and are not on it.
- **S5. `SweptEllipse` is `SegmentKind::Ellipse`'s three fields again** (Q1, sure).
  `swept.rs:417-427`, unpacked and packed at 474-485. `SweptKind` was a copy of
  `SegmentKind` before, so this extends a pattern and does not start one.
- **S6. Prose that still says circle** (Q4, likely). `swept.rs:1641`, `1736`: a
  loop whose every join continues one carrier "is a circle cut into arcs", where
  `cosurface` now joins ellipse arcs. A whole ellipse on the axis is refused first,
  so it stays true of the revolve and stops being true when the extrude turns its
  arm on. `wall_runs`' argument for its `unreachable!` leans on the same sentence.
- **S7. Doc paragraphs left ragged by insertion** (sure, small). `axis.rs:8-13`,
  `revolve/mod.rs:714-717` and `950-956`, `partial.rs:735-740`, `swept.rs:1543`:
  lines past the usual width beside two-word lines.
- **S8. The reach is the largest comment-to-code ratio here** (Q2, unsure).
  `turn_past`'s doc now covers a sketch vector and a phase vector "of any length",
  and nothing in the types tells the two apart: a caller that passed a sketch
  vector for an ellipse would compile and be wrong. My mutant `interior_unscaled`
  is that mistake, and four rows catch it.
- **S9. "Axis" does two jobs in one sentence** (unsure). `revolve/mod.rs:968`:
  "whether an axis of the ellipse arc … lies along the revolve axis". It reads,
  slowly.

## What I executed

On the frozen head with my probes added (they are on this branch, in
`crates/sweep/src/revolve/review_k3_rows.rs` and `k3_dump.rs`, with the mutants in
`src`):

- My probes at ε 1e-9, and all but the scalar, `Sym`, path, fuzz and way-out ones
  at 1e-6 and 1.37e-12.
- The PR's nine rows in `spheroid_rows` at the three ε: pass.
- `cargo nextest run -p sweep --lib --test all --profile ci`, filtered to revolve,
  spheroid, ellipse, path and chain: 250 of 250 at 1e-6 and at 1.37e-12; 180 of 180
  at 1e-9 on a narrower filter. This closes part of what the PR says it had not
  finished.
- On the clean head: every script in `scripts/gates`, `work.py lint`,
  `cargo fmt --check`, and rustdoc on `sweep` with all features and warnings
  denied: clean.
- The base `6c04d5376`, for claim 9 and N7.

## What I did not

The whole of `sweep` at any ε, clippy, the slow set, any test of `geom`, `profile`,
`viewer`, `editor-core` or `pncad-py`, the whole doc gate, derivatives at `Dual64`,
and `Sym<Interval>`. The viewer's and Python's changes I only read. I read PRs 10460
and 10812 by their descriptions and not their code, so on whether `EllipseArm` suits
them I have an opinion and no evidence.
