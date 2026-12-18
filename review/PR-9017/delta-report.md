# Delta read of PR 9017, frozen head `b98d73433a37ccdbd02f067c860df9062237ec4b`

Last read: `6492acfea6` (`report.md`). Both states were built and run:
the head (the "yes" state) and the tree at `34bc502d89` (the "no"
state). The base is `git merge-base origin/main b98d73433a` =
`7effffffc7`. No other review was read. The question put to Ev is not
weighed here.

## VERDICT: NOT-MERGEABLE-AS-IS

In both states. The passes fixed most of what the first read found:
the short straight leg, the frames at a small sweep, the lens under
"yes", the candidate past the corner. The pointwise fit introduced one
defect that refuses long runs, builds the wrong fillet and brings a
frame-dependent answer back (MAJOR 1). A smaller class still refuses
for a rival's margin (MAJOR 2). Changing one line in my copy (read the
clearance to half the crossings' distance, not all of it) cleared every
body of MAJOR 1 and turned nothing red in the profile suite, so the
remedy looks small; I say so because it bounds the finding, not as a
design.

Terms: ε the tolerance, K = 10, r the fillet radius, R a circular
leg's radius, ρ its offset radius, s the sine of the fillet's sweep,
P the fillet's centre (a crossing of the two offset curves), P′ the
offset curves' other crossing, "spread" = |P − P′|, P_A the centre of
the fillet tangent to a leg at its end ("landed"). "Exact" is 30- to
40-digit arithmetic on a body's own `f64` inputs
(`battery/anaD.py`, `battery/allc2.py`, which replicates the head's
per-candidate pass and reproduces its refused margins to four digits).

## Findings

### MAJOR 1. Fit's clearance is read all the way to the other crossing, where it falls back to zero (DEMONSTRATED, sure; both states)

`crates/profile/src/sugar.rs`, `arc_fillet_trims` (`let reach = spread.map_or(radius, |spread| spread.min(radius))`) and `Leg::fit` (`near`).

Under a quarter turn the margin is the landed centre's clearance from
the other leg's offset curve, for every run whose distance between
centres is within min(r, spread). That clearance is zero at P, rises,
and is zero again at P′. So a leg whose end lands near P′ reads a
margin near zero although the fillet's arc would move by nearly the
whole spread. Three consequences, each measured:

