//! **The cap-rim dihedral is transverse at the shipped K** — the
//! executable form of the bound `extrude`'s two direction gates put on
//! the cap–wall wedge, and of what happens below it.
//!
//! Every cap is a plane of normal `±n`, `n` the sketch plane's. Where
//! the profile holds an arc, `extrude` admits only a vector `w`
//! trilean-parallel to `n` (a definite in-plane component is
//! `ObliqueExtrusion`, an in-band one escalates), and an arc leg's wall
//! is a cylinder ruled in `n` exactly, so its dihedral with a cap is a
//! right angle. A line leg's wall is a plane ruled in `w`, which an
//! all-line profile leans as far as the vector does. The wedge is levered at the faces'
//! extent (`topo::wedge_reach`), at least the wall's distance to its
//! far rim, and that distance times the dihedral's sine is the
//! extrusion's height, which the gate decides past `K·ε`: so
//! `classify_dihedral` decides a corner at every rim and every K,
//! and the last row measures that end to end on both sides of the
//! crossover `K* = √φ` below which a rim levered at its own length
//! would read smooth.
//!
//! Each row builds a body through the public door and reads BOTH
//! instruments at every cap rim: the description the arm actually
//! stored (`Intersection` iff the transverse arm ran) and
//! `classify_dihedral` re-run on the arm's own inputs (the certified
//! carrier's mid-parameter witness, the faces' extent as the meter).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::cap_rims::{chart_counts, description, face_across, face_edges};
use geom_brep::{
    DihedralClass, EdgeDescription, MustCarryVerdict, classify_dihedral, must_carry_over_edge,
};
use geom_core::{Band, Point2, Tol, Vec3};
use profile::{
    Profile, ProfileLoop, RawLoop, SketchPlane, ValidatedProfile, test_support::bulge_loop,
};
use sweep::ExtrudeSide;
use sweep::test_support::sketch_from_axes;
use sweep::{ExtrudeError, Extruded, Extrusion, extrude};
use topo::{Body, EdgeKey, FaceKey};

fn validated(plane: SketchPlane<f64>, loops: Vec<ProfileLoop<f64>>) -> ValidatedProfile<f64> {
    Profile::new(plane, loops).validate(Tol::witness()).unwrap()
}

/// One cap rim's inputs as `upgrade_rim` reads them: the cap and wall
/// surfaces, the certified carrier, its interval, the mid-parameter
/// witness and the faces' extent.
struct RimInputs {
    s_cap: geom::Surface<f64>,
    s_wall: geom::Surface<f64>,
    carrier: geom::Curve3<f64>,
    t0: f64,
    t1: f64,
    witness: geom_core::Point3<f64>,
    extent: geom_core::Lever<f64>,
}

fn rim_inputs(body: &Body<f64>, cap: FaceKey, edge: EdgeKey) -> RimInputs {
    let wall = face_across(body, edge, cap);
    let s_cap = body.face_surface(cap).unwrap().clone();
    let s_wall = body.face_surface(wall).unwrap().clone();
    let curve = body
        .get_curve_geom(body.get_edge(edge).unwrap().curve)
        .unwrap()
        .certified()
        .unwrap()
        .clone();
    let (t0, t1) = curve.params();
    let witness = curve.carrier().eval(t0 + (t1 - t0) * 0.5);
    let band = Band::linear(Tol::witness()).unwrap();
    let extent = topo::test_support::reach_below(body, edge, band).expect("a certified rim");
    RimInputs {
        s_cap,
        s_wall,
        carrier: curve.carrier().clone(),
        t0,
        t1,
        witness,
        extent,
    }
}

/// The classifier's verdict at one cap rim, on the arm's own inputs.
fn verdict(body: &Body<f64>, cap: FaceKey, edge: EdgeKey) -> Result<DihedralClass, String> {
    let band = Band::linear(Tol::witness()).unwrap();
    let r = rim_inputs(body, cap, edge);
    classify_dihedral(
        &r.s_cap,
        &r.s_wall,
        r.witness,
        geom_brep::ReachBounds::exact(r.extent),
        band,
    )
    .map(|d| d.class())
    .map_err(|e| format!("{e:?}"))
}

