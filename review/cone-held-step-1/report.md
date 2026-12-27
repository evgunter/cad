# Review: a cone held at its circle, step 1 (PR 11785)

Frozen head `62aa88ccd5fe2d6684d83907e81674decb28f247`, against main at the merge base `465e6dda5c2`. The PR had no comment and no review when it was read.

## VERDICT: APPROVE-WITH-FIXES

No outcome, refusal, digest or STEP byte moved in any case that was run. The formula is right wherever the cone is held. What needs fixing is what the next steps are cut from: one shared comparison that answers "identical" for two different cones once a mint holds a circle (M1), and a family E that misses readers (M2). Neither can be reached while every mint holds the apex. Three sentences of the body are also not true as written (m1, m2, m3).

## Findings

### MAJOR

**M1. `Surface::paired_with` pairs the wrong data for one cone held at its apex and one held at a circle, and `surface_bits_equal` then calls two different cones bit-identical.** DEMONSTRATED for the pairing and the fold. Latent. Confidence: sure.
`crates/geom/src/surfaces.rs:1113` (`data`), `:1204` (`paired_with`); `crates/topo/src/chart_region.rs:3127` (`surface_bits_equal`).
`data()` now gives four data for an apex hold (Apex, Axis, Slope, URef) and five for a circle hold (Origin, Axis, Radius, Slope, URef). `paired_with` compares only the enum's discriminant, and `AnalyticPairs::pairs` zips by position, so the slope meets the radius, `u_ref` meets the slope, and the longer list is cut short. `scalars()` is zipped as well, so a direction against a number compares one component. The cone of slope 1 with its apex at the origin and the cone of slope 1 with radius 1 there read as one, in both orders. `surface_bits_equal` is private, so its fold was copied word for word into an example over the public API; the function itself was not called. The row does not list the site, and the docs of `SurfacePairing::Analytic` ("each stored datum with its counterpart") are no longer true of a cone.

`cargo run --release -p step-import --example poles` (source at the end) prints:

```
  Apex: Point(0, 0, 0) against Point(0, 0, 0)
  Axis: Direction(0, 0, 1) against Direction(0, 0, 1)
  Slope: Held(1.0) against Held(1.0)
  URef: Direction(1, 0, 0) against Held(1.0)
bit-identical: true; points at (0, 0.5): (0.35355, 0, 0.35355) and (1.35355, 0, 0.35355)
```

(`Point3 { x: .., }` shortened here; the second order prints `bit-identical: true` too.)

**M2. Family E is not complete: three readers that take the apex to be at `v = 0`, or at the frame's origin, are not in the row.** (a) DEMONSTRATED, (b) BY-INSPECTION, (c) the called function DEMONSTRATED and its use BY-INSPECTION. Latent. Confidence: sure.
The row says that no search finds family E, and that each of its readers has to move before a mint holds a circle. So one that is missing is a wrong answer that nobody is told to look for.

- (a) `topo::chart::Chart::poles`, `crates/topo/src/chart.rs:228`: `Singularity::Apex => 0.0`. For a cone of slope 1 held at radius 1 the example prints `poles: apex (0, 0, -1) at v = 0; the chart's own point there (1, 0, 0); apex_v -1.414213562373095`. Mesh's `chart_table` takes the cone's apex `v` from it. The row lists `chart_table::Analytic::Cone` and not this source.
- (b) `topo::clearance::singular_lines`, `crates/topo/src/clearance.rs:7052`: `Singularity::Apex => (Axis::V, (0.0, 0.0))`. The row lists only `clearance::window_of`, under B.
- (c) `step_import::normalize::mint_band`, `crates/step-import/src/normalize.rs:412`: the seam is `cone_generator(turned.motion(), slope)`, whose frame's origin is the apex. `turned` comes from `band_frame`, which gives `held_frame()`. For the same cone the generator built that way lies 0.707 off the wall. The row lists `mint_band` for `v_s·v_e ≤ 0` and for `v`'s sign, not for its carrier.

No test showed any of the three. In the held build, mesh's fast set has 17 reds with `Chart::poles` as it is, and the same 17 with it corrected.

### MINOR

