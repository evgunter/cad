# Review of PR 9018 (`oneround/pole-meter`): a pole against a sphere arc is read on its distance to the arc's circle

Frozen head `6f3b88f05b862b6c20db719a6cb36ffcbb56e66b`, merge base `dc0b979aa84c`.
The checkout was at the frozen head; nothing later was read.
No other review of this PR was fetched, read or glimpsed.

## Verdict

**NOT-MERGEABLE-AS-IS.**

The meter is right. On 24,490 bodies of my own design, read against an oracle that is not the code, the head gives no wrong side, and the base gives 3,543. That part of the PR does what it says.

One thing blocks it. The new typed refusal `props_sphere_pole_arc_leads` is reached at ε = 1e-6, 1e-9 and 1e-12 on a unit sphere, on a face that holds neither pole and that the base reads and measures correctly (MAJOR 1). The PR body and the doc comment both say this needs "a band comparable to the sphere's radius", from a bound (0.854) that is measured wrong: the least ratio is 1/√2, the designers' figure. The refusal is also unpinned: deleting it leaves every row green and reads those bodies right.

## Findings

### MAJOR

**MAJOR 1. `crates/geom-brep/src/props/curved.rs`, `pole_side` / `pole_turning` (`props_sphere_pole_arc_leads`, lines 5195–5199, 5281–5290): a valid face the base decides is refused on the head.** DEMONSTRATED. Confidence: sure.

- **The body.** A unit sphere. The loop holds an arc of a small circle of radius `9u` (`u = 1.2ε`) about a point `u` from the north pole, all of it but 77° either side of the pole's foot. The pole is `8u = 9.6ε` inside that circle (in band) and `8.83u = 10.6ε` from the arc's ends, so further than the band from the loop itself. The loop closes past the south pole, so the face holds neither pole and encodes its side.
- **Head:** `boundary_material_sign` and `curved_face` under both bits return `Err(SphereLoop { what: "props_sphere_pole_arc_leads" })`.
- **Base:** `Ok(Encoded(Positive))`, the face measured at 5.856 under its bit, the other bit `SenseContradicted`. The oracle agrees with the base.
- **Why the arms do not exclude it.** The arms guarantee `d < m` (d the distance to the circle, m the foot's chord to the arc's nearer end). An arc sweeps half a turn at `d/m` as low as 1/√2 where the pole is inside a small circle: 0.7071 measured at 40 digits, at the circle's centre. So every `d/m` in (0.707, 1) is open to the unread arm.
- **Size of the class.** A pole inside an arc's circle of radius ρ, at depth `d` in band, with `Kε < m ≤ d / √(1 − d/ρ + d²/2ρ²)`. For ρ of 9 to 20 ε the window is several ε wide in both `d` and `m`. For ρ = 100 ε it is about 0.5 ε wide, and it closes as `Kε/2ρ`. So it is a thin class: a one-loop sphere face with an arc of radius within a few tens of ε that wraps a chart pole. In my battery it is 50 of 24,490 bodies, all from the two families built to reach it.
- **What the user sees.** `topo::validate` renders `SphereLoop` as "a sphere face's boundary does not bound a region of its sphere", classed a defect of stored data (`crates/topo/src/validate.rs:4233`). The cause is a pole in band of an arc's circle. That names no lever, against `[tolerance.recourse]`. The base's reading of the same pole was an escalation. That a `SphereLoop` refusal ends the body at the finish as `VolumeUncomputable` I saw executed for `props_sphere_loop_cusp`, and read for this name.
- **The refusal is not needed on any body I built.** With the lead check deleted (mutant M8b) the suite stays green at all three ε, the battery's outputs are identical on 10,810 of 10,834 bodies, and the 24 that differ are exactly these refusals, each read right by the oracle. The chord reading `2·atan2(cross, lead)` is continuous through half a turn and wrong only where `cross` is near zero, which the arms' `d < m` rules out.

Command and output (the row is `zz_a_pole_inside_a_small_arcs_circle_and_in_its_band_reads_its_side`, below and in `review/PR-9018/battery/zz_review_battery.rs`):

