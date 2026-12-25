//! probe
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point3, Tol, Vec3};
use sweep::test_support::{ball_poled, brick, finished};
use topo::{AtRestBody, Body, Cell, ContactRecords, FaceKey, SolidKey};

fn tol() -> Tol {
    Tol::witness()
}

fn ball(r: f64, c: [f64; 3]) -> AtRestBody<f64> {
    let pole = Vec3::new(1.0, 2.0, 3.0).normalize();
    finished(
        "ball",
        ball_poled(r, Vec3::new(c[0], c[1], c[2]), pole, tol()),
        tol(),
    )
}

fn block(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    finished("block", brick::<f64>(x, y, z, tol()), tol())
}

fn hollow(host: &AtRestBody<f64>, part: &AtRestBody<f64>) -> Body<f64> {
    let s = host.solids().next().unwrap().0;
    topo::test_support::grafted_reverted_unrefused(host, s, part)
}

fn two(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Body<f64> {
    let mut j = topo::Assembled::<f64>::new();
    j.graft_finished(a, None, tol()).unwrap();
    j.graft_finished(b, None, tol()).unwrap();
    Body::clone(j.body())
}

/// The faces of `body` whose carrier passes through `p` and which is not nearer than its trim.
fn through(body: &Body<f64>, p: Point3<f64>) -> Vec<(SolidKey, FaceKey)> {
    body.faces()
        .filter_map(|(f, _)| {
            let on = match body.face_surface(f).unwrap() {
                geom::Surface::Plane { frame } => (p - frame.origin()).dot(frame.axis()).abs(),
                geom::Surface::Sphere { frame, radius, .. } => {
                    ((p - frame.origin()).norm() - radius.get()).abs()
                }
                other => panic!("{other:?}"),
            };
            (on < 1e-6).then(|| (body.solid_of_face(f).unwrap(), f))
        })
        .collect()
}

fn show(what: &str, body: &Body<f64>, p: [f64; 3]) {
    let at = through(body, Point3::new(p[0], p[1], p[2]));
    let [(_, x), (_, y)] = at[..] else {
        panic!("{what}: {at:?}")
    };
    let records: ContactRecords =
        topo::test_support::records(body, [(Cell::Face(x), Cell::Face(y))]);
    let census = topo::validate_pseudomanifold(body, &records, tol());
    let gate =
        topo::finish(topo::Built::of(Body::clone(body)).recording(records), tol()).map(|d| d.bar());
    println!("== {what}\n  census {census:?}\n  gate {gate:?}");
}

#[test]
fn probe() {
    let o = [0.0, 0.0, 0.0];
    let x = [1.0, 0.0, 0.0];
    let wide = (-4.0, 4.0);
    let host = block((-5.0, 5.0), (-5.0, 5.0), (-5.0, 5.0));
    let right = block((1.0, 4.0), wide, wide);
    let left = block((-4.0, 1.0), wide, wide);
    show("rest: ball on plane", &two(&ball(1.0, o), &right), x);
    show(
        "overlap: ball inside its plane",
        &two(&ball(1.0, o), &left),
        x,
    );
    show(
        "rest: two balls",
        &two(&ball(1.0, o), &ball(2.0, [3.0, 0.0, 0.0])),
        x,
    );
    show(
        "overlap: ball in ball",
        &two(&ball(1.0, o), &ball(2.0, [-1.0, 0.0, 0.0])),
        x,
    );
    let at = |r: f64| {
        finished(
            "hollow",
            hollow(&host, &ball(r, [1.0 - r, 0.0, 0.0])),
            tol(),
        )
    };
    show("rest: ball in hollow", &two(&at(2.0), &ball(1.0, o)), x);
    show(
        "overlap: ball round hollow",
        &two(&at(0.5), &ball(1.0, o)),
        x,
    );
    show(
        "overlap: plane cutting a hollow's host",
        &two(&at(1.0), &left),
        x,
    );
    show(
        "overlap: hollow against a ball outside",
        &two(&at(1.0), &ball(1.0, [2.0, 0.0, 0.0])),
        x,
    );
    show(
        "rest: one solid, void at its wall",
        &hollow(&left, &ball(1.0, o)),
        x,
    );
    let twov = |a: &AtRestBody<f64>, b: &AtRestBody<f64>| {
        let first = finished("one void", hollow(&host, a), tol());
        hollow(&first, b)
    };
    show(
        "rest: one solid, two voids",
        &twov(&ball(1.0, o), &ball(1.0, [2.0, 0.0, 0.0])),
        x,
    );
    show(
        "overlap: one solid, void in void",
        &twov(&ball(1.0, o), &ball(2.0, [-1.0, 0.0, 0.0])),
        x,
    );
    panic!("probe output above");
}