**m1. The added zero turns a cone's foot and gradient onto the other nappe.** DEMONSTRATED. Confidence: sure.
`crates/geom/src/chart_point.rs:577-585` (`foot`), `crates/geom-brep/src/implicit.rs:222` (`cone_gradient`).
Both take `copysign` of `radius_at(h)`, and `0 + (-0.0)` is `+0.0`. For the 45-degree cone with its apex at the origin and its axis on -z, at (1, 1, 0), main gives `foot.z = +0.7071` and `grad.z = -0.7071`, and the head gives `-0.7071` and `+0.7071`. The axis on +z with p = (-1, -1, -0.0) turns the same way. So C2's second half ("no reader turns on that sign") is false. Either nappe is as near there, and nothing in the corpora moved. The doc of `foot` says "a zero's sign bit included", which now holds only for the sum's zero.

**m2. The nappe's margin is not "today's margin" at the apex.** DEMONSTRATED. Confidence: sure.
`Cone::above_apex` is `(0 + k·h)/k`, and main read `h`. The two differ in 22,858 of 200,000 random `(k, h)` at `f64`. Over the corpora the margins of two of 613 predicates differ from main's: `ChartPointRead::ConeNappe` and `RuledRegionRead::Component`, and not by zeros' signs alone. With `above_apex` made to return `h` at the apex, all margins equal main's again in the two sets rerun (`sfr` at 1e-9, booleans at 1e-6). No verdict moved. The body says "today's margin", and does not say that `Component` moves.

**m3. `mesh::join`'s new `v` moves mesh vertices.** DEMONSTRATED. Confidence: sure.
`crates/mesh/src/join.rs:650`. The body says that `v` "can differ in a last place" and that no pinned mesh changed, and not that a mesh does change. Vertex positions differ from main's by 1 to 2 ulp in 9 boolean cases at 1e-9, 3 at 1e-6 and 2 at 1.37e-12 (for example `bool/cone/full/tprism/1/s`: 16 numbers, one of them 0.1838307029258608 against ...073). With the old formula put back, every such case that was rerun equals main bit for bit.

**m4. Seven of fifteen mutants survive in geom and geom-brep, all at sites that the diff rewrote.** DEMONSTRATED. Confidence: sure for these two crates; other crates' rows were not run on them.
Survivors: `Cone::try_lifted` dropping the radius; `Surface::shares_content_by` skipping it; `Surface::data()` giving a circle's cone as an apex's; `cover::readings::Apex::with` taking the held point for the apex; `section_circle`'s radius; `SurfaceCurve`'s `ρ` in `curve_pair/on_surface.rs`; and its nappe there. The first three lose the radius without a word. The body's "27 mutants, each caught" is true of the sites it names and says nothing of these.

