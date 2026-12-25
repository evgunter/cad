//! A review probe: what the operations make of two solids at rest.
//! Run on two trees and compare.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use core::f64::consts::SQRT_2;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::test_support::{extruded, sketch_at};
use topo::{
    Assembled, Body, BooleanOp, BooleanResult, Built, Cell, Cited, Cites, Contact, ContactRecords,
    SweepStrategy,
};
type L = Vec<(f64, f64, f64)>;
fn tol() -> Tol {
    Tol::witness()
}
fn solid(l: &L, z0: f64, h: f64) -> Body<f64> {
    let l = l.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect();
    extruded(sketch_at(z0), vec![bulge_loop(l)], h, tol())
}
fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> L {
    vec![(x0, y0, 0.0), (x1, y0, 0.0), (x1, y1, 0.0), (x0, y1, 0.0)]
}
fn circ(x: f64, y: f64, r: f64) -> L {
    let b = (core::f64::consts::PI / 6.0).tan();
    (0..3)
        .map(|i| {
            let t = 0.3 + core::f64::consts::TAU * f64::from(i) / 3.0;
            (x + r * t.cos(), y + r * t.sin(), b)
        })
        .collect()
}
fn seat_faces(b: &Body<f64>, z: f64) -> usize {
    b.faces()
        .filter(|&(f, _)| {
            matches!(b.face_surface(f), Ok(geom::Surface::Plane { frame, .. })
                if (frame.origin().z - z).abs() < 1e-9 && frame.axis().z.abs() > 0.5)
        })
        .count()
}
fn gate(b: &Body<f64>, r: &ContactRecords) -> String {
    match topo::validate_pseudomanifold(b, r, tol()) {
        Ok(()) => "clean".into(),
        Err(e) => {
            let s: Vec<String> = e
                .iter()
                .map(|e| format!("{e:?}").chars().take(60).collect())
                .collect();
            format!("{} left, first {:?}", e.len(), s.first())
        }
    }
}
fn op(what: &str, op: BooleanOp, a: &topo::AtRestBody<f64>, b: &topo::AtRestBody<f64>, z: f64) {
    match topo::boolean_op_with(op, a, b, SweepStrategy::Realized, tol()) {
        Ok(BooleanResult::Body(r)) => println!(
            "{what}: built, solids {} faces {} on the seat's plane {} bar {:?} ff {} rows {}; gate {}",
            r.body.solids().count(),
            r.body.faces().count(),
            seat_faces(&r.body, z),
            r.body.bar(),
            r.body.records().face_face().count(),
            r.body.records().rows().len(),
            gate(&r.body, r.body.records()),
        ),
        Ok(BooleanResult::Empty) => println!("{what}: empty"),
        Err(e) => println!(
            "{what}: refused {:?}: {}",
            e.kind(),
            e.to_string().chars().take(160).collect::<String>()
        ),
    }
}
fn main() {
    println!("eps {:e}", tol().eps());
    let finish = |b| topo::finish(Built::of(b), tol()).unwrap();
    // 1. The three arc tools, joined away from the seat.
    let u = finish(solid(
        &vec![
            (4.5, -0.5, 0.0),
            (5.5, -0.5, 0.0),
            (5.5, 5.5, 0.0),
            (-0.5, 5.5, 0.0),
            (-0.5, 4.5, 0.0),
            (4.5, 4.5, 0.0),
        ],
        0.5,
        1.0,
    ));
    let slab = finish(solid(&rect(-2.0, -2.0, 12.0, 11.0), 0.5, 1.0));
    let seats: [(&str, L, L); 4] = [
        (
            "square",
            rect(0.0, 0.0, 10.0, 1.0),
            rect(0.0, 0.0, 1.0, 9.0),
        ),
        (
            "far ends round",
            vec![
                (0.0, 0.0, 0.0),
                (10.0, 0.0, 1.0),
                (10.0, 1.0, 0.0),
                (0.0, 1.0, 0.0),
            ],
            vec![
                (0.0, 0.0, 0.0),
                (1.0, 0.0, 0.0),
                (1.0, 9.0, 1.0),
                (0.0, 9.0, 0.0),
            ],
        ),
        (
            "near ends round",
            vec![
                (0.0, 0.0, 0.0),
                (10.0, 0.0, 0.0),
                (10.0, 1.0, 0.0),
                (0.0, 1.0, 1.0),
            ],
            vec![
                (0.0, 0.0, 1.0),
                (1.0, 0.0, 0.0),
                (1.0, 9.0, 0.0),
                (0.0, 9.0, 0.0),
            ],
        ),
        (
            "one round corner",
            rect(0.0, 0.0, 10.0, 1.0),
            vec![
                (0.5, 0.0, 0.0),
                (1.0, 0.0, 0.0),
                (1.0, 9.0, 0.0),
                (0.0, 9.0, 0.0),
                (0.0, 0.5, SQRT_2 - 1.0),
            ],
        ),
    ];
    for (what, a, b) in &seats {
        let mut t = solid(a, 0.0, 1.0);
        topo::graft_disjoint_all_keyed(&mut t, &solid(b, 1.0, 1.0)).unwrap();
        let done = topo::finish_assembled(Assembled::of_solids(t), tol()).unwrap();
        println!(
            "{what}: bars finish with {} findings, bar {:?}",
            done.findings.len(),
            done.body.bar()
        );
        op(
            &format!("  {what}: U + bars"),
            BooleanOp::Union,
            &u,
            &done.body,
            1.0,
        );
        op(
            &format!("  {what}: slab - bars"),
            BooleanOp::Subtract,
            &slab,
            &done.body,
            1.0,
        );
    }
    // 2. A union of a boss and a plate that only touch.
    let plate = finish(solid(&rect(0.0, 0.0, 4.0, 4.0), 0.0, 1.0));
    for (what, l) in [
        ("square boss", rect(1.0, 1.0, 2.0, 2.0)),
        ("round boss", circ(2.0, 2.0, 0.5)),
    ] {
        op(
            &format!("plate + {what}"),
            BooleanOp::Union,
            &plate,
            &finish(solid(&l, 1.0, 1.0)),
            1.0,
        );
    }
    // 3. An assembly, then an edit far from the seat, then one through it, then a move.
    for (what, l) in [
        ("square boss", rect(1.0, 1.0, 2.0, 2.0)),
        ("round boss", circ(2.0, 2.0, 0.5)),
    ] {
        let mut t = solid(&rect(0.0, 0.0, 4.0, 4.0), 0.0, 1.0);
        topo::graft_disjoint_all_keyed(&mut t, &solid(&l, 1.0, 1.0)).unwrap();
        let done = topo::finish_assembled(Assembled::of_solids(t), tol()).unwrap();
        println!(
            "assembly of {what}: findings {} ff {} gate {}",
            done.findings.len(),
            done.body.records().face_face().count(),
            gate(&done.body, done.body.records())
        );
        let far = finish(solid(&rect(3.0, 3.0, 3.5, 3.5), 0.5, 1.0));
        op(
            "  less a far block",
            BooleanOp::Subtract,
            &done.body,
            &far,
            1.0,
        );
        let through = finish(solid(&rect(1.4, -1.0, 1.6, 5.0), 0.5, 1.0));
        op(
            "  less a slot across the seat",
            BooleanOp::Subtract,
            &done.body,
            &through,
            1.0,
        );
        let m = Affine3::rotation_about_axis(
            Point3::new(0.3, -0.2, 0.7),
            Vec3::new(0.3, 0.5, 0.81),
            1.1,
        );
        let moved =
            topo::transform_rigid(&done.body, &geom_core::test_support::rigid(&m, tol())).unwrap();
        println!(
            "  moved: gate on the kept records {}",
            gate(&moved, done.body.records())
        );
    }
    // 4. The bosses declared by their corners alone, by the pair alone, and by both.
    for (what, l) in [
        ("square boss", rect(1.0, 1.0, 2.0, 2.0)),
        ("round boss", circ(2.0, 2.0, 0.5)),
    ] {
        let mut t = solid(&rect(0.0, 0.0, 4.0, 4.0), 0.0, 1.0);
        let top = t
            .faces()
            .find(|&(f, _)| {
                matches!(t.face_surface(f), Ok(geom::Surface::Plane { frame, .. })
                if (frame.origin().z - 1.0).abs() < 1e-9 && frame.axis().z.abs() > 0.5)
            })
            .unwrap()
            .0;
        topo::graft_disjoint_all_keyed(&mut t, &solid(&l, 1.0, 1.0)).unwrap();
        let foot = t
            .faces()
            .find(|&(f, _)| {
                f != top
                    && matches!(t.face_surface(f), Ok(geom::Surface::Plane { frame, .. })
                if (frame.origin().z - 1.0).abs() < 1e-9 && frame.axis().z.abs() > 0.5)
            })
            .unwrap()
            .0;
        let corners: Vec<_> = t
            .vertex_points()
            .filter(|(_, p)| {
                (p.z - 1.0).abs() < 1e-9 && (0.5..3.0).contains(&p.x) && (0.5..3.0).contains(&p.y)
            })
            .map(|(v, _)| (Cell::Vertex(v), Cell::Face(top)))
            .collect();
        let rec = |ps: &[(Cell, Cell)]| {
            let mut r = ContactRecords::default();
            r.extend(
                ps.iter()
                    .map(|&(a, b)| Cited::new(Contact::new(&t, a, b).unwrap(), Cites::decided(0))),
            );
            r
        };
        let pair = vec![(Cell::Face(top), Cell::Face(foot))];
        println!(
            "{what} by {} corners alone: {}",
            corners.len(),
            gate(&t, &rec(&corners))
        );
        println!("{what} by its pair alone: {}", gate(&t, &rec(&pair)));
        println!(
            "{what} by both: {}",
            gate(&t, &rec(&[pair, corners].concat()))
        );
    }
}
