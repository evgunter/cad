//! Review: an edge at a face where the edge's solid has another wall through the point.
#![allow(warnings, clippy::all, clippy::pedantic, clippy::restriction)]
use geom_core::{Point2, Point3, Tol, Vec3};
use sweep::test_support::{
    ball_poled_z_at, brick, cylinder_of_arcs_at, prism_on, sketch_at, sketch_from_axes,
};
use topo::{AtRestBody, Body, Cell, Cited, Cites, Contact, ContactRecords, ValidationError};

fn tol() -> Tol {
    Tol::witness()
}
fn finished(body: Body<f64>) -> AtRestBody<f64> {
    topo::finish(topo::Built::of(body), tol()).unwrap()
}
fn records(b: &Body<f64>, pairs: &[(Cell, Cell)]) -> ContactRecords {
    ContactRecords::from_iter(
        pairs
            .iter()
            .filter_map(|&(x, y)| Contact::new(b, x, y).ok())
            .map(|c| Cited::new(c, Cites::decided(0))),
    )
}
fn say(what: &str, f: &[ValidationError]) {
    println!("== {what}: {} findings", f.len());
    for e in f {
        println!(
            "    {}",
            format!("{e:?}").chars().take(420).collect::<String>()
        );
    }
}
fn assembled(what: &str, of: &[&AtRestBody<f64>]) {
    let mut both = topo::Assembled::<f64>::new();
    for b in of {
        both.graft_finished(b, None, tol()).unwrap();
    }
    match topo::finish_assembled(both, tol()) {
        Ok(b) => say(&format!("{what} assembled"), &b.findings),
        Err(e) => println!("== {what} assembled ERR {:.600}", format!("{e:?}")),
    }
}
fn united(what: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>) {
    for (n, x, y) in [("ab", a, b), ("ba", b, a)] {
        match topo::union(x, y, tol()) {
            Ok(topo::BooleanResult::Body(o)) => {
                println!(
                    "== {what} union {n}: ok, {} solids",
                    o.body.solids().count()
                );
                for r in o.body.records().rows() {
                    println!("    record {:?}", r.record.cells());
                }
            }
            Ok(_) => println!("== {what} union {n}: empty"),
            Err(e) => println!("== {what} union {n} ERR {:.500}", format!("{e:?}")),
        }
    }
}
/// The slab x in [-3, 0] less a disc whose rim touches the wall x = 0 from inside at the origin.
fn cut_slab() -> AtRestBody<f64> {
    let slab = finished(brick((-3.0, 0.0), (-3.0, 3.0), (-1.0, 0.0), tol()));
    // Its axis leans in the plane y = 0, so that the rim alone reaches the wall.
    let (s, c) = 40.0_f64.to_radians().sin_cos();
    let base = Point3::new(-0.4 * c, 0.0, -0.4 * s);
    let (u, v) = (Vec3::new(c, 0.0, s), Vec3::unit_y());
    let plane = sketch_from_axes(base, u, v, tol());
    let ring = vec![(Point2::new(0.4, 0.0), 1.0), (Point2::new(-0.4, 0.0), 1.0)];
    let ring3: Vec<_> = (0..3)
        .map(|k| {
            let a = 0.9 + k as f64 * std::f64::consts::TAU / 3.0;
            (
                Point2::new(0.4 * a.cos(), 0.4 * a.sin()),
                (std::f64::consts::TAU / 12.0).tan(),
            )
        })
        .collect();
    let _ = ring;
    let disc = finished(prism_on(plane, ring3, 0.15, tol()));
    // the slab is deep enough that the disc is inside but for its touch
    let deep = finished(brick((-3.0, 0.0), (-3.0, 3.0), (-3.0, 3.0), tol()));
    let _ = slab;
    match topo::subtract(&deep, &disc, tol()).unwrap() {
        topo::BooleanResult::Body(o) => o.body,
        _ => panic!(),
    }
}
#[test]
fn review_rim_at_a_flat_wall() {
    let cut = cut_slab();
    let own: Vec<_> = cut
        .records()
        .rows()
        .iter()
        .map(|r| r.record.cells())
        .collect();
    println!("own {own:?}, solids {}", cut.solids().count());
    let block = finished(brick((0.0, 2.0), (-1.0, 1.2), (-1.1, 1.0), tol()));
    let ball = finished(ball_poled_z_at(0.7, Vec3::new(0.7, 0.0, 0.0), tol()));
    assembled("rim, block", &[&cut, &block]);
    assembled("rim, ball", &[&cut, &ball]);
    united("rim, block", &cut, &block);
    united("rim, ball", &cut, &ball);
    for (what, tool) in [("block", &block), ("ball", &ball)] {
        let mut both = Body::clone(&cut);
        topo::graft_disjoint(&mut both, tool).unwrap();
        let [Cell::Edge(rim), Cell::Face(wall)] = own[0] else {
            panic!("{own:?}")
        };
        let theirs: Vec<_> = both
            .faces()
            .map(|(f, _)| f)
            .filter(|&f| both.solid_of_face(f) != both.solid_of_face(wall))
            .collect();
        for f in theirs {
            let (e, w, f) = (Cell::Edge(rim), Cell::Face(wall), Cell::Face(f));
            for (how, pairs) in [
                ("rim+wall", vec![(e, w), (w, f)]),
                ("rim+wall+rim-tool", vec![(e, w), (w, f), (e, f)]),
                ("rim-tool", vec![(e, w), (e, f)]),
            ] {
                let r = records(&both, &pairs);
                let c = topo::validate_pseudomanifold(&both, &r, tol())
                    .err()
                    .unwrap_or_default();
                say(&format!("{what} census {how} {f:?}"), &c);
                let g = topo::finish(topo::Built::of(both.clone()).recording(r), tol());
                match g {
                    Ok(_) => println!("== {what} gate {how} {f:?}: PASS"),
                    Err(g) => say(&format!("{what} gate {how} {f:?}"), g.as_slice()),
                }
            }
        }
    }
    panic!("report");
}
/// A rod in a round trough: a void's ridge touches the trough's bottom from below, and the rod is a
/// bulging face that the ridge touches at the origin. The trough's own wall is between the two.
#[test]
fn review_ridge_under_a_rod_in_a_trough() {
    let outline = [
        (-2.0, -3.0, 0.0),
        (2.0, -3.0, 0.0),
        (2.0, 1.0, 0.0),
        (1.0, 1.0, -1.0),
        (-1.0, 1.0, 0.0),
        (-2.0, 1.0, 0.0),
    ];
    let trough = finished(prism_on(
        sketch_at(-2.0),
        outline.map(|(x, y, b)| (Point2::new(x, y), b)).to_vec(),
        4.0,
        tol(),
    ));
    let plane = sketch_from_axes(
        Point3::new(-1.5, 0.0, 0.0),
        Vec3::unit_y(),
        Vec3::unit_z(),
        tol(),
    );
    let void = finished(prism_on(
        plane,
        [(0.0, 0.0), (-1.0, 0.5), (-1.0, -0.5)]
            .map(|(y, z)| (Point2::new(y, z), 0.0))
            .to_vec(),
        3.0,
        tol(),
    ));
    let solid = trough.solids().next().unwrap().0;
    let block = topo::test_support::grafted_reverted_unrefused(&trough, solid, &void);
    let block = finished(block);
    let rod = finished(cylinder_of_arcs_at(
        3,
        0.6,
        Point2::new(0.0, 0.6),
        -1.0,
        2.0,
        tol(),
    ));
    let ball = finished(ball_poled_z_at(0.6, Vec3::new(0.0, 0.6, 0.0), tol()));
    // A bored trough by operations, less the tunnel.
    match topo::subtract(&trough, &void, tol()) {
        Ok(_) => println!("subtract void: ok"),
        Err(e) => println!("subtract void ERR {:.300}", format!("{e:?}")),
    }
    for (what, tool) in [("rod", &rod), ("ball", &ball)] {
        assembled(what, &[&block, tool]);
        united(what, &block, tool);
        let mut both = Body::clone(&block);
        topo::graft_disjoint(&mut both, tool).unwrap();
        let tools: std::collections::BTreeSet<_> = {
            let s = both.solids().map(|(s, _)| s).last();
            both.faces()
                .map(|(f, _)| f)
                .filter(|&f| both.solid_of_face(f) == s)
                .collect()
        };
        let ridge = both
            .edges()
            .map(|(e, _)| e)
            .find(|e| {
                let (a, b) = both.edge_vertices(*e).unwrap();
                [a, b].iter().all(|&v| {
                    let p = topo::readback::vertex_point(&both, v).unwrap();
                    p.y.abs() + p.z.abs() < 1e-12 && (p.x.abs() - 1.5).abs() < 1e-9
                })
            })
            .unwrap();
        for &f in &tools {
            let r = records(&both, &[(Cell::Edge(ridge), Cell::Face(f))]);
            say(
                &format!("{what} census ridge-{f:?}"),
                &topo::validate_pseudomanifold(&both, &r, tol())
                    .err()
                    .unwrap_or_default(),
            );
            match topo::finish(topo::Built::of(both.clone()).recording(r), tol()) {
                Ok(_) => println!("== {what} gate ridge-{f:?}: PASS"),
                Err(g) => say(&format!("{what} gate ridge-{f:?}"), g.as_slice()),
            }
        }
    }
    panic!("report");
}
