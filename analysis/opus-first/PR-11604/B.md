# Review of PR 11604, head 8c93809e700

**Verdict: APPROVE-WITH-FIXES.** 1 MAJOR, 5 MINOR, 6 NOTE.

The `f64` half is right and well held: I found no wrong answer in any built body. What needs a decision before merge is the certified lane, where ordinary crossing rods that build on main now refuse, which the PR body does not mention.

## Findings

### MAJOR 1. At `Interval`, unions and intersections of two equal crossing rods that build on main refuse here
`crates/geom-brep/src/pair_section/cylinders.rs`, `CylinderCylinderPose::bisector_ellipses` (`mk`, which holds both ellipses with `level_with`). DEMONSTRATED. Confidence: sure of the regression and of the cause for the point-input cases, likely on the exact mechanism.

**Scenario.** Unit rods, half-lengths 3 and 4, crossing at mid-length at 0.1 rad (5.7°), the pair turned 0.7 about (1,2,3) and moved by (0.3, −0.45, 0.6). Every input is a point, ε is 1e-9, and `T = Interval`.
- main: `intersect` builds with volume in [17.09390318, 17.09393232], and `union` builds in [26.88835469, 26.88840452].
- head: both refuse, `Escalated(Coincidence(Section, Moot))`. The same happens at 0.05 rad.

**Extent.** I ran 240 poses on both trees: 3 rod pairs, posed and not, 8 angles from π/2 to 0.01, and an offset box of half-width 0 or 1e-13 to 1e-10 m.

| main (intersect, union) | head | poses |
|---|---|---|
| both build | both build | 118 |
| both refuse | both refuse | 93 |
| both build | both refuse | 26 |
| intersect builds, union refuses | both refuse | 3 |

No pose went the other way. The refusals are sound: an enclosure is too wide, and none is wrong.

**Cause.** The *short* ellipse (the plane nearly square to the axes) is now held on its arc too.
- Its anomaly is `ξ = along·c/(r·(ŵ·n))`, and `ŵ·n` is about `φ/2` there, so the anchor slides round the ellipse at a rate of about `1/φ²`. The centre moves at about `1/φ`.
- At `φ` = 1e-2, with a box of 1e-13 m, a point at fixed parameter is 7e-9 m wide here and 2e-11 m on main.
- The door comment's "`ξ` divides by `ŵ·n`, of order one" (`tilted_section.rs`, `level_with`) is false for this caller.
- At `Dual`, the tangent of a point at fixed parameter is about 6e5 per unit of the family's parameter at `φ` = 1e-3, by the same slide.

**Attribution, by experiment.** With only the short ellipse put back at its centre, 15 of the 29 lost poses build again, including every point-input one, and `a_long_bisector_ellipse_stands_on_its_wall_where_it_is_read` stays green. The other 14 all have an offset box of 1e-12 m or wider.

**Edge certificate alone.** Over 504 `Interval` edges, 47 certify on main and escalate here, and 2 go the other way. Five of the 47 have point inputs, all on the short ellipse. The largest angle among those five is 1e-2 rad, with the region 3 radii from the crossing: width 1.9e-12 on main, 2.0e-9 here.

**Disclosure.** `work/curve/an-arc-held-sections-anchor-carries-its-frames-enclosure-at-interval.md` knows this kind of loss for the plane's own cut, with verdicts moved at ε 1e-12. This PR extends it to a second mint at ε 1e-9 and neither the body nor that row says so.

### MINOR 1. The plan's size limit does not hold for these conics, and the PR does not say so
`work/curve/plan.md`, "One constraint on every conic unit". DEMONSTRATED. Confidence: sure.

The plan says the edge certificate stops an arc-held conic at about 1.7e6 m at ε 1e-9, and that no unit may mint one past it.
- `EdgeCurve::certify` accepts the bisector pair at every semi-axis I tried, up to **4e8 m**, for axes as built. In a frame turned and 900 m off, `KernelLimit` stops it from 6.7e5 m.
- The PR's own new row certifies `φ` = 1e-7, a semi-axis of 2e7 m.
- Main already certifies the plane's own cut to 4e8 m, turned and far-off frames included, so the plan's sentence was untrue before this PR. This PR adds the pair, and built bodies.
- Filleted roofs now build at 1.67e6, 2e6, 4e6 and **6.7e6 m**. Main refuses all of them, and refuses 1e6 m as well.

