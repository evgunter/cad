//! **NEVER MERGE: the review rows of PR 10183** (a section edge takes the
//! line its planes determine). Each says at its doc whether it is red or
//! green at `a51acf648`, and with a section edge minted as a chord.

#![allow(clippy::unwrap_used)]

use geom_core::{Interval, ParamSymbol, Point3, Real, Sym, SymBudget, SymRules, Tol, Vec3};
use topo::test_support::{
    FaceGeometry, brick, describe_as_intersections, finished, prism_ops, split_plane,
};
use topo::{AtRestBody, Body};

type Boxed = Sym<Interval>;

/// A brick `[0, 1] × [0, width] × [−1, 0]`, turned about y by `turn` and
/// stretched along x by `stretch`, cut by the plane through
/// `(0.45, 0, −0.2)` leaned by `lean`: the split's refusal, if it refuses.
fn cut_over(width: f64, lean: f64, half: f64, turns: bool) -> Option<String> {
    let tol = Tol::witness();
    let k = Boxed::from_f64;
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (out, _) = geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
        let t = Boxed::param_over(
            ParamSymbol::new(0xe7),
            Interval::from_bounds(-half, half),
            -half,
            half,
        );
        let (s, c, stretch) = if turns {
            ((k(0.4) + t).sin(), (k(0.4) + t).cos(), k(1.0))
        } else {
            (k(0.0), k(1.0), k(1.0) + t)
        };
        let mut body = Body::<Boxed>::new();
        prism_ops(
            &mut body,
            &[(0.0, 0.0), (1.0, 0.0), (1.0, width), (0.0, width)],
            (-1.0, 0.0),
            |x, y, z| {
                let (x, z) = (k(x) * stretch, k(z));
                Point3::new(x * c - z * s, k(y), x * s + z * c)
            },
            FaceGeometry::Certified,
            tol,
        );
        describe_as_intersections(&mut body, tol);
        let body = finished("the brick", body, tol);
        let plane = split_plane(
            Point3::new(k(0.45), k(0.0), k(-0.2)),
            Vec3::new(k(lean).sin(), k(0.0), k(lean).cos()),
            tol,
        );
        topo::split(&body, &plane, tol)
            .err()
            .map(|e| format!("{e:?}"))
    });
    out
}

/// **A brick whose turn is the parameter splits over the box its chords
/// split over.** Ten metres wide, turned by `0.4 ± 1e-6`, the plane fixed.
/// RED at `a51acf648`: the planes' line is taken and its certificate then
/// escalates at `EndpointEnd` on `[0, 1.23e-9]`. Green with chords.
#[test]
fn a_brick_turned_by_a_parameter_splits_over_the_box() {
    assert_eq!(cut_over(10.0, 0.3, 1e-6, true), None);
}

/// **So does one whose length is**, no plane of it turning at any member:
/// fifty metres wide, `1 ± 1e-6` long. RED at `a51acf648`, green with
/// chords.
#[test]
fn a_brick_lengthened_by_a_parameter_splits_over_the_box() {
    assert_eq!(cut_over(50.0, 1.0, 1e-6, false), None);
}

const TURN: f64 = 0.3;
const OUT: Vec3<f64> = Vec3::new(500.1, 300.7, 200.3);

fn far(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let turn = geom_core::RigidMotion::rotation(geom_core::UnitVec3::exact_z(), TURN).unwrap();
    let out = geom_core::RigidMotion::translation(OUT).unwrap();
    let body = topo::transform_rigid(&brick::<f64>(x, y, z, tol), &turn).unwrap();
    finished("far", topo::transform_rigid(&body, &out).unwrap(), tol)
}

/// The most a seam edge at height `z` turns from the brick's axes.
fn turned(body: &Body<f64>, z: f64) -> f64 {
    let (sin, cos) = TURN.sin_cos();
    let axes = [Vec3::new(cos, sin, 0.0), Vec3::new(-sin, cos, 0.0)];
    let mut most = 0.0_f64;
    for (_, edge) in body.edges() {
        let curve = body
            .get_curve_geom(edge.curve)
            .unwrap()
            .certified()
            .unwrap();
        let (t0, t1) = curve.params();
        if [t0, t1]
            .iter()
            .all(|&t| (curve.carrier().eval(t).z - z).abs() < 1e-9)
        {
            let dir = curve.carrier().as_line().unwrap().dir.get();
            let off = axes.map(|a| a.cross(dir).norm());
            most = most.max(off[0].min(off[1]));
        }
    }
    most
}