**(a) It refuses long, decided runs.** Battery M (`batM.py`, ε = 1e-9,
r = 1, both legs nested, sweeps 0.3, 1.0 and 1.4 rad, the varied leg's
end placed so P_A stands a clearance c short of P′): at c = 3ε all 18
bodies refuse `Escalated(fillet_leg_fit)` ("the run the fillet leaves
on a leg is too short to tell from none") with runs of 0.12 m to 3.0 m.
Main builds 16 of the 18.

```rust
// eps 1e-9. Run past the joint: 1.7468 m. main: Ok, 4 vertices. head and the no-state: Escalated, fillet_leg_fit.
Open.arc_fillet_arc(
    Center { c: Point2::new(-0.16053049700144253, -0.39470917115432524), winding: ArcSweep::Ccw,
             p: Point2::new(0.9220243527353614, -1.433013075274562) },
    1.0,
    Center { c: Point2::new(0.36816062840792607, -0.49215428926345856), winding: ArcSweep::Ccw,
             p: Point2::new(-0.28813930757188855, 0.6300178873800774) },
    tol(),
)
```

**(b) On a Zero reading it builds the other crossing's fillet.** Same
battery at c = 0.3ε: 8 of 18 return `Ok` with three vertices and the
fillet centred at P′, between 1.9 mm and 0.60 m from the asked centre.
All eight loops then fail validation `NonSimple` on my closing chord;
the door itself raised nothing. The other 10 escalate
`path_arc_landing`. (The body above with the incoming anchor at
`(0.9220243470457347, -1.433013081206672)`: centre 0.55 m off.)

**(c) At the coincidence the answer depends on the frame.** Line ×
outside arc, r = 1, sweep 0.1 rad, the arc leg ending 0.14 m past its
joint, which is the other crossing's joint to rounding; straight run
3.005 µm (battery S, group 2520, the same at all three ε): the frame
at the origin and three others build the asked fillet with its run;
the frames moved 0.39 m and 500 m build the other crossing's fillet,
0.34 m away, as a landing. Main builds the asked fillet in all six.
With a 0.3 µm straight run the same split is `Escalated(path_junction_turn)`
against a build.

```rust
// eps 1e-9, frame A (asked fillet, 4 vertices); add (0.39, 0.11) to every point for frame B (the other fillet, 3 vertices).
Open.at(Point2::new(1.2210621642072776, 0.189415574514985))
    .toward(-0.3894183423086505, 0.9210609940028851, tol())?
    .fillet_arc(1.0, Center { c: Point2::new(1.7918903552136336, 0.6150234156271451), winding: ArcSweep::Cw,
                              p: Point2::new(1.1231548128257094, 0.4081592709642074) }, tol())
```

**B1 is this defect, and the row was moved off it.** My body B1 as
authored (ε = 1e-6, `report.md`) still refuses on the head: margin
+5.949ε, which is its own incoming leg's clearance at a distance
between centres of 148ε against a spread of 155ε. The PR body says
B1's "incoming leg [was] lengthened 0.3 rad so its own runs stay
decided under the s factor". The s factor is 0.90 there; it is not the
reason.

**Bound on the finding.** With that one line reading
`(spread * 0.5).min(radius)`: all 108 in-window bodies of battery M
build the asked fillet, B1 as authored builds, group 2520 builds the
same fillet in six frames, and the profile suite shows no change (0 red
of 813 at 1e-9 and 1e-12). So nothing pins the upper half of the
domain either.

Size on the random battery (12,000 bodies per ε, built → refused on
head): 8 at 1e-6, 6 at 1e-9, 3 at 1e-12. Whether it is geometry someone
writes: likely in one case. If one corner of a line × circle pair
already carries a fillet of radius r as explicit geometry, the arc leg
ends exactly at the other crossing's joint, and filleting the second
corner with the same r is case (b) or (c). I did not author that
through the lattice's chained verbs.

### MAJOR 2. The pair's other corner still aborts a fillet whose own runs are decided (DEMONSTRATED, sure; both states)

`crates/profile/src/sugar.rs`, `arc_fillet_trims` (the `(Err(refusal), _) | (_, Err(refusal)) => return Err(refusal)` arm); `path::arc_fillet::resolve`.

Fix 1 dropped the centre whose reach is Negative. A corner-side
candidate at the pair's OTHER crossing is still read, and its fit in
band still aborts the resolve. Main read that candidate's fit in the
old currency, decided it, and built. Structured battery at 1e-6: 16
bodies (body 536: the asked fillet's margins are 0.5ε, a landing, and
747ε; the refusal's margin −8.087ε is the other corner's outgoing
leg). Random battery: 2 at 1e-6, 5 at 1e-9, 4 at 1e-12. Fix list 1,
item 2, asked for "anything else is 0, or it comes to me before the
push"; the PR body reports only the class-1 split.

```rust
// eps 1e-6. main: Ok. head: Escalated(fillet_leg_fit), margin -8.087e-6, the other corner's.
Open.arc_fillet_arc(
    Center { c: Point2::new(0.00027236817017991345, -0.00021168255026925953), winding: ArcSweep::Ccw,
             p: Point2::new(0.0012276139395498936, 0.00017355182008306846) },
    0.001,
    Center { c: Point2::new(-0.0009621152614996436, 0.0019580234166221844), winding: ArcSweep::Cw,
             p: Point2::new(-0.000621312119460013, 0.0004972519703048917) },
    tol(),
)
```

### MINOR 3. The half-turn refusal's largest radius does not build on bodies whose legs are not long enough for it (executed, sure; "yes" only)

`crates/profile/src/sugar.rs` `largest_fitting_radius`; `CornerReason::NearHalfTurn`'s sentence.

Battery S at 1e-12: 400 refusals in frame A, each followed at the
radius it names: 400 of 400 refuse `AnchorOutsideTrimmedExtent`. The
named radius is larger than the asked one (1.00674 for 1), so the
fillet's joints move outward past the anchors. 0.6 of it builds, 400
of 400. The rendered sentence names the larger radius and ends
"Recourse: reduce the radius". On the lens it reads "a radius-30 m
fillet … the largest radius that fits is 30 m": two numbers the grid
prints alike. The lane's row builds the largest radius on fixtures
with legs long enough.

### MINOR 4. Two of fix 1's rows are still not red (DEMONSTRATED, sure)

Planted on the head, whole profile suite, 1e-9 and 1e-12:
- `Leg::turned` on the unsigned sweep: 0 red (item 5 asked for a row).
- A Zero fit on the INCOMING side keeping the crossing's centre: 0 red (`a_zero_fit_lands_on_the_incoming_anchor_too` does not read the centre).
- The clearance read to half the crossings' distance: 0 red (MAJOR 1).

Red, as the body says or better: a centre past the corner still
deciding (41 rows), the straight leg ignoring its ray (1), the
quarter-turn pick inverted (8), one arm in the half-turn margin (2 at
1e-9, 8 at 1e-12).

### NOTE 5. A move between two decided answers (executed, sure)

Random battery, 1e-6, body 1097 (scene at (853, −515)): main builds the
asked corner's fillet with a run; the head builds the pair's OTHER
corner's fillet, a 0.01 rad sliver landed on the incoming anchor, and
it validates. That candidate overruns the anchor by 102ε along the leg
(main: an overrun); pointwise its arc would move 0.97ε, so it lands,
and the pick then prefers it. One body of 12,000. This is the
pointwise fit doing what it says; it is listed because the pick now
reaches it.

### NOTE 6. A Zero fit's emitted arc against the asked loop (executed, sure)

Sampled along every landed arc the head builds (33 points, distance to
the exact fillet circle and the two carriers): worst 0.83ε over 4,009
landings on the structured battery at three ε. On the random battery
the worst are 2.8ε, 2.4ε and 3.3ε, all at ρ within a few Kε of zero,
where the leg's circle and the fillet's differ by a few ε everywhere.
So "within ε of the asked one" holds except beside ρ's band.

### NOTE 7. What the hosted run ran (read)

Run 50383217526 on `b98d73433a`: `gate ok`, `test (kernel)`,
`test (app)`, `slow set`, `python suite`, `lint`, `mesh budget meter`
success. Skipped again: both demos jobs, `interval`, `tools`, `sym
instrument`, `corrupt input`, the viewer, STEP fixtures.

## What I was asked

### 1. The fix lists, item by item

Fix list 1:

| item | state | how checked |
|---|---|---|
| 1. MAJOR 1, a candidate that cannot be emitted | **fixed in part** | B2 builds (a landing). A centre past the corner no longer decides (mutant red on 41 rows). B1 as authored still refuses, through MAJOR 1 above; the other corner's candidate still aborts (MAJOR 2). |
| 2. the count, "anything else is 0" | **not fixed** | 8 + 2 of 1,252 at 1e-6, 6 + 5 of 1,208 at 1e-9, 3 + 4 of 711 fit refusals at 1e-12 are outside class 1 (random battery). |
| 3. MAJOR 3, the straight leg's direction | **fixed** | My six frames: one verdict on the head (main still three). The ray reaches `Leg::at_corner`; mutant red. |
| 4. the two windows in the README | fixed (read) | |
| 5. rows for the property | **fixed in part** | MINOR 4. The frame row, the ρ band row and the two-anchor row exist and pass. |
| 6. `CoincidesWithLegCarrier`'s recourse | fixed | The sentence names the carrier's radius; the row halves the radius to a build. |
| 7. stale prose | fixed | None of the five passages remains (grep). |
| 8. the measured claims | fixed (read) | `the_centre_stands_on_both_offset_circles_over_the_range`. |
| 9. the box-edge row's closure | fixed | The row carries the measured figures. |
| 10. the census red | fixed (read) | Annotated; still the one red locally. |
| 11. sweep's rows | see §3 | |
| 12. style items | taken in part (read) | reach and fit take the centre alone; `tangent_point` lost its dead branch. |
| 13, 14. rows filed | fixed | Both rows exist; the second-lever row is P1, `design: true`. |

Fix list 2:

| item | state | how checked |
|---|---|---|
| 1. centre, deletions, ρ once | fixed | as before |
| 2. pointwise fit | **fixed in part** | The formula and both readings are as specified and agree with exact arithmetic (§2). The domain is MAJOR 1. |
| 2. Zero emits the fillet tangent at the anchor | fixed, outgoing side pinned; incoming side unpinned | MINOR 4, NOTE 6 |
| 3. nothing reads a joint's place on the small-sweep side | fixed for fit and reach (executed); the pick still ranks on `R·θ` (filed) | §2 |
| 4. the half-turn refusal, one commit | fixed | Class boundary exact (§2); the lens refuses typed in all six frames; in the no-state the lens is frame-dependent as on my first read. |
| rows to pin | present | |
| README, DL5.2, tracker row | present (read) | |

Your four in particular: MAJOR 1 fixed in part; MAJOR 3 fixed; the
six-frame rows at small sweep give one verdict in every frame; the
lens refuses `NearHalfTurn` in all six frames at 1e-12 (324 of 324)
under "yes".

### 2. The pointwise fit and the half-turn decision as built

- **The window formula is right.** `K·ε·R/(ρ·s)` under a quarter turn, `K·ε·R/ρ` beyond. Battery S (sweeps 3e-5 to π − 0.1, six leg families, runs at 30, 3, 0.4, 0.03 and 0 windows, six frames): 5,518 of 5,638 fit verdicts at 1e-9 agree with the exact margin, and 3,981 of 3,995 at 1e-12. The disagreements at 1e-9 and 1e-12 are group 2520's family (MAJOR 1c) and sweeps within 0.01 rad of a half turn outside the class, where head and main give the same answer and my oracle another; I did not chase those.
- **The clearance's domain is not sound.** MAJOR 1.
- **The half-turn margin cannot refuse at a small sweep.** At 1e-12 the refusal starts between sweeps π − 0.45 and π − 0.38 (stated: π − 0.397), on 480 of 720 bodies per sweep (the rest refuse at another door), and never below; at 1e-9 and 1e-6 none of my sweeps (the nearest is π − 0.001) is in the class and none refuses.
- **The largest-fit radius does not build when followed on my bodies.** MINOR 3.
- **A Zero fit's arc is within ε of the asked one** except beside ρ's band. NOTE 6.
- **On the small-sweep side nothing in fit or reach reads a joint's place** (read: `Leg::fit`, `landed`, `clearance`, `reach` take the centre and the leg's end). The pick is filed.