I looked for harm and found none (claim 7). The deviation still belongs in the body, and the plan's premise needs correcting, since later units rely on it.

### MINOR 2. A body this PR lets build is refused by the kernel's own STEP import
`crates/step-import/src/lib.rs:1003` names "two shapes of finished body" that do not come back. DEMONSTRATED. Confidence: sure.

A roof of slope 0.005 filleted at 20 m and cut at 5e-6 (semi-axis 4e6 m) builds, passes tier 3 and exports, and `import_step` then refuses edge #230 at its start-endpoint residual. At 6.7e6 m it refuses because the printed curve is certified only within 1.9e-9 m. At 1e6 to 2e6 m the round trip is right. This is a third shape, neither filed nor listed.

### MINOR 3. No row holds the claim that the far crossing's rounded coordinates are not used
`crates/sweep/tests/near_circular_sections.rs`, `a_long_bisector_ellipse_stands_on_its_wall_where_it_is_read`. DEMONSTRATED. Confidence: sure.

I replaced `height = −along·c` by `plane_offset(foot, n, pivot)`, the very read the body says is avoided. Both new bisector rows stayed green. The second wall's allowance is `8u·scale/φ` in every frame, including the one as built, where the stored axes are exact and no such allowance is owed.

### MINOR 4. A production marker cites this row for work the PR says is not owed
`crates/geom-brep/src/certify.rs:2561`. BY-INSPECTION. Confidence: sure.

`arc_of_circle` carries an `expect` whose reason is "owed by the four mints (work/curve/a-construction-whose-centre-runs-off-still-stores-a-centre.md)". The body says neither item owed on the import's path is owed by a mint now. When the last commit closes the row, this marker cites a closed row for a debt nobody holds.

### MINOR 5. The new `band` row's upper figure is about ten times too high
`work/band/a-cut-offs-sliver-is-metered-about-its-sections-centre.md`. DEMONSTRATED on my roofs. Confidence: likely.

The row says "by arithmetic, not run … up to about 6e7 m". Measured, 6.7e6 m builds and 1e7, 4e7 and 6.2e7 m refuse ("a face's boundary could not be mapped onto its surface"). From 6.25e7 m the end arc's own endpoint residual escalates or exceeds. So the centre's rounding stays near 1e-9 m and not 7e-9. P3 is right, and is better supported by this figure.

### NOTES
1. **Refusals past the last size that builds blame the kernel.** At 1e7 m the user reads "may indicate a kernel bug worth reporting", and at 2.5e8 m "this is a kernel d[efect]". Main named the real limit and an ε that would do. DEMONSTRATED, sure.
2. **Meshing cost grows with the semi-axis.** At chord 0.1 m, a roof of semi-axis 5e4 m took 90 s and 50,012 points here, and 81 s and the same count on main. At 2e6 m and chord 0.01 m it refuses, `ResolutionOverflow { count: 19999334 }`. The cause predates the PR, but the bodies that now build past main's limit cannot in practice be meshed. I found no row for it, by a short search. DEMONSTRATED, sure of the numbers.
3. **`TiltedSection::through` trusts its caller.** It is public and takes any point with any direction, with no check that the point is on the wall or that the direction is its own. The type closes the centre by having no door named for it, not by refusing one. BY-INSPECTION, likely.
4. **The sweep's stated reason is too strong.** "Every circle's centre lies on the axis of a surface that states it" is false of a torus's tube circles, whose centres lie on its spine (`section_circle.rs`, `step-import/src/build.rs:2030`). The conclusion stands. BY-INSPECTION, sure.
5. **A debug assertion fires at 1e-8 to 2e-8 rad on walls of radius 20** (`cylinders.rs:826`, "both walls' outward radials at a bisector node"). It fires on the same six poses on main. DEMONSTRATED, sure, not from this PR.
6. **Four new rows, not three**, counting the recogniser's `c13_…`. The brief's count is out by one.

## The nine claims