/// **Every operation's seam, either operand first, lies along its planes'
/// lines.** Green at `a51acf648`. Red with operand A's chord drawn between
/// its ends (`JoinLane::Planar(None)` for `sa` in `bool_connect`), in all
/// six. GREEN with operand B's drawn so: the result keeps A's copy of each
/// seam edge, so no row that reads a result can hold B's mint, this one and
/// `a_booleans_seam_edges_lie_along_their_planes_lines` alike.
#[test]
fn every_operations_seam_lies_along_its_planes_lines_either_way_round() {
    let tol = Tol::witness();
    let sliver = far((0.0, 1e-3), (0.0, 1.0), (0.0, 1.0));
    let block = far((-1.0, 1.0), (-1.0, 2.0), (0.625, 2.0));
    let mut bad = Vec::new();
    for (order, a, b) in [
        ("sliver first", &sliver, &block),
        ("block first", &block, &sliver),
    ] {
        for (op, out) in [
            ("union", topo::union(a, b, tol)),
            ("intersect", topo::intersect(a, b, tol)),
            ("subtract", topo::subtract(a, b, tol)),
        ] {
            let out = out.unwrap();
            let turn = turned(&out.body().unwrap().body, OUT.z + 0.625);
            if turn >= 1e-14 {
                bad.push(format!("{op}, {order}: {turn:e}"));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Two grids over boxes, one line a case, for a run with each line.
#[test]
fn zz_grid() {
    let short = |e: Option<String>| e.map_or("ok".to_string(), |e| {
        let at = e.find("check:").or(e.find("predicate:")).unwrap_or(0);
        e[at..].chars().take(110).collect::<String>().replace('\n', " ")
    });
    for turns in [true, false] {
        for width in [0.1, 1.0, 3.0, 10.0, 50.0] {
            for lean in [0.05, 0.3, 0.6, 1.0] {
                for half in [1e-7, 1e-6, 1e-5, 1e-4] {
                    println!("GRID split {turns} {width} {lean} {half:e} | {}", short(cut_over(width, lean, half, turns)));
                }
            }
        }
    }
    for width in [0.1, 1.0, 10.0, 50.0] {
        for lean in [0.05, 0.3, 1.0] {
            for half in [1e-7, 1e-6, 1e-5, 1e-4] {
                println!("GRID bool {width} {lean} {half:e} | {}", short(notch_over(width, lean, half)));
            }
        }
    }
}

/// A brick turned by `0.4 + t` about y, less a fixed block turned by
/// `lean` whose bottom crosses it.
fn notch_over(width: f64, lean: f64, half: f64) -> Option<String> {
    let tol = Tol::witness();
    let k = Boxed::from_f64;
    let budget = SymBudget { max_terms: 4096, max_degree: 128 };
    geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
        let t = Boxed::param_over(ParamSymbol::new(0xe7), Interval::from_bounds(-half, half), -half, half);
        let turned = |(s, c): (Boxed, Boxed), x: (f64, f64), y: (f64, f64), z: (f64, f64), at: (f64, f64)| {
            let mut body = Body::<Boxed>::new();
            prism_ops(
                &mut body,
                &[(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)],
                z,
                |x, y, z| {
                    let (x, z) = (k(x), k(z));
                    Point3::new(x * c - z * s + k(at.0), k(y), x * s + z * c + k(at.1))
                },
                FaceGeometry::Certified,
                tol,
            );
            describe_as_intersections(&mut body, tol);
            finished("a block", body, tol)
        };
        let a = turned(((k(0.4) + t).sin(), (k(0.4) + t).cos()), (0.0, 1.0), (0.0, width), (-1.0, 0.0), (0.0, 0.0));
        let b = turned((k(-lean).sin(), k(-lean).cos()), (-5.0, 5.0), (-1.0, width + 1.0), (0.0, 5.0), (0.45, -0.2));
        topo::subtract(&a, &b, tol).err().map(|e| format!("{e:?}"))
    })
    .0
}
