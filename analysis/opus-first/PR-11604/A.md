# Review of PR 11604, head 8c93809e700

**Verdict: APPROVE-WITH-FIXES.** 0 MAJOR, 5 MINOR, 7 NOTE.

I found no wrong curve, wrong body or wrong verdict. The stored placements are right, the cylinder refactor moves no bit, and Booleans of crossed rods match the merge base. The fixes are for things the PR does not say or no longer says truly: how far past the plan's size limit the end face now builds, certified enclosures that became up to six times wider, what the lint can miss, records left stale, and one headline claim that no test holds.

## Findings

### MINOR

**M1. The end face mints arc-held ellipses past the plan's size limit, to about five times the size the PR states, and the body does not mention the constraint.**
`work/curve/plan.md` ("One constraint on every conic unit"); `crates/sweep/src/blend/open/end_face.rs:235-247`; the PR body; `work/band/a-cut-offs-sliver-is-metered-about-its-sections-centre.md:24-28`.
- The plan puts the edge certificate's limit at 1.7e6 m at ε 1e-9. It says that a unit which "mints an arc-held conic past it" exposes the suspect readers.
- The body gives 1.4e6 m as the top of its range. The band row estimates "about 6e7 m", "by arithmetic, not run".
- I built valid filleted roofs at ε 1e-9 with semi-axes 4.4e6, 5.0e6, 5.6e6, 6.25e6 and 7.14e6 m. For example slope 0.002, r 50, cut 7e-6 off the ridge; and slope 0.003, r 50, cut 8e-6.
- Past that, what refuses is mostly not `KernelLimit`. I saw the pcurve certificate, the edge's `EndpointStart` check and `VolumeUncomputable`.
- The figure was already stale on the merge base: a rod split by a plane almost along its axis builds at 4.0e6 m there and here alike. So this PR did not open the breach. It widens it, and the constraint it was dispatched under is neither met as written nor reported.
- The measured-wrong readers go wrong from 1e8 m, so the margin is now a little over one decade, not two.
- Every body I built was right (claim 7), so this is not a MAJOR.
- DEMONSTRATED (body probe, volumes against a 30-digit closed form). Confidence: sure.

**M2. Certified enclosures got wider, and the PR does not say so.**
- *The volume of a fillet with an oblique end, at `f64`, `pinned_resolution`.* Same body, merge base against head:

| slope, r, cut | base pad | head pad | ratio |
|---|---|---|---|
| 0.3, 2, 0.5 (an ordinary body, semi-axis 4 m) | 4.65e-7 | 1.71e-6 | 3.7 |
| 0.3, 2, 0.1 | 2.33e-6 | 8.57e-6 | 3.7 |
| 0.05, 1, 1e-3 | 4.34e-9 | 1.70e-8 | 3.9 |
| 0.01, 5, 2.5e-5 | 7.11e-9 | 2.76e-8 | 3.9 |
| 0.003, 50, 1e-3 | 1.66e-9 | 2.51e-9 | 1.5 |

- *The long bisector ellipse at `Interval`, point data, read over 3 m about the reach.* The widest coordinate enclosure, base against head: 1.24e-13 → 3.38e-13 at `φ` = 1; 1.35e-12 → 6.10e-12 at 0.1; 7.35e-11 → 4.46e-10 at 0.01; 6.70e-9 → 4.23e-8 at 1e-3; then a steady 6.3 times down to 1e-6.
- Both stay sound: every member I tried was contained. But the certified answer is looser on ordinary poses, where the old form had no problem. The suites' ceilings (`pad_ceiling`, 1e-6) did not catch it.
- `an-arc-held-sections-anchor-carries-its-frames-enclosure-at-interval.md` records this class for the plane section. Nothing records it for these two mints.
- I did not establish the cause of either.
- DEMONSTRATED (same probes on both trees). Confidence: sure of the numbers.