/// The must-carry rule's verdict over one cap rim, on the arm's own
/// inputs — what the smooth arm stores by.
fn rule_verdict(body: &Body<f64>, cap: FaceKey, edge: EdgeKey) -> MustCarryVerdict {
    let band = Band::linear(Tol::witness()).unwrap();
    let r = rim_inputs(body, cap, edge);
    must_carry_over_edge(
        &r.s_cap,
        &r.s_wall,
        &r.carrier,
        r.t0,
        r.t1,
        geom_brep::ReachBounds::exact(r.extent),
        band,
    )
}

/// Asserts that every cap rim of `built` reached the transverse arm —
/// by the stored description, and by the classifier re-run on the
/// arm's inputs.
fn assert_every_cap_rim_transverse(name: &str, built: &Extruded<f64>) {
    let body = &built.body;
    let mut rims = 0usize;
    for cap in [built.bottom, built.top] {
        for edge in face_edges(body, cap) {
            rims += 1;
            let desc = description(body, edge);
            assert!(
                matches!(desc, EdgeDescription::Intersection { .. }),
                "{name}: cap rim {edge:?} did not take the transverse arm: {desc:?}",
            );
            assert_eq!(
                verdict(body, cap, edge),
                Ok(DihedralClass::Transverse),
                "{name}: cap rim {edge:?} classified non-transversely",
            );
        }
    }
    assert!(rims >= 2, "{name}: no cap rims were read");
}

fn square() -> ProfileLoop<f64> {
    ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(2.0, 0.0),
        Point2::new(2.0, 2.0),
        Point2::new(0.0, 2.0),
    ])
}

/// The 6-vertex all-line L: a concave corner among convex ones.
fn l_loop() -> ProfileLoop<f64> {
    ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(2.0, 0.0),
        Point2::new(2.0, 1.0),
        Point2::new(1.0, 1.0),
        Point2::new(1.0, 2.0),
        Point2::new(0.0, 2.0),
    ])
}

/// A circle as two semicircular arcs — one cylinder wall, two
/// near-closed rim arcs whose chord is a diameter.
fn circle_loop(cx: f64, cy: f64, r: f64) -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(cx - r, cy), 1.0),
        (Point2::new(cx + r, cy), 1.0),
    ])
}

/// An obround: two lines closed by two semicircular arcs, every join
/// tangent-continuous — the profile whose STRUT joins are smooth, so
/// its walls meet the caps as a cylinder-plane pair and a plane-plane
/// pair at the same rim.
fn obround_loop() -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(-1.0, -0.5), 0.0),
        (Point2::new(1.0, -0.5), 1.0),
        (Point2::new(1.0, 0.5), 0.0),
        (Point2::new(-1.0, 0.5), 1.0),
    ])
}

/// A rounded-corner square: line legs joined by quarter-arc fillets,
/// every join tangent-continuous.
fn stadium_corners_loop() -> ProfileLoop<f64> {
    let q = (core::f64::consts::FRAC_PI_4 / 2.0).tan();
    bulge_loop(vec![
        (Point2::new(-1.0, -2.0), 0.0),
        (Point2::new(1.0, -2.0), q),
        (Point2::new(2.0, -1.0), 0.0),
        (Point2::new(2.0, 1.0), q),
        (Point2::new(1.0, 2.0), 0.0),
        (Point2::new(-1.0, 2.0), q),
        (Point2::new(-2.0, 1.0), 0.0),
        (Point2::new(-2.0, -1.0), q),
    ])
}

/// A concave arc leg (negative bulge): the wall cylinder's material is
/// OUTSIDE the carrier, so the wall face carries sense `false`.
fn concave_arc_loop() -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(0.0, 0.0), 0.0),
        (Point2::new(3.0, 0.0), 0.0),
        (Point2::new(3.0, 2.0), 0.0),
        (Point2::new(0.0, 2.0), -0.4),
    ])
}