### 3. The downstream reds at 1e-12

I ran the rows the PR body names on MAIN's tree (`7effffffc7`) at
`CAD_TOLERANCE_EPS=1e-12` (`sweep` and `editor-core`, by name; 16
tests matched). Nine of them fail on main:

- `editor-core`: `sym_9_the_brackets_leaf_needs_no_rung`, `a_fillet_over_a_box_on_its_radius_passes_the_mint_at_the_pair`;
- `sweep`: `a_lens_cell_wide_past_its_ball_is_embedded_in_every_pose_at_interval`, `a_ring_on_a_cone_face::the_rings_volume_brackets_its_closed_form_at_the_certified_scalar` and `…_through_point_maps`, `an_l_plates_filleted_run_is_embedded_in_every_pose`, `the_lilys_tori_exhaust_the_doors_cell_budget`, `a_brick_through_a_steep_elliptic_end_is_embedded_in_every_pose`, `every_edge_of_a_rounded_pocket_filleted_is_embedded_in_every_pose`.

`germ_interior_oval::the_corner_bar_builds_its_lenses` was still
running on main after 720 s when I stopped it, so its kill at a time
limit is main's too. `cell_region_bodies::a_cell_off_a_face…` had not
reported on main when I stopped; unverified. The one failure I read
(`a_lens_cell…at_interval`) is a boolean `CrossingInsertion` refusal at
`Interval`, as the lane says.