**M3. "The wrong choice is closed in code" has a hole: the lint is silent in any function that already carries an `expect` for another listed path.**
`clippy.toml:92-99`; `.github/workflows/ci.yml:440-447`.
- I planted `geom::Ellipse::new(frame, …)` in `EdgeCurveSpec::arc_of_circle` (`crates/geom-brep/src/certify.rs:2559`), and `Curve3::ellipse` in `TiltedSection::held_at`. One `cargo clippy -p geom-brep --lib` reported the second and not the first.
- Dozens of production functions carry such an `expect`, among them `CapSliver::of` in the very file mended here, `mint_carrier` (`topo/src/offset_axial.rs:2933`) and `line_meetings` (`topo/src/stands.rs:785`).
- `ci.yml` admits the hole in general. For `geom::Centre`'s two doors the repo closes it with a census (`scripts/conic_centre_census.py`), which does not count the two paths added here. The new comment in `clippy.toml` says that a caller "says so at the site", which nothing enforces there.
- No production path uses the hole today.
- DEMONSTRATED (planted). Confidence: sure.

**M4. Records that this PR makes false were not updated.**
- `crates/geom-brep/src/certify.rs:2559-2562`: the `expect` reason still says "owed by the four mints (…)". The body says that neither item on that path "is owed by a mint now". The reason will also cite a closed row.
- `work/curve/the-old-seam-doors-have-no-production-caller.md:56-58`: "The one section minted at its centre (`bisector_ellipses` …)". There is none now, and that row's decision about `seamed_across` rests on it.
- `work/curve/a-circles-centre-is-read-as-a-datum-under-the-conic-gate.md:17` is parked on this unit to learn whether an arc-held circle comes back. The answer (no) is only in the PR body.
- Three rows cite `tilted_section_anchor` in `intersect.rs`, which is gone: `one-plane-and-wall-read-at-two-reaches…:16`, `an-arc-held-sections-anchor…:13,36` and `a-slender-cones-ellipse…:21`.
- `one-plane-and-wall-read-at-two-reaches…` now covers the bisector pair as well, since its anchor follows the reach's pivot. Nothing says so.
- BY-INSPECTION. Confidence: sure.

**M5. No row goes red when the far centre's coordinates are used after all.**
`crates/geom-brep/src/pair_section/cylinders.rs:760`; `crates/sweep/tests/near_circular_sections.rs:893-957`.
- The body's bold claim is that the bisector's point "enters without the far centre's coordinates". I replaced the height `−along·c` by `(pivot − foot)·n`, which reads the rounded crossing.
- All 26 tests of `cylinder_pair_section` and all 12 of `near_circular_sections` still pass.
- The fault costs something real. In a turned frame the long ellipse then stands up to about 20 times farther off the exact bisector plane of the stored axes: at `φ` = 7.2e-7, 2.7e-10 radii against 1.3e-11.
- The new row allows `8ε·scale/φ` on the second wall, which hides it. Only a read against the exact bisector plane would show it.
- DEMONSTRATED (planted, 60-digit oracle). Confidence: sure for those two files; I did not run the fault against the other suites.

### NOTE

**N1. The new end-face row runs only near ε 1e-9.** By its own guards (`fillet_h7_transverse_cap.rs:846-849`), all four roofs stand down at ε 1e-6 (the first guard) and at 1.37e-12 (the second). So "at ε 1e-6 and at the least ε … all passed" is a stand-down for this row. By arithmetic, not run. Confidence: sure.

**N2. The band row's exposure figure is not reached.** Its "7e-9 m of rounding" needs 6e7 m. The largest section I could build is 7.1e6 m, about 8e-10 m, which is under ε. The row and its P3 are right in substance. Confidence: likely (a grid of poses, not a search).

**N3. `CommonPerpendicular::along` "holds its digits however far off that is" (`extent.rs:601-603`) overstates it.** It divides by a sine that comes from `a₁ × a₂`, so its relative rounding grows as `u/φ`. The height built from it is still good, because the tilt multiplies it back. Confidence: likely.