#[test]
fn every_extruded_cap_rim_is_transverse() {
    let tol = Tol::witness();
    let plane = SketchPlane::xy();

    // Straight extrusions over every profile leg kind, in both
    // directions and through both doors.
    let rows: Vec<(&str, ValidatedProfile<f64>, Extrusion<f64>)> = vec![
        (
            "square/along",
            validated(plane, vec![square()]),
            Extrusion::Distance {
                depth: 1.0,
                side: ExtrudeSide::Along,
            },
        ),
        (
            "square/against",
            validated(plane, vec![square()]),
            Extrusion::Distance {
                depth: 1.0,
                side: ExtrudeSide::Against,
            },
        ),
        (
            "square/vector",
            validated(plane, vec![square()]),
            Extrusion::Vector(Vec3::new(0.0, 0.0, 3.0)),
        ),
        (
            "L (concave corner)",
            validated(plane, vec![l_loop()]),
            Extrusion::Distance {
                depth: 0.75,
                side: ExtrudeSide::Along,
            },
        ),
        (
            "circle (two semicircle arcs)",
            validated(plane, vec![circle_loop(0.0, 0.0, 1.5)]),
            Extrusion::Distance {
                depth: 2.0,
                side: ExtrudeSide::Along,
            },
        ),
        (
            "obround (tangent line-arc joins)",
            validated(plane, vec![obround_loop()]),
            Extrusion::Distance {
                depth: 1.0,
                side: ExtrudeSide::Along,
            },
        ),
        (
            "rounded square (quarter-arc fillets)",
            validated(plane, vec![stadium_corners_loop()]),
            Extrusion::Distance {
                depth: 0.5,
                side: ExtrudeSide::Along,
            },
        ),
        (
            "concave arc leg",
            validated(plane, vec![concave_arc_loop()]),
            Extrusion::Distance {
                depth: 1.25,
                side: ExtrudeSide::Along,
            },
        ),
        (
            "holed (square with a circular ring)",
            validated(plane, vec![square(), circle_loop(1.0, 1.0, 0.5)]),
            Extrusion::Distance {
                depth: 1.0,
                side: ExtrudeSide::Along,
            },
        ),
        (
            // A tilted sketch plane moves the whole configuration
            // rigidly; the relation the arm rests on is a relation
            // between the cap and the walls, not to world z.
            "tilted sketch plane",
            validated(
                sketch_from_axes(
                    geom_core::Point3::new(0.3, -0.2, 0.7),
                    Vec3::new(1.0, 1.0, 0.0),
                    Vec3::new(-1.0, 1.0, 2.0),
                    Tol::witness(),
                ),
                vec![obround_loop()],
            ),
            Extrusion::Distance {
                depth: 1.0,
                side: ExtrudeSide::Along,
            },
        ),
        (
            // The direction gates admit an in-plane component up to
            // the coincidence threshold against a normal component at
            // the escalation one, so the WORST tilt any admitted
            // extrusion can give the walls is 1/K — independent of ε.
            // This row pairs that worst tilt with a COMFORTABLE lever
            // arm (a 2 m square), which is not the worst admitted
            // BODY: the wedge margin is `sin θ · arm`, so the tight
            // case pairs the worst tilt with the shortest admitted rim
            // — `review_fillet_h6_r1_probes` and
            // `review_fillet_h6_r2_probes` carry those, and they do
            // NOT all land transverse. Kept because it isolates the
            // tilt from the arm.
            "worst admitted tilt, comfortable arm (in-plane eps, height K*eps)",
            validated(plane, vec![square()]),
            Extrusion::Vector(Vec3::new(tol.eps(), 0.0, tol.k() * tol.eps())),
        ),
        (
            "admitted obliquity at unit height",
            validated(plane, vec![square()]),
            Extrusion::Vector(Vec3::new(tol.eps(), 0.0, 1.0)),
        ),
        (
            "a far lean at a height of 2K*eps",
            validated(plane, vec![square()]),
            Extrusion::Vector(Vec3::new(1.0, 0.0, 2.0 * tol.k() * tol.eps())),
        ),
        (
            "a far lean at unit height",
            validated(plane, vec![square()]),
            Extrusion::Vector(Vec3::new(-2.0, 1.5, 1.0)),
        ),
        (
            // A wall cylinder whose radius is four decades above ε —
            // and, at the tightest ε row, eight below the extrusion;
            // at ε = 1e-6 the same ratio puts it at 1e-2, two below.
            // What the row fixes is the distance from the GATE, not
            // from the extrusion: the folded lever arm is the radius,
            // not the chord, and the wedge margin survives it. Scaled
            // off the run's ε, or the row is a segment the profile
            // door refuses at a loose tolerance rather than the
            // small-arm case it is written for.
            "tiny-radius arc leg (r = 1e4 eps)",
            validated(plane, vec![circle_loop(0.0, 0.0, 1e4 * tol.eps())]),
            Extrusion::Distance {
                depth: 1.0,
                side: ExtrudeSide::Along,
            },
        ),
        (
            // A near-closed arc rim, whose CHORD collapses: the meter
            // is the faces' extent, the cap's diameter.
            "near-closed single arc rim",
            validated(
                plane,
                vec![bulge_loop(vec![
                    (Point2::new(-1e4 * tol.eps(), 0.0), 100.0),
                    (Point2::new(1e4 * tol.eps(), 0.0), 0.0),
                ])],
            ),
            Extrusion::Distance {
                depth: 1.0,
                side: ExtrudeSide::Along,
            },
        ),
    ];

    for (name, profile, extrusion) in rows {
        let built = extrude(&profile, extrusion, tol).expect("the row's profile extrudes");
        assert_every_cap_rim_transverse(name, &built);
    }
}