```
head, CAD_TOLERANCE_EPS = 1e-6, 1e-9, 1e-12, each:
REVIEW-ROW (Err(SphereLoop { what: "props_sphere_pole_arc_leads" }), Err(SphereLoop { .. }), Err(SphereLoop { .. }))
     Summary 1 test run: 0 passed, 1 failed
base, the same three rows:
REVIEW-ROW (Ok(Encoded(Positive)), Ok(5.856053453158544), Err(SenseContradicted))
     Summary 1 test run: 1 passed
```

### MINOR

**MINOR 1. `curved.rs`, `pole_side` doc (lines 5147–5160), and the PR body's "half-turn bound": the bound is measured wrong and the conclusion drawn from it is false.** Confidence: sure.
The doc says "none sweeps half a turn with `d < 0.85·m`" and "a refusal here needs a band comparable to the sphere's radius". At 40 digits the boundary ratio is 0.7071 for a pole at a small circle's centre (β = 1e-6), 0.7178 at β = 0.3, 0.84 at β = 1. The PR body's "On the designers' 1/√2. Their figure was in tan-half-angle. In the metres the code decides, the least ratio … is 0.854" is the same error: 1/√2 is the figure in the code's metres. The number sits in a doc comment with nothing that re-takes it (style Q6).

**MINOR 2. `curved.rs`, `pole_turning`'s lead check and `arc_point_margin`'s foot: two of the change's own decisions have no row.** Confidence: sure.
- No row goes red with the half-turn refusal removed (M8b), or with its sign read accepting Zero (M8a). The refusal path is never taken by the suite.
- No row goes red with the span test asked of the pole and not its foot (M7a: the base's `/ρ²`; M7b: the foot normalized by the pole's own distance). The PR body calls this "near-equivalent". It is not: my battery tells M7a apart on 14 bodies per ε row, and on 2 of them the mutant reads a wrong side (`bulb-1.2-100--1`: head `Unencoded`, right; mutant `Encoded(Negative)`, the wrong bit refused).

**MINOR 3. `crates/geom-brep/tests/props_sphere_pole_arc.rs`, rows 4 and 5: the `span_membership` sign is pinned at ε = 1e-12 only.** Confidence: sure.
With the old sign (M4) the whole fast suite is green at 1e-9 and at 1e-6. Two rows go red at 1e-12. The gate ran geom-brep at 1e-12 on this PR because the diff touches the crate. A later PR that touches `span_membership` through another crate's closure would not run it. The file's header says the rows "hold on every eps row", which is true of their passing and not of what they pin.

**MINOR 4. `crates/geom-brep/README.md:2092–2095`: the design page still states the residual this PR removes.** SILENT. Confidence: sure.
"a pole within the ambiguity band of a great or near-great carrier's plane has its antipode there too, so a face whose loop passes that close to a pole is measured under its bit alone." On the head the antipode reads where it is clear of the arc, which is what the re-stated row asserts. `MaterialSign::Unencoded`'s doc was updated; this page was not, and the PR body does not mention it.