**N4. The bisector pair has a consumer that the body does not name**: the mitre of a planar fillet's turn (`sweep/src/blend/open/planar.rs:1010-1038`). Its region is centred on the two bands and not on the turn, so the anchor need not stand near the mitre's arc. I see no fault in it. BY-INSPECTION. Confidence: likely.

**N5. Off-target, on the merge base too: the mesher does not finish on these bodies.** The roof with slope 0.01, r 5, cut 2.5e-5 (semi-axis 2e5 m), at chordal 1e-2, ran over 15 minutes on head before I stopped it. On the base it was still in the same call when a 400 s limit ended the run. This PR lets larger ones through to it. DEMONSTRATED. Confidence: sure that it did not finish; I did not find the cause.

**N6. Off-target, identical on the merge base: a wrong `Dual` tangent.** Where the end cut passes exactly through a far corner of the prism (slope 0.3, r 1, cut 0.1, length 30), the band's feet carry tangents that differ from central differences by 32 % (in the slope) and 47 % (in the cut): `dz/dc` is −15.6 against −8.62. The feet stay on both faces, so the error is along the arc. DEMONSTRATED. Confidence: sure of the numbers.

**N7. The gate has not run on this head.** Hosted CI at `8c93809e700` shows the filter and `gate ok` as success and every test and lint job as skipped, as the body says of a draft. The verdict rests on the body's local runs until a full run is green. The closure crates and the slow set are the body's own stated gap.

## The nine claims