/// The direction gates are what bound the cap–wall wedge, so their
/// refusals are asserted beside the rows that rest on them: under a
/// profile that holds an arc a definite in-plane component is
/// `ObliqueExtrusion` and an in-band one escalates typed under its own
/// predicate, and a sliver height escalates under the other. Neither builds a body, so neither reaches the rim upgrade.
#[test]
fn the_direction_gates_refuse_before_the_arm() {
    let tol = Tol::witness();
    let profile = || validated(SketchPlane::xy(), vec![obround_loop()]);
    let err = extrude(&profile(), Extrusion::Vector(Vec3::new(0.5, 0.0, 1.0)), tol)
        .expect_err("a definitely oblique extrusion vector is refused");
    assert!(
        matches!(err, ExtrudeError::ObliqueExtrusion),
        "expected the oblique refusal, got {err:?}",
    );

    let err = extrude(
        &profile(),
        Extrusion::Vector(Vec3::new(5.0 * tol.eps(), 0.0, 1.0)),
        tol,
    )
    .expect_err("an in-band in-plane component escalates");
    assert!(
        matches!(
            &err,
            ExtrudeError::ExtrusionEscalated { source }
                if source.predicate == Some(sweep::ExtrusionRead::Obliquity.erased())
        ),
        "expected the obliquity escalation, got {err:?}",
    );

    let err = extrude(
        &profile(),
        Extrusion::Distance {
            depth: 5.0 * tol.eps(),
            side: ExtrudeSide::Along,
        },
        tol,
    )
    .expect_err("a sliver height escalates");
    assert!(
        matches!(
            &err,
            ExtrudeError::ExtrusionEscalated { source }
                if source.predicate == Some(sweep::ExtrusionRead::NormalComponent.erased())
        ),
        "expected the normal-component escalation, got {err:?}",
    );
}