1. **Stored placements: held.** I dumped 958,488 points from 2,486 poses as raw bits and judged them in 60-digit decimal arithmetic that shares no code with the kernel. The poses cover 14 angles from π/2 to 1e-8, both senses, five axis distances, regions to 300 m along, wall origins 450 m along the axis, and four frames. The worst miss from the first wall is 5.3 u of the coordinates' own scale. Main reaches 1.5e7 u. The second wall is missed by no more than the stored axes' own gap plus 2.4 u over the angle's sine. For the end face, 72 ordinary oblique cuts (convex and concave, both halves, three frames) agree with main to the nine decimals printed, with a worst miss of 3.6e-14 m.
2. **No bit moved: held.** The debug text of 352 plane-and-cylinder sections (344 of them tilted ellipses) is byte-identical between the trees at `f64`, `Interval` (thin and wide), `Dual<f64>`, `Dual<Interval>`, `Sym<f64>` and `Sym<Interval>`.
3. **Moving the zero: held as far as run.** All 72 cuts pass tier 3, with volumes as on main and mesh volumes that approach them, and the 48 I sent through STEP came back. The span ends of the section value stand at the pose's nodes as closely as on main. The re-aimed `topo` rows I judged by reading only: their pivot is the crossing, so the anchor is a node, and 0 and π name the same points under the same contract.
4. **Enclosures and tangents: sound, but falsified as "hold" in use.** 20,790 containment reads gave none outside. `Dual` agrees with central differences except near-parallel pairs crossing at the pivot, where the anchor slides faster than my step can follow. The enclosures are much wider than main's for the bisector pair (MAJOR 1). For `through`, containment and tangents hold at all 30 poses.
5. **Wrong choice closed: held for the named doors.** Planted calls in `geom-brep` fire on `Curve3::ellipse`, on `Ellipse::new` taken as a function value, and on `Ellipse::new` inside a macro, so the lint sees what the author's script could not. `centred_at`, `mapped` and `reversed` keep the hold. `concentric` and `homothety` are circles'. The one remaining production mint, the STEP reader's, is right, since its centre is the file's. See NOTE 3.
6. **The recognised circle: held, by trace.** It becomes `EdgeSpec.carrier`, which `build.rs` reads as evidence (its middle, its reach, its stand-off) and never stores. A column's circle (`column_circle`) is a witness only. `mapped_self_description` is handed the built carrier.
7. **The plan's constraint: falsified as stated, harmless as far as I could find** (MINOR 1). At 1e6 to 6.7e6 m, volumes agree with my own integral to 2.1e-7 m³ in 6e4. Three splits, one of them through the arc's crown, and two Booleans at each size agree to the same. For 60 slots cut through the end face, from 1e-6 m clear of the arc in height to 1e-6 m inside the sliver, on five roofs at semi-axes from 2e6 to 1e9 m, only three carved, each clear by 5e-8 m or more at 2e6 m, and none inside the sliver did. No further exposed reader gave a wrong answer. The mesher and the STEP importer are the two that stop.
8. **The sweep: held.** My scan strips test items by brace matching and looks for constructors, re-placing maps, `Arc2`/`Ellipse2` literals, circumcentres and quotients by a cosine. It found no fifth mint.
9. **The new rows go red: held, with one gap.**
   - Bisector pair held at its centre: both bisector rows red.
   - End face held at its centre: the roof row red.
   - The end face's phase off by 1e-6 in its sine: the roof row red.
   - The recognised radius nudged by 1e-13 after its certificate: `c13_…` red.
   - The tilt read as `a·n` in place of the half-angle's sine: the older sliver row red, the new ones green.
   - `ŵ` without its sign: two older rows red.
   - The far crossing's coordinates used: nothing red (MINOR 3).
   - Rows filed: the second-stretch and foot-reader rows read right against the code and I did not re-run their figures. The `band` row is MINOR 5.

## Deviations

- **Reported in the body**: the import's circle left at its centre, against the row's list of four. The reason holds.
- **Reported**: two near-parallel rods still refuse their Booleans at `f64`.
- **Silent**: the plan's size constraint (MINOR 1), and the certified lane's lost builds (MAJOR 1).

## Rubric

- **Idiom and structure: 4.** One type for the section, with the placement as its only open question, removes three copies.
- **Test quality: 4.** Every new row goes red under its own defect and is judged apart from the code. No `Interval` row covers the pair, and one claim is unheld.
- **Honesty of docs and comments: 3.** Main's failures are quoted exactly as I reproduced them, and limits are volunteered. The two silent deviations and "of order one" count against it.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only in the files changed. **The first two matter most.**