1. **Placements right: held.**
   - *Bisector pair.* 60-digit `mpmath` on the printed `f64` points. 3 frames (as built, turned, turned and 770 m off), 38 angles from 3 rad down to 1.9e-10, both senses, 3 offsets of the first axis's origin up to 300 m, radii 0.03 to 40 m, both ellipses.
   - Near the anchor the worst miss off the first wall was 9.6 `u` of (coordinates + radius + the axis origin's distance), against the 16 `u` that the PR's row allows.
   - The second wall is missed by about the distance at which the stored axes pass each other (up to 2.8e-8 radii, far frame, `φ` = 2e-7). A point of the exact bisector plane misses by the same, so the row's statement that this is inherent is right.
   - *End face.* On built bodies the arc stands within 4.2e-16 m of both faces at semi-axes of 2e5 to 1.67e6 m (r 5), and 3.5e-15 m at 5e6 m (r 50) (oracle, both senses of cut). `through` over 720 seam azimuths, 5 tilts of either sign: 1.4e-16 of the scale.
2. **No bit moved: held.** 6000 random planes and cylinders (5494 tilted ellipses, tilts to 3e-10, both the held and unheld anchors), compared as printed values with the merge base at `f64`, `Interval` (point and 1e-13 wide), `Dual` and `Sym<f64>`: identical.
3. **The moved zero breaks no reader: held as far as run.**
   - 168 Booleans of two crossed equal rods (7 angles, 3 placements, 2 frames, 4 operations): all build, all valid, the same vertex, edge and face counts as the base, volumes within 3e-7 as printed at 7 decimals.
   - The node's parameter and the arc's sense are guarded: a wrong node fails 3 existing pair tests, and a wrong sense fails the new end-face row.
   - The re-aimed rows in `topo` name the same points, `0` and `π` for `±π/2`, read against the anchor's place. The `fillet_h7` rows read the same sizes and directions. I read these and did not rerun them.
   - The one loss I found is precision (M2).
4. **Interval and Dual: held, but wider (M2).** For the bisector pair, the ellipse of every member of the boxes lay in the enclosure; for the end face, on point data, the `f64` arc did. Tangents keep the point on the first wall and the end plane to rounding. On the end face they match central differences to the differences' own error, but for N6.
5. **Closed in code: held today, overclaimed (M3).** Every production construction left is anchored, except the STEP reader's. The `Ellipse` maps keep the placement (`mapped`, `translated`, `reversed`, `restatements`, `centred_at`). `concentric` and `homothety` are the circle's alone. The STEP exception is right: the file's centre is its datum, and the build keeps no printed carrier.
6. **The recognised circle: held.** Consumers traced: `entities.rs` `nurbs`, the hints in `knot_split` and `normalize`, `on_built.rs`, and `build.rs` (`column_circle`, a witness only). `Edge::carrier` is the built one, and it is what `adopt.rs` stores and `mapped_self_description` reads. By reading, with no import run.
7. **The plan's constraint: falsified as stated (M1), with no wrong answer found.** On carved roofs at 1e6, 1.67e6, 6.25e6 and 7.14e6 m I ran 22 splits each (through the arc, 1e-7 to 1 m either side of its nose, by its feet, skew) and 3 boxes with all three operations. Each either refused typed or gave parts summing to the whole within the certified pads (worst 5e-9 m³). Every vertex stood within 3e-11 m of its faces. Refusals become common at 6.25e6 m. I found no exposed reader beyond the filed one. The other derived-centre reads on this path (`stands::line_meetings`, `rounds_apart`, `piece_along`, `coplanar_apart`) lose about `u·a`, under ε at the sizes that build.
8. **No fifth mint: held.** I searched for the data and not the constructor: `Curve3::Ellipse(` and `Held::` literals, functions that hold a centre with two semi-axes, the anchored constructors' callers, and every `expect` whose reason names a centre. The one shape the body does not list is `CapSliver`'s section moved to the origin (`end_face.rs:1001`), of which only the linear part is read.
9. **Tests go red: held for the three, with a gap (M5).**

| planted fault | end-face row | wall row | certify row |
|---|---|---|---|
| held at the centre | red | red | red |
| phase's sine negated in `through` | red | green | green |
| height's sign | green | red | red |
| arc's sense | red | green | green |
| node at `π/2` | green | green | green (3 older tests red) |
| tilt from `a·n` | green | green | green (an older test red) |
| far crossing's coordinates | green | green | green (**nothing red**) |

   The import row `c13_…` goes red when the circle is moved by twice its residual. The filed rows are accurate but for N2, and their P3s are fair.

## Deviations

- From the plan: the size constraint (M1), **silent**.
- From the row: `recognize_curve`'s circle left centre-held, **reported** and justified. The row stays open, **reported**.
- From ratified text: none. "A construction whose centre can run off to infinity holds the arc" (`geom-core/README.md`) is what the change does.
- The wider enclosures (M2): **silent**.

## Rubric

- **Idiom and structure: 4.** One home for a tilted section, with no door that takes a centre. The pose's `Option<Result<…>>` accessor is awkward.
- **Test quality: 4.** Independent judges, and each row red under the defect it names. M5 and N1 are the gaps.
- **Honesty of docs and comments: 4.** The body reports what it does not mend and what it did not run. It omits M1 and M2, and leaves M4.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8.

- **(matters most) Q2, Q7. `TiltedSection`'s public doors rest on conditions that nothing holds.** `crates/geom-brep/src/intersect/tilted_section.rs:46-57, 101-112`. `new` takes bare `Vec3`s that must be unit, though the kernel has `UnitVec3`, and a plane that must be "decided neither square to the axis nor along it". `through` trusts that `at` is on the section and that `out` is its unit direction. A mismatched pair states a different ellipse silently, and there is no `debug_assert`. The type now closes one wrong choice and opens another at the same door. Probably also true of `Ellipse::anchored_at`'s phase. Confidence: sure.
- **(matters most) Q3. The certifying row reads one frame only.** `crates/geom-brep/tests/cylinder_pair_section.rs:1158-1225`. Its axes lie in a coordinate plane, where the stored axes meet exactly, and the body quotes it as "certifies to 1e-7". In a turned frame the second wall is missed by 1e-10 to 1e-9 radii at that angle, which is beside ε. The row's doc says "certifies at every `φ` the axes part at", which is more than it tries. Confidence: likely.
- **Q7. One fact, two `unreachable!`s.** `intersect.rs:2262` and `pair_section/cylinders.rs:1011` each match the bisector stance, call a method that matches it again and answers `Option<Result<…>>`, and then assert the `None` away. Confidence: sure.
- **Q1. A second pair of names for the crossing's place.** `CcStance::Crossing` now holds `foot`, `pivot` and `along`, with `foot = pivot + a₁·along`, in a public enum. The one that must not be used for the placement is the easiest to reach. Confidence: likely.
- **Q5, Q8. `SpineAt`'s header** (`end_face.rs:70-72`) says that it is "what a round section is placed about" and that `toward_a` "seams the section". An ellipse now takes nothing from `point`, and `EndCurve::Round`'s doc still says "about the spine's crossing". Confidence: sure.
- **Q3. Magic counts.** `promoted >= 8 && kept >= 2` (`recognize_curve.rs`, the `c13` row) and `held >= 6` (`near_circular_sections.rs`) say nothing about which poses must hold. A change that lost the flattest arcs would pass. Confidence: likely.
- **Q8. Two doc lines were left unwrapped** by the edit: `battery.rs:3269` and `cylinders.rs:795`. Confidence: sure.
- **Q2. The placement argument is told four times**: the module doc, the type doc, `level_with`'s doc and `bisector_ellipses`' doc. `level_with`'s is longer than its body and carries the clause that reads worst ("at most `r/2` where the plane meets the wall level with the pivot, and as far as the section stands from it otherwise"). Confidence: unsure.

## What I ran, and what I did not check

**Ran**, in a clone at the frozen head and a worktree at `968a62e49e`, each with its own target directory, at opt-level 1:
- probes built as `sweep` examples: section bits, bisector points, roof bodies, rod splits, crossed rods, `Interval` and `Dual`;
- the oracles in `mpmath`, which share no code with the kernel;
- the faults above, switched by an environment variable so that one build served all;
- one clippy pass on `geom-brep`;
- roof bodies also at ε 1e-6 and 1.4e-12 (all built volumes right).

**The probe under M1, M2 and claim 7** (the rest of it is reporting):

```rust
// args: slope m, radius r, cuts c…; CAD_TOLERANCE_EPS sets ε
let (length, deep, wide) = (300.0, 5.0, 10.0);
let roof = prism_at([(-wide, -deep), (wide, -deep), (wide, -m * wide), (0.0, 0.0), (-wide, -m * wide)]
    .map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec(), -length, 2.0 * length, tol());
let roof = finished("roof", roof, tol());
let n = Vec3::new(0.0, 1.0, c).normalize() * sense;           // sense ±1
let halves = split(&roof, &split_plane(Point3::origin(), n, tol()), tol())?;
let cut = if sense > 0.0 { halves.below } else { halves.above };
// ridge: the edge with both ends within 1e-6 of the z axis
let out = fillet_edges(&at_rest(&cut, tol()), &[ridge], r, tol())?;
validate_geometric(&out.body, tol())?;
mass_properties(&finished("measured", out.body.clone(), tol()), tol(), pinned_resolution(tol()))
// removed volume, exact: ∬ (300 − y/c) dA over the ridge corner outside the circle of radius r
```

**The faults**: M5, `let height = (pivot - foot).dot(n)` in `CylinderCylinderPose::bisector_ellipses`. M3, `let e = geom::Ellipse::new(frame, the_circle.radius_size(), the_circle.radius_size()); let _ = e.semi_axes();` in `arc_of_circle`. M2's `Interval` read: two unit walls about `(0.3, −0.5, 0.81)` normalised, axes 0.9 apart, closing at `φ`, reach 8 m, `e1` evaluated over ±1.5 m of parameter length about its point midway between the axes.

**Not checked**: the suites in the body (not rerun, as briefed); the STEP round trip of a far section (exported, not re-imported); an imported file's circle end to end; meshes of the far bodies (N5); an end face with a hole beside the sliver at the largest sizes; two oblique bands sharing one end face; the coupling with the open PRs that the body lists.