/// **Only a LINE leg's wall carries the admitted tilt** — the premise
/// `upgrade_rim`'s smooth arm states for which pairs can reach it.
/// Under a tilted admitted `w`, a line leg's wall is the plane through
/// its quad swept along `w`, so its normal leans off the cap by the
/// tilt; an arc leg's wall is a cylinder whose axis is the sketch
/// normal `n` EXACTLY, not `w`, so its normal is perpendicular to the
/// cap at every rim point and the cap–cylinder pair never reads smooth
/// at any K. The obround carries both kinds, and the tilt runs ACROSS
/// its straight legs so their walls do lean.
///
/// The tilt is half the worst the gates admit, at unit height: at the
/// full `ε` in-plane the obround's arc walls do not build at all
/// (`work/lathe/extrude-arc-walls-are-ruled-in-n-not-w.md`).
#[test]
fn only_line_walls_carry_the_admitted_tilt() {
    let tol = Tol::witness();
    let n = Vec3::new(0.0, 0.0, 1.0);
    let w = Vec3::new(0.0, 0.5 * tol.eps(), 1.0);
    let built = extrude(
        &validated(SketchPlane::xy(), vec![obround_loop()]),
        Extrusion::Vector(w),
        tol,
    )
    .expect("an admitted tilt extrudes");
    let (mut cylinders, mut tilted_planes) = (0usize, 0usize);
    for &face in built.side_faces().iter().flatten() {
        let surface = built.body.face_surface(face).unwrap();
        match surface {
            geom::Surface::Cylinder { frame, .. } => {
                let axis = frame.axis();
                cylinders += 1;
                assert!(
                    axis.cross(n).norm() == 0.0,
                    "an arc leg's wall must be ruled in the sketch normal, not in w: \
                     axis {axis:?}",
                );
            }
            geom::Surface::Plane { frame, .. } => {
                let normal = frame.axis();
                tilted_planes += usize::from(normal.dot(n) != 0.0);
            }
            other => panic!("unexpected side-wall surface {other:?}"),
        }
    }
    assert_eq!(cylinders, 2, "the obround has two arc legs");
    assert_eq!(
        tilted_planes, 2,
        "both straight legs' walls must lean with the admitted tilt, or the row \
         does not exercise the contrast",
    );
    assert_every_cap_rim_transverse("obround under an admitted tilt", &built);
}

// ---------------------------------------------------------------------
// The arm on both sides of the crossover: unreachable.
// ---------------------------------------------------------------------

/// The rectangle whose SHORT rim is the lever arm, extruded by the
/// worst vector both direction gates admit: in-plane exactly ε against
/// a height of exactly `K·ε`. Every quantity is at a threshold the
/// doors call definite — nothing here is degenerate or in band.
///
/// Printed rather than asserted, because the caller re-execs this
/// binary with `CAD_AMBIGUITY_K` set and reads the lines back: K
/// commits to a process-global `OnceLock` on first read, so a row that
/// wants a different K wants a different process. (The re-exec keeps
/// this in the crate's ONE test binary — `tests/all.rs` aggregates
/// every suite, and an extra target costs codegen and a link. Same
/// pattern as `geom_core`'s `ambiguity_k_env`.)
#[test]
#[ignore]
fn print_the_arm_at_a_small_k() {
    let tol = Tol::witness();
    let (eps, k) = (tol.eps(), tol.k());
    println!("KPROBE k={k}");
    let w = Vec3::new(eps, 0.0, k * eps);
    // The short rim's arm, in units of the smallest the profile door
    // admits. Which regime a given `f` lands in is K-dependent (the
    // wedge margin is `f · K · sin θ` against a band of [ε, K·ε]), so
    // the caller picks it per side of the crossover.
    let f: f64 = std::env::var("H6_ARM_FACTOR")
        .expect("H6_ARM_FACTOR")
        .parse()
        .expect("a float");
    let short = f * k * eps;
    let profile = validated(
        SketchPlane::xy(),
        vec![ProfileLoop::polygon([
            Point2::new(0.0, 0.0),
            Point2::new(2.0, 0.0),
            Point2::new(2.0, short),
            Point2::new(0.0, short),
        ])],
    );
    match extrude(&profile, Extrusion::Vector(w), tol) {
        Ok(built) => {
            println!("KPROBE extrude=Ok");
            // How many cap rims kept the conventional description,
            // how many of them are the cap–wall pair, and how many name
            // a chart instead.
            let (conventional, pair, chart) = chart_counts(&built);
            println!("KPROBE non_intersection_rims={conventional}");
            println!("KPROBE pair_rims={pair}");
            println!("KPROBE chart_rims={chart}");
            // The rule re-read on each rim that kept the conventional
            // description: it reads these plane pairs under-determined,
            // the premise the smooth arm's comment states. This pins
            // the rule's answer on them, not that the arm asks it.
            let mut under_determined = 0usize;
            for cap in [built.bottom, built.top] {
                for edge in face_edges(&built.body, cap) {
                    if matches!(
                        description(&built.body, edge),
                        EdgeDescription::Intersection { .. }
                    ) {
                        continue;
                    }
                    let rule = rule_verdict(&built.body, cap, edge);
                    println!("KPROBE rim_rule={rule:?}");
                    under_determined += usize::from(rule == MustCarryVerdict::UnderDetermined);
                }
            }
            println!("KPROBE rule_under_determined_rims={under_determined}");
            match topo::validate_geometric(&built.body, tol) {
                Ok(()) => println!("KPROBE tier3=Ok"),
                Err(errs) => {
                    println!("KPROBE tier3=Err n={}", errs.len());
                    for e in &errs {
                        println!("KPROBE tier3_error={e:?}");
                    }
                }
            }
        }
        Err(e) => println!("KPROBE extrude=Err {e:?}"),
    }
}