- **Q4, comments that still place the ellipse about the spine's crossing.** `end_face.rs:108` (`EndCurve::Round`), `surgery.rs:4369` (`ContactCarrier::Transverse`), `planar.rs:827`, `ruled.rs:12`, and the header of `fillet_h7_transverse_cap.rs`. The centre is still there as geometry, but "the plan placed about" is no longer what happens. There are probably more in `sweep/src/blend`. Confidence: sure.
- **Q2/Q5, `level_with`'s comment gives a condition as a fact.** "`ŵ·n`, of order one, not by the tilt" is true of a plane near the axis and false of one near square to it, which is half of what `bisector_ellipses` hands it. Confidence: sure.
- **Q7, one rule for two ellipses that want different ones.** The short bisector ellipse is held as the long one is, though its own size never runs off. The reason given (their shared centre runs off) is only pressing at angles far below those where the cost shows. Confidence: likely.
- **Q1, the short way round is worked out twice.** `EndCut::plan` reads the sense from a semi-diameter and `CapSliver::of` then asks `arc_window` whether the arc runs forward. Older than this PR, but this PR rewrote the first. Confidence: unsure.
- **Q7, `unwrap_or_else(|| unreachable!(…))` twice on one fact.** Both callers of `bisector_ellipses` have just matched the bisector stance and must say so again in a panic. Confidence: likely.
- **Q7, `reach` now names three things in `cylinder_cylinder`**: the crossing's decided gap, the ellipse's semi-axis in the destructured loop, and the region's reach nearby. The loop's shadows the match's. Confidence: sure.
- **Q3, `held >= 6` and `certified >= 1` are low floors** for rows that visit up to 45 and 4 poses. Most poses could be skipped with both rows green. Confidence: likely.
- **Q6, `at_tilt` and `new`.** Which one a mint may use turns on how well it holds the cosine, and only prose says so. An older row catches the wrong choice for the pair. Confidence: unsure.
- **Prose.** `battery.rs` near line 3268 and `cylinders.rs` near line 794 were edited without re-wrapping. Confidence: sure.

## What I ran, and what I did not

**Ran**, all at ε 1e-9: the probes above on head and base in one clone, in turn; three builds with planted faults; one attribution build; clippy with plants on `geom-brep`; `work.py lint`, clean. The short jobs went through the build slot's express lane, because the main slot was held for most of the afternoon. One roof-meshing probe overran its express budget twice and was killed by it.

**Did not check**: ε 1e-6 or the least ε; the `topo` unit rows and the suites the body lists; hosted CI, since this is a draft and I looked up no run; the `Interval` build of a blended oblique end; which reading raises the `Coincidence(Section, Moot)` in MAJOR 1; the body's figures for rods below 1e-2 rad; a planted fault in the section value's node parameter.





## Probe source for MAJOR 1

Inside a test with `sweep`, `topo` and `geom_core` in scope, `k = Interval::from_f64`, `v3` lifting three `f64`s, `tol()` the witness tolerance:

```rust
let rod = |h: f64| -> Body<Interval> {
    let b = sweep::test_support::cylinder_of_arcs_in::<Interval>(
        2, 1.0, Point2::new(0.0, 0.0), -h, 2.0 * h, tol());
    topo::transform_rigid(&b, &RigidMotion::rotation_about_normalized_axis(
        o, v3(0.0, 0.0, 1.0), k(0.4)).unwrap()).unwrap()
};
let mut a = topo::transform_rigid(&rod(3.0),
    &RigidMotion::translation(v3(0.0, 0.0, slide)).unwrap()).unwrap();
let m = RigidMotion::rotation_about_normalized_axis(o, v3(1.0, 0.0, 0.0), k(phi)).unwrap()
    .translated(Vec3::new(k(0.0), Interval::from_bounds(-w, w), k(0.0))).unwrap();
let mut b = topo::transform_rigid(&rod(4.0), &m).unwrap();
let r = RigidMotion::rotation_about_normalized_axis(o, v3(1.0, 2.0, 3.0).normalize(), k(0.7))
    .and_then(|r| r.translated(v3(0.3, -0.45, 0.6))).unwrap();
a = topo::transform_rigid(&a, &r).unwrap();
b = topo::transform_rigid(&b, &r).unwrap();
let (a, b) = (finished("a", a, tol()), finished("b", b, tol()));
topo::intersect(&a, &b, tol())  // slide 0, phi 0.1, w 0: builds on main, refuses here
```

The attribution build changed only `bisector_ellipses`: the ellipse with the larger cosine was minted by `Curve3::ellipse(foot, n, major, minor, section.major_dir())` with `node = π/2`.