**m5. More comparisons read one cone held twice as two, and the row does not list them.** BY-INSPECTION. Confidence: likely.
`Surface::shares_content_by` (read by `locus_certificate`, `contact`, `pcurve_cache`, `ssi::pose`) and the folds of `Surface::data()` (mesh's memo key, `topo::validate`, `ssi`). Under "One record" the row has only `round_gap` and `axis_distance`. A missed identity is mostly the safe side, unlike M1.

**m6. `Surface::data()`'s own promise no longer covers a cone.** BY-INSPECTION. Confidence: sure.
`crates/geom/src/surfaces.rs:1106`: "destructured without `..`, so a field a variant gains is a compile error here". `Surface::Cone(cone)` is opaque there, so a field that `Cone` gains compiles and is skipped by the hash key, the poison read and the comparison.

### NOTE

- **n1.** `step-export`'s refusal now names a "cone point" where it named the "cone apex" (`crates/step-export/src/writer.rs:516`). Text only, not in the body. Sure.
- **n2.** `crates/step-import/src/snap.rs:342`: `datum` is documented as "an apex" for a cone and returns the held point. The row does not list it. Sure.
- **n3.** The mutant that the row recommends (every revolved cone held at a circle) stops at the listed pcurve images before it reaches most of E. Its reds therefore do not show that the list is complete, and M2's three were found by search. Sure.
- **n4.** `Interval`: `(k·h)/k` widens a point by at most 1.02e-15 relative. The exact zero itself adds nothing. Sure.

## Claims

- **C1. Falsified in the letter, stands in substance (executed).** Outcomes, refusals, digests and STEP bytes: no difference. Mesh vertices move by 1 to 2 ulp (m3). `join`'s `v` is the only cause found.
- **C2. Falsified (executed)** for "no reader turns on that sign" (m1). `Sym`: 0.72 to 0.73 s on both trees for a stack of 12 cones and 0.093 to 0.094 s for 3, but every decision there resolved numerically (`symbolic: 0`), so the row times the arithmetic and not the symbolic forms. `Dual`: read only.
- **C3. Stands (executed).** 4,000 cones, k from 1e-9 to 1e3, r of 0 or 1e-6 to 1e3, both nappes, about 11,000 samples a method against an mpmath oracle. Worst error at a circle: 3.8 ulp of the size (`foot`; 1.4 at the apex); every other method is within 2.3. Cover boxes and the `Interval` `above_apex` and `apex_v` never missed. `Interval` `eval` missed 8 of 10,965 in both holds alike, from the frame and not the cone.
- **C4. Stands (read only).** No serde and no `Default`; `Circle` takes a sealed `Radius`; neither type is in `pncad`, its Python bindings, `editor-core` or the viewer.
- **C5. Falsified** as to the list: M1 and m5.
- **C6. Falsified**: M2.
- **C7. Half.** One verdict wherever held stands (read, with the implementer's row). "Today's margin" is falsified (m2).
- **C8. Stands for the sample (executed).** Seven mutants of the implementer's kinds, remade at the head (apex, ruling image, `radius_along`, inverse chart, foot, meridian, gradient), were each caught. Of eight of my own, one was caught (`Cone::lifted`) and seven survive (m4).

## Deviations from the implementer's brief

Reported: the hold matched in more places than the brief names; the geom-brep rows not reaching 1e-7; that file alone run at three ε.
SILENT:

- `mint_band` still reads a cone's frame origin as its apex (M2c), where the brief says that no code does.
- The geom rows' run at three ε is not stated.
- The geom-brep rows are `f64` only, but for the certified form.
- The moved last place in `join` is stated without its effect on meshes (m3).

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8. Q6 only through the deviations above. **Bold** marks those that matter most.

1. **`Surface::Cone`'s frame reads as the apex to anyone used to the old field** (`crates/geom/src/surfaces.rs:550` `frame`, `crates/geom/src/surfaces/cone.rs:95`). `Surface::frame()` gives the held frame with no word at the call, so M2c's `band_frame` compiled unchanged in meaning. The private fields made the compiler visit each match, but not each `.frame()`. This is a class: any reader of `.frame()`, `axis_line()` or `held_frame()` over all kinds. (Q7) Sure.
2. **The apex's `v` is written in two places in topo as the literal zero** (`chart.rs:228`, `clearance.rs:7052`), beside `Cone::apex_v`. (Q1) Sure.
3. **`Debug` for `Surface` is a second hand-written list of kinds and fields** (`crates/geom/src/surfaces.rs:352`), beside `data()`. (Q1) Likely.
4. `elevation_from_apex` (`crates/geom-brep/src/implicit.rs:190`) stands beside `cone_elevation` (`:168`) and does the same job from another datum. (Q1) Likely.
5. `Surface::Plane { .. } | Surface::Cone(_) => surface.cone().map_or(zero, radius)` (`crates/geom-brep/src/pcurve_cache.rs:13534`) matches the kind and then asks for it again. (Q7) Sure.
6. Tests rebuild a moved cone with `Cone::at_apex(of(&cone.held_frame()), cone.slope())` (`ssi/enclose.rs:4756`, `:4826`, `shared_ruling.rs:437`). `Cone::placed` is the method for it, and these drop a radius without a word when handed a circle. Probably more in test helpers. (Q1, Q4) Sure.
7. `ruled_region.rs:286` takes the held frame beside a reading of the apex. Right today, and the kind of mix that step 2 has to find. (Q4) Unsure.
8. `ChartArm::Cone` carries a whole cone, frame included, inside a `ChartInverse` that has the frame already; every other arm carries sizes. (Q7, `chart_point.rs:151`) Likely.
9. `ProjectedChart::Cone`'s radius is a hard-coded zero. The row lists it; nothing at the site says so. (Q2) Likely.
10. `held_frame_mut` and `placed` are public, so the held point can move while the radius stays. It is documented, and a held cone's circle moves with it. (Q7, `cone.rs:102`) Unsure.
11. Local names: `held_cone` (`section_cert.rs:1223`, `cone_pair_search.rs:974`, `:1306`) names the variable for the type's history, and reads as "held at a circle". (Q7) Likely.
12. `let slope = cone.slope();` is repeated at many sites where the pattern used to bind it. The pattern of the spelling change is otherwise faithful at the sites that were read. (Q7) Unsure.
13. Two test helpers, `held_twice` and `twice`, do one job in two crates. (Q1) Likely.

## What was executed, and what was only read

Executed:

- **Corpus, head against main** (body dump, mass, mesh at two tolerances, STEP bytes and re-import, compared as text). At 1e-9: more than 3,806 lines, 9 differ (m3), plus 305 STEP-file and 217 frustum lines, 0 differ. At 1e-6: 2,535 lines, 3 differ. At 1.37e-12: 2,168 lines, 2 differ; its STEP-file set was cut off by a time limit at 244 of 305. **Offsets were compared at 1e-9 only in full**; the final sets at the other two ε left them out, along with the `wide` and `cone2` booleans.
- **Margins** of every `decide`, hashed by predicate, in the sets above that finished (m2).
- **The oracle** of C3: 194,405 lines.
- **A held build** (revolve mints at a circle). As it is, every revolved cone refuses to build, at the listed pcurve images. With those two images corrected, two corpora (2,276 and 1,201 cases) gave no wrong volume that was not a difference in the random draw, and refused at listed readers. mesh's fast set: 489 of 489 with the switch off, 17 of 489 red with it on. About 12 are `CertificateExceeded` at infinity (`cert_cone`, listed), and some are pcurve residuals (listed). Two, `lift_probes::a_lift_runs_along_the_apex_row_through_the_faces_turn` and `trimmed`'s `a_split_seams_close_points_are_a_run_on_each_ray`, were **not traced to a cause**: correcting `Chart::poles` turned neither green.
- **Mutants**: 15 and a control, over 1,714 tests of geom and geom-brep; the survivors again over the 35 rows of `cone_at_a_circle_rows` and `closed_image_rows`.

Not run: **topo's and geom-brep's fast sets on the held build**, which the brief suggested. geom-brep revolves nothing; topo's was left for its cost, so C6's list of misses may not be whole.

Only read: C4, m5, m6, M2b, `Dual`, and the diff in topo, geom-brep, sweep and props.

## Rows worth keeping

The example behind M1 and M2, as it ran. Each print is an assertion for the fix pass to make.

```rust
let f = Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x());
let s = ConeSlope::fixture(1.0f64);
let circle = Surface::Cone(Cone::at_circle(f, Radius::fixture(1.0, Tol::witness()), s));
let apex = Surface::Cone(Cone::at_apex(f, s));

// M2a: the chart's point at the pole's v has to be the pole.
let (p, v) = topo::chart::Chart::of(&circle).unwrap().poles()[0];
println!("{p:?} at v = {v}; chart: {:?}", circle.eval(0.0, v));

// M1: these two cones are not one.
for (a, b) in [(&apex, &circle), (&circle, &apex)] {
    let SurfacePairing::Analytic(d) = a.paired_with(b) else { panic!() };
    let same = d
        .pairs()
        .all(|(_, x, y)| x.scalars().zip(y.scalars()).all(|(p, q)| p == q));
    println!("bit-identical: {same}");
}

// M2c: the seam that mint_band's call makes has to lie on the wall.
let p = geom::pole_form::cone_generator(f.motion(), s).eval(0.5);
println!("{:e}", geom_brep::implicit::cone_elevation(circle.cone().unwrap(), None, p));
```

m1, as it ran on both trees (main spells the variant with its fields):

```rust
let o = Point3::new(0.0, 0.0, 0.0);
let s = Surface::Cone(Cone::at_apex(
    Frame::new(o, -Vec3::unit_z(), Vec3::unit_x()),
    ConeSlope::fixture(1.0f64),
));
let p = Point3::new(1.0, 1.0, 0.0);
// main: +0.7071, -0.7071; head: -0.7071, +0.7071
println!("{} {}", s.foot(p).unwrap().z, geom_brep::implicit::implicit_gradient(&s, p).z);
```