/// Runs [`print_the_arm_at_a_small_k`] in a child process at a K on
/// each side of the crossover and reads the outcome back.
fn at_k(k: &str, arm_factor: &str) -> String {
    let exe = std::env::current_exe().expect("this test binary's own path");
    // Name the probe by MODULE PATH: `tests/all.rs` aggregates every
    // suite into one binary, so libtest sees it as
    // `<this_module>::print_the_arm_at_a_small_k`. Stripping the crate
    // name yields the right filter in the aggregated layout AND in a
    // standalone one (where `module_path!()` has no `::`).
    let probe = match module_path!().split_once("::") {
        Some((_, m)) => format!("{m}::print_the_arm_at_a_small_k"),
        None => "print_the_arm_at_a_small_k".to_string(),
    };
    let out = std::process::Command::new(&exe)
        .args([probe.as_str(), "--ignored", "--exact", "--nocapture"])
        .env("CAD_AMBIGUITY_K", k)
        .env("H6_ARM_FACTOR", arm_factor)
        .output()
        .expect("the re-exec runs");
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        text.contains(&format!("KPROBE k={k}")),
        "K = {k} did not reach the child process:\n{text}",
    );
    text
}

/// **The `Smooth` arm is unreachable on both sides of the crossover.**
///
/// The gates bound the cap–wall tilt by `sin θ ≥ K/√(K² + 1)` against
/// a `Smooth` ceiling of `1/K`; levered at a rim's own length they
/// close at `K⁴ = K² + 1`, the crossover `K* = √φ ≈ 1.272`, below which
/// the shortest admitted rim under the worst admitted tilt read smooth.
/// Levered at the faces' extent, at least the wall's distance to its
/// far rim, the wedge is at least the extrusion's height, which the
/// gate decides past `K·ε`: at K = 3 and at K = 1.1 alike this body —
/// the worst admitted tilt on the shortest admitted arm — builds with
/// every cap rim `Intersection` and is valid at rest.
#[test]
fn the_cap_rim_arm_is_unreachable_on_both_sides_of_the_crossover() {
    for (k, f) in [("3", "1.5"), ("1.1", "1.002")] {
        let out = at_k(k, f);
        for line in [
            "KPROBE extrude=Ok",
            "KPROBE non_intersection_rims=0",
            "KPROBE tier3=Ok",
        ] {
            assert!(out.contains(line), "K = {k}: {line}:\n{out}");
        }
    }
}