So every one of the named reds that finished is red on main. I did not
re-run the rows on the head (I take the lane's list for that side), I
did not run `step-export` or `pncad-py`, and the brief's count is 16
where the body names ten and six time-outs; the six are not named, so
I could not match them. No MAJOR here on what I ran.

### 4. What the passes introduced

- MAJOR 1 and the residue in MAJOR 2.
- Nothing at `f64` holds a rounding bound that I found: the diff's production lines add no `EPSILON`, ulp count or pad. The half-turn margin reads `Tolerance::rounding_reach` and the session box through their doors, with one `from_computed` marked `owed(...)` as `least_turn`'s is. All 79 gate scripts pass on the head; `work.py lint` passes.
- Nothing main deleted came back that I found (read of the diff less the merges, `sugar.rs`, `path/arc_fillet.rs`, `gate.rs`, `fillet_recourse.rs`).

### 5. The battery, base against head, both states

The "no" tree and the head give the same counts on every battery
except at 1e-12, where the head adds `NearHalfTurn`. Built on main,
then on the head:

| battery | ε | → fit refusal, class 1 | → fit refusal, leg ends near the other crossing | → fit refusal, the other corner's margin | → `NearHalfTurn` ("yes") | → another door | landed (fewer vertices) |
|---|---|---|---|---|---|---|---|
| random, 12,000 | 1e-6 | 1,242 | 8 | 2 | 0 | 3 | 824 |
| random | 1e-9 | 1,197 | 6 | 5 | 0 | 2 | 1,032 |
| random | 1e-12 | 704 | 3 | 4 | 164 | 12 | 684 |
| structured, 8,308 / 8,794 / 8,872 | 1e-6 | 840 | 0 | 16 | 0 | 0 | 66 |
| structured | 1e-9 | 843 | 0 | 0 | 0 | 0 | 54 |
| structured | 1e-12 | 653 | 0 | 0 | 0 | 1 | 56 |

"Another door" is `path_junction_turn`, `path_arc_landing`,
`path_fillet_joint_turn` or `JunctionTurnWithinTolerance` on short
pieces. Every one of the 164 `NearHalfTurn` bodies is inside
2·asin(box/reach) by exact arithmetic. Moves between two decided
answers: NOTE 5 (one body), and battery M's eight wrong-crossing
builds.

Six frames (my first read's battery, 6,090 / 6,576 / 6,654 designs):
door verdicts differ between frames on 259 designs at 1e-6 (all in
ρ's band), 0 at 1e-9 and 8 at 1e-12 (runs of half an ε at the box
edge). Main: 273, 299 and 669. Battery S adds the 8 designs of group
2520's family at every ε, where main has none at 1e-6 and 1e-9.

Outside class 2 of PR 9013's body, is anything geometry someone is
likely to write? Class 1 as widened: no (a 6° fillet's window is 0.1 µm
at 1e-9). The other crossing: likely in the second-fillet case named
under MAJOR 1. The other corner's margin: no.

### 6. Style

Questions exercised: Q1, Q2, Q3 (by mutants), Q4, Q6, Q7. Q8: `sugar.rs`
lines 604 to 1,780 read whole on the head.

1. `sugar.rs` `Leg::fit`: eight arguments, two of them a packed pair `[span, turning]` and one named `reach` that is not the reach `Leg::reach` returns nor the `reach` the half-turn block reads four lines above its call. Three meanings of one word in one function body. (sure)
2. `sugar.rs` `Leg::fit`: three nested `select_le_zero` picks. Two are called "a choice and not a decision" because the readings agree to first order at a quarter turn. The third, `|between| ≤ reach`, switches between readings that do NOT agree at the switch, and the doc does not say so. This is where MAJOR 1 lives. (sure)
3. `sugar.rs` `arc_fillet_trims`: for a decided tangency `span` is set to `-radius.powi(2)` to force the distance reading: a sentinel value standing in for an enum. (likely)
4. `sugar.rs` `arc_fillet_trims`: the half-turn block returns from inside the candidate loop on the first corner-side candidate that is near a half turn, before the other candidate is read. With two corner-side candidates the refusal depends on enumeration order. No body. (unsure)
5. `sugar.rs` `largest_fitting_radius`: a third closed form for "the largest tangent circle" beside `enclosing_refusal`'s `(R₁ + R₂ − d)/2` and `radius_at_anchor`. The first two are the same quantity where σ·τ is +1 on both legs. (likely)
6. `sugar.rs` `exact_run` beside `exact_fit_reach`: the per-leg window uses `R/max(R, ρ)` and leaves out the 1/s that the margin's own doc gives under a quarter turn. It errs toward the anchor, so a recourse still lands; the doc says "at most ρ/R per unit of run", which is the reason, and is easy to miss. (unsure)
7. `fillet_centre.rs`: B1's row asserts a body that was changed to pass, with the reason given in the PR body only. A row lifted from a review should keep the review's body or say at the row why it could not. (sure)
8. `sugar.rs` module header and `arc_fillet_trims`' comments: "Both read the centre … never the joint's place" still stands above a pass that now also reads the legs' ends and the other crossing. The header did not grow the fit's new inputs. (likely)
9. Class, not instance: MAJOR 2 is the same shape as the first read's MAJOR 1 (a gate read on something that will not be emitted aborts). The fix took the instance named. I would look at every `return Err` inside the candidate loop, the half-turn one included (item 4). (likely)

## Rubric

- **Idiom and structure: 3.** The pointwise reading is the right idea and is small; `Leg::fit`'s signature and its nested picks are hard to read, and the one unsound line sits in them.
- **Test quality: 3.** Far better than the first head: frames, ρ's band, both anchors, the half-turn factor are pinned. The domain's upper half, the incoming landing's centre and `turned` are not.
- **Doc and comment honesty: 3.** The window is stated correctly. B1's explanation, the "choice and not a decision" claim for the third pick, and "the largest radius … builds" say more than holds.

## Executed and read

Executed, three trees (head, `34bc502d89`, `7effffffc7`) through the
public door at ε 1e-6, 1e-9, 1e-12: the first read's structured,
random, six-frame and lens batteries; battery M (132 bodies, the other
crossing); battery S (9,360 bodies per ε: 13 sweeps × 6 families × 5
runs × 2 sides × 2 scales × 6 frames); the half-turn recourse followed
on 400 refusals; emitted arcs sampled on every landed fillet; seven
mutants × two ε × the profile suite (`battery/mutants2.py`, log
`battery/mutants2.log`); the half-spread variant against M, B1 and
group 2520; all gate scripts; the hosted run's jobs. Downstream rows:
§3.

Read only: the README, DL5.2 and the tracker rows; the `Interval`
reading of fit; `path.rs` outside the fillet doors.