**MINOR 5. `curved.rs`, `sphere_meridian_pole_margins` doc (lines 5584–5592): the argument for an over-long span is about a formula that is gone.** Confidence: sure.
"The membership test below is `⟨P, M⟩ − cos(dt/2)` … On such a span `cos(dt/2)` is within `(zero/2R)²/2` of `−1`". The test below is now a chord test. The conclusion still holds (for `dt > τ` the gap's half-chord is negative and every direction reads in span), but the stated reason is not the code's. `tests/cert1_sphere_polar.rs:154` and `tests/mesh12_saturated_span.rs:453` ("the unclamped edge `cos(dt/2)` the helper uses") say the same of a helper that no longer does.

### NOTE

**NOTE 1. `curved.rs`, `plane_side` / `sphere_pole_left` (P9, "the height and the distance to the circle share" a sign).** Confidence: likely.
True for a circle exactly on the sphere. On stored data it is not: the plane's zero set stands `δh / sin β` from the circle, δh the stored centre's rounding. Read at 60 digits on the stored numbers, the height's sign and the distance's differ up to 3.9e-10 m from the circle on a unit sphere at the origin (β = 1e-7), 1e-8 m on a unit sphere centred about 900 m out, 9.9e-7 m at R = 1 km. I did not check whether `plane_side`'s own rounding charge covers this; it is the stacked part's site.

**NOTE 2. `curved.rs:5092`, "read on the branch about a quarter turn".** Confidence: sure.
`Azimuth::about(Quarter(0))`, the plain `atan2` window, survives the whole suite at all three ε (M6b). Both sines are norms or radii, so both angles are in `[0, π]` on either branch. What the quarter-turn branch does do is make each angle's error absolute (`π/2` is added to an `atan2` near `−π/2`) where the plain read's is relative. It costs nothing at the band (below), but the comment credits the branch with something it does not provide.

**NOTE 3. `curved.rs`, `arc_point_margin`: the foot is `0/0` for a pole on the circle's axis.** Confidence: sure.
Reached by a circle of radius 2 to 9 ε about the pole (24 bodies of my tiny-circle family). The NaN margin fails its classification, the `_ => Err(banded)` arm returns the circle's escalation, and the pole is left unread, which is the right answer. Nothing states that this is how the case is handled.

**NOTE 4. The meter's rounding (P1).** Confidence: sure.
Emulated in f64 against 60 digits on the stored numbers, 240,000 poses: the worst error is 5.9 ulp of R. That is 6.5e-16 m at R = 1 and 6.1e-13 m at R = 1 km, a third of the admission floor (1.8e-12 m) and three times ε_min. So a distance at the band's edge at R = 1 km and ε near ε_min can read a class over, inside the headroom the admission rule leaves for exactly this. Geodesic against Euclidean differs by `d³/24R²`, nothing at the band.

**NOTE 5. The Zero arm's `None` and a default of `+1` are equivalent in behaviour (P7).** Confidence: sure.
For `lead > 0` the `Some(c)` formula equals `2·atan2(cross, lead)` for either `c` (the doc of `pole_turning` says so and I re-derived it), and the Zero arm has `d ≤ ε < Kε < m`, far from half a turn. Only the unit row on the arm's contract tells M1 apart, as the body says. The arm is belt and braces; what fixed the base was the meter, which stopped poles many bands off the circle from reading Zero.

**NOTE 6. Whole solids (P4, P5).** Confidence: sure for what ran.
I did not run rows 1 to 3 through `topo::validate`: no fixture builds a body from a hand-made sphere loop, and I did not write one. Tier 3's part in P5 stands as read only. What ran: a hemisphere (plain, and with a wrap tip) cut by a plane passing 0, ±0.5, ±3, ±7, ±14, ±60 and ±1e4 ε from its pole, at three tilts, intersect and subtract, at ε 1e-6, 1e-9 and 1e-12: 468 Booleans per side. Head and base give the same disposition on every one; 78 to 82 per ε row build, pass tier 3 and hold the cap's closed-form volume within pad plus 1.8e-15. The in-band offsets are refused upstream by the Boolean's own vertex coincidences, before props reads the loop.

**NOTE 7. No wrong encoded side on the base either (P5).** Confidence: likely.
Across the battery the base reads `Encoded(x)` where the oracle says `Encoded(opposite)` on no body. Its 3,543 wrong answers are `Unencoded` where a side is encoded (the inside-out bit measured) or `Encoded` where the poles lie on opposite sides. That agrees with the row's P1 banding.

## Per claim

- **P1** (the meter is right and well conditioned): stands (executed). 0 wrong sides on 24,490 bodies; rounding ≤ 5.9 ulp(R); pole on the axis and at its antipode read exactly. See NOTE 2 and NOTE 4.
- **P2** (no default circulation; the unread arm is sound): the soundness stands (executed): no wrong side. "A body decided on the base is now refused `props_sphere_pole_arc_leads`": **falsified** (MAJOR 1). The limit argument is right near a flat circle and wrong for a pole inside a small one (MINOR 1). At an arc's end the escalation is right (executed: the corner family, 1,352 bodies per row).
- **P3** (the span test): stands (executed). New sign wrong only within 4.8e-16 rad of a span end on 400,000 unit directions; the old sign up to 1.3e-8 rad. The meridian reader's verdicts change only where the old sign was inside its own rounding. The undefined foot is reached and ends as an escalation (NOTE 3).
- **P4** (what moved): the direction counts are **falsified** on "decided → refused: 0" and "newly refuses: no body" (50 bodies, one class). "Every changed side is right on head": stands (executed, 4,026 changed answers).
- **P5** (the wrong answer's reach on base): the props-level statements stand (executed on my bodies); tier 3's part stands (read only); no live wrong encoded side found (NOTE 7).
- **P6** (rows): each of the five can go red (M2, M4, M5); rows 4 and 5 are 1e-12-only pins of the span sign (MINOR 3); none stands down silently. The re-stated row's `Encoded(Positive)` agrees with the oracle on its sibling bodies (a hemisphere's rim split in arcs, a pole and its antipode both near the circle); I did not put that fixture itself through the oracle. What the old row pinned and nothing pins now: that a loop with both poles in band reads `Unencoded` and measures under either bit. The `pole_climb_rows` fixture change is right: the old arc is 7.7e-5 from the pole, definite on the head.
- **P7** (mutants): the body's four reproduce exactly. Mine below. Two of the PR's own decisions survive (MINOR 2).
- **P8** (the typed refusal): reachable on a valid body at every ε row (MAJOR 1); the user is told of a defect, with no lever. The stringly `what` is the crate's idiom (`require_on_loop`, `require_cusp_free`).
- **P9** (what is left): "no charge, pad, ulp count or `EPSILON` multiple added; nothing added to `geom_core::running`": stands (read: the diff). "Share it": true on exact circles, not on stored ones (NOTE 1).
- **P10** (sweep and docs): the audit row is right. The sweep missed a production sibling (style S1) and two stale sentences (MINOR 4, MINOR 5). `MaterialSign::Unencoded`'s doc is true as it now reads.
- **P11** (the run): gate ok. `test (kernel)` ran the default-ε fast set over the closure's scope (2,976 tests), then `package(geom-brep)` at ε 1e-6 and 1e-12 (2,859 each); the new file's five rows ran and passed at all three. Doc-tests ran. The slow job ran only `pair_section::spline_implicit::curved`. `closure tests` ran the dependents at default ε. Not run by the gate: topo and sweep at 1e-6 and 1e-12, and their slow set. Run locally on the head: 430 sweep and topo rows naming the pole predicates, fast set, at 1e-12 and at 1e-6, all green; their slow-set rows on poles, wrap tips, chart singularities, domes and lunes (32) at 1e-12 and at 1e-6, all green.

## Spec deviations

- The unit's row: "Any other body that newly refuses goes to the orchestrator before the PR branch is pushed." The class of MAJOR 1 was not found, so not sent. SILENT (the body says none exists).
- The unit's row: "the unit proves or measures it before leaning on it" (the 1/√2 bound). Measured, wrongly, and the designers' figure set aside. Reported in the PR body, as a correction that is itself the error.
- The geom-brep README's sentence on the antipode (MINOR 4): SILENT.

## Style

Questions exercised: Q1 (prose and constants greps over `crates/*/src`, and a sweep shaped differently from the body's), Q2, Q3 (by mutant), Q4 (who cites the old sign and the old residual), Q5, Q6, Q7, Q8. For Q8 I read `curved.rs` lines 4100–5720 and 7218–8010 end to end and the rest by outline only; I did not read the cylinder, cone and torus halves.

- **S1. `crates/topo/src/solid_contain.rs:1589–1597` (`bool_sphere_trim_pole_interior`).** The PR's pattern 2 ("a span sign read as a cosine against the half-span's") has a production sibling: `pole.dot(m_hat) − c_h`, levered by R and decided at the band, on a meridian edge whose turn is `Short`. Here the cosine difference is the margin itself, so its metre is `sin(w/2)` per radian and vanishes as the span nears a whole turn. The body's sweep keyed on the variable name `cd2` and says other crates were not read. The audit already carries it as FLAG F26. This is a class with a second member the fix did not sweep. Confidence: sure it is the same form; likely it misreads.
- **S2. `curved.rs:5083–5119`, `pole_against_arc`'s return `(Option<T>, bool)`.** A circulation that is ±1 carried as a scalar, beside a flag, with one of the four states (`Some`, `true`) unreachable and `None` meaning two things (Zero, in band and clear). Three outcomes want an enum. Confidence: likely.
- **S3. `curved.rs:5114–5117`, `Err(banded) => match on_arc() { Ok(false) => …, _ => Err(banded) }`.** The wildcard folds "on the arc", "in band of the arc's end" and "the foot is undefined (NaN)" into the circle's escalation, so the reported predicate is `props_sphere_pole_circle` whichever of the three it was. Confidence: sure.
- **S4. `curved.rs:5147–5160`.** A fourteen-line proof sketch and a dated measurement inside a bullet of `pole_side`'s doc, longer than the code it defends, and wrong (MINOR 1). Q2 and Q6. Confidence: sure.
- **S5. `props_sphere_pole_arc.rs`, `a_pole_in_band_of_a_notched_keyhole_reads_its_side_off_the_arc`.** Its insets are ±0.5 ε, which is the Zero class, and its own doc says "its distance to the circle is Zero". The name says in band. The in-band-and-clear arm is held by one row in another file and the unit row. Confidence: sure.
- **S6. `tests/mesh12_saturated_span.rs`, `pole_margins_both_ways`.** A replica of the old formula compared with a clamped variant of itself. It never calls the production helper, so after this PR it pins a formula that exists nowhere in `src`, while `sphere_meridian_pole_margins`'s doc still cites the file as its pin. Confidence: likely (I read the helper, not the whole file).
- **S7. `curved.rs:5281–5290`.** `props_sphere_pole_arc_leads` is now both a sign decision's name and a refusal's `what`. The decision is an f64 sign read "against `Band::enclosure_sign()`", which at f64 is the sign of a rounded number. It is harmless here (the sweep is continuous through half a turn) but nothing says so, and the predicate has no row in `docs/predicate-dimension-audit.md` on base or head. Confidence: sure.
- **S8. `curved.rs:5324`, `plane_side` and `pole_plane_rows`.** The names keep "plane" while the PR's point is that the plane is the wrong carrier of the question. The stacked part owns it; said so the rename is not lost. Confidence: unsure whether it matters.
- **S9. `curved.rs`, `circulation` returns `T` through `NonzeroSign::unit()`.** The sign is turned into a scalar at its source and multiplied back in `pole_turning`; it could stay a sign until the one product. Taste. Confidence: unsure.
- **S10. `props_sphere_pole_side.rs:443`.** "from a pole off the rim's plane (`props_sphere_pole_circle`)": the predicate was renamed, the sentence was not. Confidence: sure.
- **S11. The PR body's census.** Its families are all one construction (a notched small circle). It found no refusal because no family puts the pole inside a circle a few bands across. The body states the blind spot of its code sweep and not of its body census. Confidence: sure.

## Rubric

- **Idiom and structure: 3.** The meter is three lines and goes through the crate's own doors; the return type and the wildcard arm are loose (S2, S3).
- **Test quality: 2.** The meter is well pinned (M2, M5, M6a, M6c each turn 3 to 12 rows red). The refusal, the lead check and the foot have no row, and the span sign has one ε row (MINOR 2, MINOR 3).
- **Doc and comment honesty: 2.** The headline bound is wrong in the code and in the PR body, and three sentences still describe the code before this change (MINOR 1, 4, 5).

## What I executed, and what I only read

Executed:

- **Battery.** 24,490 bodies through `boundary_material_sign` and `curved_face` under both bits, on the head and on the merge base, each in its own worktree and target directory. Five families of my own: a three-sided face with a corner near the pole (great and small arcs, 169 pole positions); a cap's rim split in two arcs, one longer than half a turn (four radii to a hemisphere); a lune whose vertices stand near both poles at once; a bulb about the pole (two variants, one a valid face); tiny circles about the pole. Spheres of 10 mm, 1 m and 1 km, at the origin and off it, at ε 1e-6, 1e-9 and 1e-12. One further family (`corner-rL`) crossed itself and is excluded.
- **Oracle.** Not the turning sum. The loop is projected stereographically from a generic point off it; a pole's side is the winding of the image about the pole's image together with the image's orientation, by adaptive sampling at 40 digits. Distances are exact point-to-arc distances. A pole under 0.9 ε is on the loop, from 0.9 to 11 ε may read either way, past 11 ε must read its side.

| battery (R, centre, ε) | bodies | base right | base wrong | base refused | head right | head wrong | head refused | decided → refused | refused → decided | answer changed |
|---|---|---|---|---|---|---|---|---|---|---|
| 1, origin, 1e-6 | 3318 | 2782 | 488 | 48 | 3264 | 0 | 54 | 6 | 0 | 546 |
| 1, origin, 1e-9 | 3614 | 2878 | 534 | 202 | 3404 | 0 | 210 | 8 | 0 | 606 |
| 1, origin, 1e-12 | 3614 | 2878 | 534 | 202 | 3404 | 0 | 210 | 8 | 0 | 606 |
| 0.01, origin, 1e-6 | 3438 | 2812 | 424 | 202 | 3228 | 0 | 210 | 8 | 0 | 516 |
| 0.01, (0.3, 0.2, −0.1), 1e-9 | 3362 | 2816 | 498 | 48 | 3308 | 0 | 54 | 6 | 0 | 556 |
| 1000, (300, −700, 450), 1e-9 | 3614 | 2878 | 534 | 202 | 3404 | 0 | 210 | 8 | 0 | 606 |
| 1000, origin, 1e-12 | 3362 | 2814 | 500 | 48 | 3308 | 0 | 54 | 6 | 0 | 558 |
| tiny circles, 1, 1e-9 | 168 | 95 | 31 | 42 | 126 | 0 | 42 | 0 | 0 | 32 |
| **total** | **24490** | **19953** | **3543** | **994** | **23446** | **0** | **1044** | **50** | **0** | **4026** |

  Every decided → refused is `props_sphere_pole_arc_leads`. The refusals common to both sides are span premises on arcs a few ε long.

- **Mutants.** 16, each over the geom-brep fast set at ε 1e-9 (2,859 rows) and the pole, sphere, meridian and span rows at 1e-12 and 1e-6 (453).

| mutant | red rows (1e-9 / 1e-12 / 1e-6) |
|---|---|
| M1 the Zero arm defaulting to `+1` | 1 / 1 / 1 (the unit row) |
| M2 the height over the plane | 5 / 5 / 5 |
| M3 an in-band distance always escalating | 2 / 2 / 2 |
| M4 `span_membership`'s old sign | **0** / 2 / **0** |
| M5 the two angles swapped | 10 / 10 / 10 |
| M6a the angle about `Quarter(2)` | 3 / 2 / 2 |
| M6b the angle about `Quarter(0)` | **0 / 0 / 0** (equivalent, NOTE 2) |
| M6c the angle about `Quarter(3)` | 12 / 9 / 9 |
| M7a the span test of the pole, not its foot | **0 / 0 / 0** |
| M7b the foot normalized by the pole's distance | **0 / 0 / 0** |
| M8a the lead read accepting Zero | **0 / 0 / 0** |
| M8b no lead check, so no refusal | **0 / 0 / 0** |
| M8c the lead's sign flipped | 27 / 21 / 21 |
| M9 `plane_side` returning the opposite sign | 14 / 13 / 13 |
| M10 `circulation` flipped | 22 / 22 / 22 |
| M11 in band and clear reads `+1` | 1 / 1 / 1 (the unit row) |

  M8b and M7a were then run through the battery (10,834 bodies each): M8b differs from the head on the 24 refusals only, all read right; M7a differs on 42, 6 of them wrong.
- **Measurements.** The half-turn boundary `d/m` over 8 cap radii and 15 pole positions at 40 digits (least 0.7071). The meter in f64 against 60 digits, 240,000 poses. The height's sign against the distance's on stored data, 240,000 poses. The old and new span signs against exact membership, 800,000 directions.
- **Whole solids.** 468 Booleans per side through the finish (NOTE 6).
- **The suite.** The geom-brep fast set on the head at default ε (2,860 green); the PR's rows at all three ε; the sweep and topo rows of P11.
- **The hosted run.** Read step by step from the check-runs and the job logs.

Read only: tier 3's check-6 and chart-singularity arms; `sphere_pole_left`; the cylinder, cone and torus halves of `curved.rs` (outline); `oneround/sphere-cusp` not at all.

Where things are: `review/PR-9018/battery/` on this branch holds the generator and oracle (`gen.py`), the comparison (`cmp.py`), the two Rust drivers, the mutant runner (`mut.py`, `batt.py`), the three measurement scripts and the mutants' raw results.

## A row the fix pass can lift

It belongs in `crates/geom-brep/tests/props_sphere_pole_arc.rs` (it uses that file's imports, and `great` can replace the file's `great_arc` with its `long` flag). Red on the head, green on the base, at all three ε.

```rust
fn on_unit(axis: Vec3<f64>, beta: f64, u_ref: Vec3<f64>) -> (Curve3<f64>, impl Fn(f64) -> Point3<f64>) {
    let centre = p3(axis.x * beta.cos(), axis.y * beta.cos(), axis.z * beta.cos());
    let v = axis.cross(u_ref);
    let rho = beta.sin();
    (
        Curve3::circle(centre, axis, geom_core::Size::fixture(rho), u_ref),
        move |t: f64| centre + (u_ref * t.cos() + v * t.sin()) * rho,
    )
}

fn angle(a: Vec3<f64>, b: Vec3<f64>) -> f64 {
    a.cross(b).norm().atan2(a.dot(b))
}

/// The great-circle arc from `from` to `to`, the shorter way, or the longer.
fn great(from: Point3<f64>, to: Point3<f64>, long: bool, a: u32, b: u32) -> LoopEdge<f64> {
    let o = p3(0.0, 0.0, 0.0);
    let (f, t): (Vec3<f64>, Vec3<f64>) = (from - o, to - o);
    let axis = f.cross(t).normalize();
    let c = Curve3::circle(o, axis, geom_core::Size::fixture(1.0), f);
    if long {
        edge(c, 0.0, angle(f, t) - core::f64::consts::TAU, a, b)
    } else {
        edge(c, 0.0, angle(f, t), a, b)
    }
}

/// A bulb about the north pole of the unit sphere, in units of `u` radians: an arc of the
/// circle of angular radius `9u` about the point `u` off the pole toward `−x`, all of it but
/// `77°` either side of `+x`; from its ends, arcs of a circle about the point `2u` toward `+x`
/// out to `±35°`; from there two meridians to colatitude 1, joined the long way round, past
/// the south pole. The pole is `8u` inside the first circle and `8.83u` from the first arc's
/// ends, and the face is the side of the loop that holds neither pole.
fn bulb(u: f64) -> Vec<LoopEdge<f64>> {
    let o = p3(0.0, 0.0, 0.0);
    let g = 77.0_f64.to_radians();
    let w = 35.0_f64.to_radians();
    let (c1, at1) = on_unit(v3(-u.sin(), 0.0, u.cos()), 9.0 * u, v3(u.cos(), 0.0, u.sin()));
    let vp = at1(g);
    let a2: Vec3<f64> = v3((2.0 * u).sin(), 0.0, (2.0 * u).cos());
    let u2: Vec3<f64> = v3((2.0 * u).cos(), 0.0, -(2.0 * u).sin());
    let b2 = angle(a2, vp - o);
    let (c2, at2) = on_unit(a2, b2, u2);
    let tp = (vp - o).dot(a2.cross(u2)).atan2((vp - o).dot(u2));
    let (wp, wm) = (at2(w), at2(-w));
    let far = |x: Point3<f64>| {
        let d: Vec3<f64> = v3(x.x, x.y, 0.0).normalize();
        p3(d.x * 1.0_f64.sin(), d.y * 1.0_f64.sin(), 1.0_f64.cos())
    };
    vec![
        edge(c1, core::f64::consts::TAU - g, g, 0, 1),
        edge(c2.clone(), tp, w, 1, 2),
        great(wp, far(wp), false, 2, 3),
        great(far(wp), far(wm), true, 3, 4),
        great(far(wm), wm, false, 4, 5),
        edge(c2, -w, -tp, 5, 0),
    ]
}

/// **A pole inside a small arc's circle, in band of the circle and clear of the loop, reads
/// its side.**
#[test]
fn a_pole_inside_a_small_arcs_circle_and_in_its_band_reads_its_side() {
    let edges = bulb(1.2 * eps());
    let sphere = surf::sphere(1.0);
    assert_eq!(
        boundary_material_sign(&sphere, &edges, band()),
        Ok(MaterialSign::Encoded(Sign::Positive)),
        "the face holds neither pole"
    );
    assert!(curved_face(&sphere, &edges, true, band()).is_ok(), "measured under its bit");
    assert_eq!(
        curved_face(&sphere, &edges, false, band()).map(|c| c.area),
        Err(PropsError::SenseContradicted)
    );
}
```

A second body, for the foot (MINOR 2): the battery's `bulb-1.2-100--1-f` (its numbers are the matching line of `m_1_9.spec`, regenerated by `gen.py 1 1e-9 bulb`). The head reads `Unencoded`, which is right; with the span test asked of the pole it reads `Encoded(Negative)`.
